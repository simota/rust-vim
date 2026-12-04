//! 公開Thompson NFAをロープ上で実行し、Vimの文字種・結合列・共有ステップを評価する。
use crate::{
    Error,
    composition::{Atom, Guard},
    cursor::SnapshotCursor,
};
use regex_cursor::{
    Cursor,
    regex_automata::{
        nfa::thompson::{NFA, State},
        util::{
            look::Look,
            primitives::{PatternID, StateID},
        },
    },
};
use rv_core::{KeywordSet, Snapshot};
use std::{
    collections::{BTreeMap, HashSet},
    ops::{Range, RangeInclusive},
};

type Bindings = BTreeMap<String, Range<usize>>;

struct Run {
    start: usize,
    final_newline: bool,
    anchored: bool,
    end: Option<usize>,
    /// 照合を始める位置の上限。超えた位置では新しい照合を始めない。
    seed_limit: Option<usize>,
    bindings: Bindings,
}
struct Runtime<'a> {
    snapshot: &'a Snapshot,
    text: &'a str,
    visual: Option<RangeInclusive<usize>>,
    options: Option<&'a crate::CompileOptions>,
    remaining: usize,
    backreference_cache: Option<(String, fancy_regex::Regex)>,
    bindings: Bindings,
}
impl Runtime<'_> {
    fn charge(&mut self) -> Result<(), Error> {
        if self.options.is_some() {
            self.remaining = self
                .remaining
                .checked_sub(1)
                .ok_or_else(|| Error::Search("非線形検索の実行上限を超えました".into()))?;
        }
        Ok(())
    }
    fn backreference(
        &mut self,
        id: usize,
        ignore_case: bool,
        range: Option<Range<usize>>,
        at: usize,
    ) -> Result<Option<usize>, Error> {
        let Some(range) = range else {
            return Ok(Some(at));
        };
        if ignore_case
            && self.snapshot.has_raw_bytes()
            && let Some(found) = folded_native_reference(self.snapshot, range.clone(), at)
        {
            return Ok(found);
        }
        // fancy's backreference compares exactly the capture's byte length at
        // `at`. Settle every case without Unicode case folding directly, since
        // compiling and running a pattern per check is linear in the line.
        let reference = &self.text[range.clone()];
        let end = at + reference.len();
        let Some(candidate) = self.text.get(at..end) else {
            return Ok(None);
        };
        if candidate == reference {
            return Ok(Some(end));
        }
        if !ignore_case
            || !candidate
                .chars()
                .map(crate::casefold::fold)
                .eq(reference.chars().map(crate::casefold::fold))
        {
            return Ok(None);
        }
        if candidate.is_ascii() && reference.is_ascii() {
            return Ok(candidate.eq_ignore_ascii_case(reference).then_some(end));
        }
        let start = self.text[..range.start].chars().count();
        let length = self.text[range.clone()].chars().count();
        // Rehydrate the capture from the real line, including captures made by
        // a lookahead beyond the current input position. Let fancy compare it.
        // The capture prefix accepts every scalar; only the backreference
        // needs case folding, keeping the prefix out of Unicode case expansion.
        let reference = if ignore_case {
            format!(r"(?i:\k<v{id}>)")
        } else {
            format!(r"\k<v{id}>")
        };
        let pattern = format!(
            r"(?<=\A(?=[\s\S]{{{start}}}(?P<v{id}>[\s\S]{{{length}}}))[\s\S]*){reference}",
        );
        if self
            .backreference_cache
            .as_ref()
            .is_none_or(|(cached, _)| *cached != pattern)
        {
            let regex = crate::fancy(&pattern, self.options.expect("nonlinear options"))?;
            self.backreference_cache = Some((pattern, regex));
        }
        let found = self
            .backreference_cache
            .as_ref()
            .expect("compiled backreference")
            .1
            .find_from_pos(self.text, at)
            .map_err(|error| Error::Search(error.to_string()))?;
        Ok(found
            .filter(|found| found.start() == at)
            .filter(|found| {
                !ignore_case
                    || self.text[range.clone()]
                        .chars()
                        .map(crate::casefold::fold)
                        .eq(self.text[found.range()].chars().map(crate::casefold::fold))
            })
            .map(|found| found.end()))
    }
}

// MB_STRNICMP compares decoded values within equal original byte budgets.
// Return None only for incomplete raw forms, which use the existing byte path.
fn folded_native_reference(
    snapshot: &Snapshot,
    range: Range<usize>,
    at: usize,
) -> Option<Option<usize>> {
    fn unit(snapshot: &Snapshot, at: usize) -> Option<(u32, usize, usize)> {
        if let Some((value, stored)) = snapshot.raw_utf8_at(at) {
            return Some((value, stored, stored / 2));
        }
        if snapshot.raw_byte_at(at).is_some() {
            return None;
        }
        let (text, offset) = snapshot.chunk_at_byte(at)?;
        let c = text.get(at - offset..)?.chars().next()?;
        Some((c as u32, c.len_utf8(), c.len_utf8()))
    }
    fn fold(value: u32) -> u32 {
        char::from_u32(value).map_or(value, |c| crate::casefold::fold(c) as u32)
    }
    let mut left = range.start;
    let mut right = at;
    let mut left_bytes = 0;
    let mut right_bytes = 0;
    while left < range.end {
        let (a, a_stored, a_bytes) = unit(snapshot, left)?;
        if right >= snapshot.len_bytes() {
            return Some(None);
        }
        let (b, b_stored, b_bytes) = unit(snapshot, right)?;
        if fold(a) != fold(b) {
            return Some(None);
        }
        left += a_stored;
        right += b_stored;
        left_bytes += a_bytes;
        right_bytes += b_bytes;
    }
    Some((left == range.end && left_bytes == right_bytes).then_some(right))
}

#[derive(Clone, Debug)]
pub(super) struct WordNfa {
    string_mode: bool,
    regstart: Option<char>,
    native_start: Option<rv_core::NativeCodepoint>,
    nfa: NFA,
    keyword: KeywordSet,
    guards: Vec<Option<Guard>>,
    source_slots: Vec<usize>,
    atom_out: Vec<Option<StateID>>,
}
#[derive(Clone)]
struct Thread {
    state: StateID,
    slots: Vec<Option<usize>>,
    scalar_origin: Option<usize>,
    wake: Option<Delay>,
    capture_at: Option<usize>,
    pending: Option<PendingLook>,
}
#[derive(Clone)]
struct Delay {
    remaining: usize,
    prepared: Option<(usize, usize)>,
}
#[derive(Clone)]
struct PendingLook {
    kind: crate::Look,
    width: Option<usize>,
    program: std::sync::Arc<WordNfa>,
    at: usize,
}
// Native's successful scalar states shorten the input step for all competing
// states before the first match. Keep that decision until the next native step.
struct Step {
    cluster_end: usize,
    scalar_end: usize,
    next_start: usize,
    short: bool,
}
enum Pending {
    Visit(Thread, Option<StateID>),
    Leave(StateID),
}
#[derive(Hash, PartialEq, Eq)]
struct DynamicState {
    state: StateID,
    slots: Vec<Option<usize>>,
    pending: Option<(usize, usize)>,
    capture_at: Option<usize>,
}
struct Active {
    native_pending_start: Option<usize>,
    threads: Vec<Thread>,
    stack: Vec<Pending>,
    path: Vec<usize>,
    visited: Vec<u64>,
    generation: u64,
    dynamic_seen: HashSet<DynamicState>,
}
impl Active {
    fn new(states: usize) -> Self {
        Self {
            native_pending_start: None,
            threads: Vec::new(),
            stack: Vec::new(),
            path: vec![0; states],
            visited: vec![0; states],
            generation: 1,
            dynamic_seen: HashSet::new(),
        }
    }
    fn clear(&mut self) {
        self.native_pending_start = None;
        self.threads.clear();
        self.dynamic_seen.clear();
        if let Some(next) = self.generation.checked_add(1) {
            self.generation = next;
        } else {
            self.visited.fill(0);
            self.generation = 1;
        }
    }
}
#[derive(Clone)]
struct Context<'a> {
    string_mode: bool,
    cursor: SnapshotCursor<'a>,
    snapshot: &'a Snapshot,
    alias: Option<(u32, usize)>,
    invalid: bool,
    at: usize,
    length: usize,
    previous_byte: Option<u8>,
    before: u32,
    after: u32,
    rune_end: usize,
    composing: bool,
    next_composing: bool,
    previous_rune: Option<char>,
    current_rune: Option<char>,
    keyword: KeywordSet,
}
fn class(keyword: KeywordSet, c: char) -> u32 {
    if c == '\n' { 0 } else { keyword.class(c) }
}
fn source_byte(snapshot: &Snapshot, at: usize) -> u8 {
    snapshot.raw_byte_at(at).unwrap_or_else(|| {
        snapshot
            .chunk_at_byte(at)
            .and_then(|(text, offset)| text.as_bytes().get(at - offset).copied())
            .unwrap_or(0)
    })
}
fn source_previous(snapshot: &Snapshot, at: usize) -> Option<usize> {
    if at >= 2 && snapshot.raw_byte_at(at - 2).is_some() {
        Some(at - 2)
    } else {
        at.checked_sub(1)
    }
}
fn source_next(snapshot: &Snapshot, at: usize) -> usize {
    at + if snapshot.raw_byte_at(at).is_some() {
        2
    } else {
        1
    }
}
fn source_character(snapshot: &Snapshot, at: usize) -> char {
    if let Some((value, _)) = snapshot.raw_utf8_at(at) {
        return char::from_u32(value).unwrap_or('\u{fffd}');
    }
    if let Some(byte) = snapshot.raw_byte_at(at) {
        return char::from(byte);
    }
    snapshot
        .chunk_at_byte(at)
        .and_then(|(text, offset)| text.get(at - offset..))
        .and_then(|text| text.chars().next())
        .unwrap_or_else(|| char::from(source_byte(snapshot, at)))
}
// Nativeの後方走査は、先頭の宣言長が実byteの長さと合わなければ末尾byteを使う。
fn previous_source_class(snapshot: &Snapshot, at: usize, keyword: KeywordSet) -> u32 {
    let Some(last) = source_previous(snapshot, at) else {
        return 0;
    };
    if source_byte(snapshot, last) < 0x80 {
        return class(keyword, char::from(source_byte(snapshot, last)));
    }
    let mut position = last;
    let mut distance = 0;
    loop {
        let mut end = position;
        let mut width = 1;
        while source_byte(snapshot, source_next(snapshot, end)) & 0xc0 == 0x80 {
            end = source_next(snapshot, end);
            width += 1;
        }
        while source_byte(snapshot, position) & 0xc0 == 0x80 {
            let Some(previous) = source_previous(snapshot, position) else {
                break;
            };
            if source_byte(snapshot, previous) == b'\n' {
                break;
            }
            position = previous;
            width += 1;
            distance += 1;
        }
        let declared = match source_byte(snapshot, position) {
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            0xf8..=0xfb => 5,
            0xfc..=0xfd => 6,
            _ => 1,
        };
        if declared != width && declared != distance + 1 {
            return class(keyword, char::from(source_byte(snapshot, last)));
        }
        let character = source_character(snapshot, position);
        let Some(previous) = source_previous(snapshot, position) else {
            return keyword.class(character);
        };
        if source_byte(snapshot, previous) == b'\n' {
            return keyword.class(character);
        }
        let mut head = previous;
        while source_byte(snapshot, head) & 0xc0 == 0x80 {
            let Some(previous) = source_previous(snapshot, head) else {
                break;
            };
            head = previous;
        }
        if !rv_core::is_composing(character)
            && !crate::composition::arabic_pair(source_character(snapshot, head), character)
        {
            return keyword.class(character);
        }
        position = previous;
        distance += 1;
    }
}

impl<'a> Context<'a> {
    fn new(
        snapshot: &'a Snapshot,
        start: usize,
        final_newline: bool,
        keyword: KeywordSet,
        string_mode: bool,
    ) -> Self {
        let virtual_end = start > snapshot.len_bytes();
        let mut position = if virtual_end { 0 } else { start };
        let mut previous_byte = virtual_end.then_some(b'\n');
        let mut before = 0;
        let mut previous_rune = virtual_end.then_some('\n');
        while let Some(at) = position.checked_sub(1) {
            let (text, offset) = snapshot.chunk_at_byte(at).expect("previous chunk");
            let prefix = &text[..position - offset];
            let alias = (2..=6).find_map(|width| {
                let at = position.checked_sub(width * 2)?;
                snapshot
                    .raw_utf8_at(at)
                    .filter(|&(_, length)| at + length == position)
            });
            let character = alias
                .map(|(value, _)| {
                    char::from_u32(if value == 10 && !string_mode {
                        0
                    } else {
                        value
                    })
                    .unwrap_or('\u{fffd}')
                })
                .unwrap_or_else(|| prefix.chars().next_back().expect("previous character"));
            if position == start {
                previous_byte = prefix.as_bytes().last().copied();
                previous_rune = Some(character);
            }
            before = class(keyword, character);
            position -= alias.map_or(character.len_utf8(), |(_, length)| length);
            if !rv_core::is_composing(character) || position == 0 {
                break;
            }
            // A composing character at the beginning of a line is its own base.
            let (text, offset) = snapshot
                .chunk_at_byte(position - 1)
                .expect("previous chunk");
            if text.as_bytes()[position - 1 - offset] == b'\n' {
                break;
            }
        }
        let mut context = Self {
            string_mode,
            cursor: SnapshotCursor::new(snapshot, start.min(snapshot.len_bytes()), final_newline),
            snapshot,
            alias: None,
            invalid: false,
            at: start,
            length: snapshot.len_bytes() + usize::from(final_newline),
            previous_byte,
            before,
            after: 0,
            rune_end: start,
            composing: false,
            next_composing: false,
            previous_rune,
            current_rune: None,
            keyword,
        };
        context.read_rune();
        context
    }
    fn byte(&self) -> Option<u8> {
        if self.at >= self.length {
            None
        } else if self.alias.is_some_and(|(value, _)| value == 0) {
            (self.rune_end > self.at).then_some(b'\n')
        } else if let Some((value, _)) = self.alias {
            Some(if value == 10 {
                0
            } else {
                u8::try_from(value).unwrap_or(0xef)
            })
        } else {
            Some(self.cursor.chunk()[self.at - self.cursor.offset()])
        }
    }
    fn boundary(&self) -> bool {
        self.alias.is_some() || self.byte().is_none_or(|b| b & 0xc0 != 0x80)
    }
    fn read_rune(&mut self) {
        if self.at == self.length {
            self.alias = None;
            self.invalid = false;
            self.after = 0;
            self.composing = false;
            self.next_composing = false;
            self.current_rune = None;
            return;
        }
        self.alias = self.snapshot.raw_utf8_at(self.at);
        self.invalid = self.alias.is_none() && self.snapshot.raw_byte_at(self.at).is_some();
        let character = if self.alias.is_some_and(|(value, _)| value == 0) {
            '\n'
        } else if let Some((value, _)) = self.alias {
            char::from_u32(if value == 10 && !self.string_mode {
                0
            } else {
                value
            })
            .unwrap_or('\u{fffd}')
        } else {
            self.cursor.text()[self.at - self.cursor.offset()..]
                .chars()
                .next()
                .expect("current character")
        };
        self.current_rune = Some(character);
        self.next_composing = rv_core::is_composing(character);
        self.composing = self.next_composing && self.at > 0 && self.previous_byte != Some(b'\n');
        self.after = if self.composing {
            self.before
        } else {
            class(self.keyword, character)
        };
        self.rune_end = if self.alias.is_some_and(|(value, _)| value == 0) && self.string_mode {
            self.at
        } else if self.alias.is_some_and(|(value, _)| value == 0) {
            self.snapshot.next_line_start(self.at).unwrap_or(
                if self.length > self.snapshot.len_bytes() {
                    self.length
                } else {
                    self.at
                },
            )
        } else {
            self.at
                + self
                    .alias
                    .map_or(character.len_utf8(), |(_, length)| length)
        };
    }
    fn advance(&mut self) {
        let width = if self.alias.is_some() {
            self.rune_end - self.at
        } else {
            1
        };
        self.advance_source(width);
    }
    fn advance_source(&mut self, width: usize) {
        let alias = self.alias;
        self.previous_byte = if alias.is_some_and(|(value, length)| value != 0 || width == length) {
            Some(0x80)
        } else {
            self.byte()
        };
        self.at += width;
        while self.at < self.length && self.at >= self.cursor.offset() + self.cursor.chunk().len() {
            assert!(self.cursor.advance(), "next snapshot chunk");
        }
        if self.at == self.rune_end || alias.is_some() {
            self.before = self.after;
            self.previous_rune = self.current_rune;
            self.read_rune();
        }
    }
    fn cluster_end(&self) -> usize {
        if self.invalid || self.alias.is_some_and(|(value, _)| value == 0) {
            return self.rune_end;
        }
        let mut cursor = self.cursor.clone();
        let mut at = self.at;
        let mut previous = None;
        while at < self.length {
            while at >= cursor.offset() + cursor.chunk().len() {
                if !cursor.advance() {
                    return at;
                }
            }
            let alias = self.snapshot.raw_utf8_at(at);
            let c = alias
                .map(|(value, _)| {
                    char::from_u32(if value == 10 { 0 } else { value }).unwrap_or('\u{fffd}')
                })
                .unwrap_or_else(|| {
                    cursor.text()[at - cursor.offset()..]
                        .chars()
                        .next()
                        .expect("cluster scalar")
                });
            if let Some(previous) = previous
                && !crate::composition::joins(previous, c)
            {
                break;
            }
            at += alias.map_or(c.len_utf8(), |(_, length)| length);
            if c == '\n' {
                break;
            }
            previous = Some(c);
        }
        at
    }
    fn guard(&self, guard: &Guard, step: &Step) -> bool {
        if !self.boundary() {
            return false;
        }
        match guard {
            Guard::AtomEnd(_) | Guard::Transition | Guard::Chance(_) => true,
            Guard::Atom(_)
            | Guard::Never
            | Guard::Visual
            | Guard::Backreference { .. }
            | Guard::Look { .. } => {
                unreachable!("dynamic guard")
            }
            Guard::StringEnd => {
                self.at == self.length || self.alias.is_some_and(|(value, _)| value == 0)
            }
            Guard::Scalar(regex) => {
                if self
                    .alias
                    .is_some_and(|(value, _)| char::from_u32(value).is_none())
                {
                    return false;
                }
                let Some(c) = self.current_rune else {
                    return false;
                };
                let mut bytes = [0; 4];
                regex.is_match(regex_cursor::Input::new(
                    c.encode_utf8(&mut bytes).as_bytes(),
                ))
            }
            Guard::ShortStep => step.short && self.at == step.scalar_end,
            Guard::LongStep => !step.short || self.at != step.scalar_end,
            Guard::ClusterEnd => {
                !self.next_composing
                    && !self
                        .previous_rune
                        .zip(self.current_rune)
                        .is_some_and(|(a, b)| crate::composition::arabic_pair(a, b))
            }
            Guard::ArabicTail => self.previous_rune == Some('\u{644}'),
            Guard::MatchEdge => !self.composing,
            Guard::Marks(required) => self.marks(required, self.cluster_end()),
        }
    }
    fn marks(&self, required: &[char], end: usize) -> bool {
        let mut cursor = self.cursor.clone();
        let mut at = self.at;
        let mut marks = ['\0'; 6];
        let mut count = 0;
        // NFA_COMPOSING ignores the first scalar for a mark-only atom,
        // and checks membership among the first six following marks.
        for first in [true, false].into_iter().chain(std::iter::repeat(false)) {
            if at >= end {
                break;
            }
            while at >= cursor.offset() + cursor.chunk().len() {
                if !cursor.advance() {
                    return false;
                }
            }
            let alias = self.snapshot.raw_utf8_at(at);
            let c = alias
                .map(|(value, _)| {
                    char::from_u32(if value == 10 { 0 } else { value }).unwrap_or('\u{fffd}')
                })
                .unwrap_or_else(|| {
                    cursor.text()[at - cursor.offset()..]
                        .chars()
                        .next()
                        .expect("cluster scalar")
                });
            if first {
                if c == '\n' {
                    return false;
                }
            } else {
                marks[count] = c;
                count += 1;
                if count == marks.len() {
                    break;
                }
            }
            let width = alias.map_or(c.len_utf8(), |(value, _)| {
                rv_core::NativeCodepoint::new(value)
                    .expect("Native character")
                    .len_utf8()
            });
            for _ in 0..width {
                at = source_next(self.snapshot, at);
            }
        }
        required.iter().all(|c| marks[..count].contains(c))
    }
    fn atom(&self, atom: &Atom, end: usize) -> bool {
        let Some(c) = self.current_rune else {
            return false;
        };
        let mut bytes = [0; 4];
        (if let Some(crate::composition::NativePredicate::Exact(_)) = &atom.native {
            self.alias.is_some_and(|(value, _)| {
                atom.native
                    .as_ref()
                    .expect("Native predicate")
                    .matches(value)
            })
        } else if self
            .alias
            .is_some_and(|(value, _)| char::from_u32(value).is_none())
        {
            let value = self.alias.expect("non-scalar unit").0;
            atom.native.as_ref().map_or_else(
                || atom.non_scalar & if value > 0x10ffff { 2 } else { 1 } != 0,
                |predicate| predicate.matches(value),
            )
        } else {
            atom.base.is_match(regex_cursor::Input::new(
                c.encode_utf8(&mut bytes).as_bytes(),
            ))
        }) && atom
            .marks
            .as_ref()
            .is_none_or(|marks| self.marks(marks, end))
    }
    fn matches(&self, look: Look) -> bool {
        let before = if self.snapshot.has_raw_bytes()
            && self.at <= self.snapshot.len_bytes()
            && matches!(look, Look::WordStartUnicode | Look::WordEndUnicode)
        {
            previous_source_class(self.snapshot, self.at, self.keyword)
        } else {
            self.before
        };
        // 照合用の非正規LF→NUL投影を、単語の文字種には適用しない。
        let after = self
            .alias
            .and_then(|(value, _)| char::from_u32(value))
            .map(|c| self.keyword.class(c))
            .unwrap_or_else(|| self.current_rune.map_or(0, |c| class(self.keyword, c)));
        match look {
            Look::Start => self.at == 0,
            Look::End => self.at == self.length,
            Look::StartLF => self.at == 0 || self.previous_byte == Some(b'\n'),
            Look::EndLF => self.at == self.length || self.byte() == Some(b'\n'),
            Look::WordStartUnicode => self.boundary() && after > 1 && before != after,
            Look::WordEndUnicode => self.boundary() && before > 1 && before != after,
            _ => false,
        }
    }
}
// Literal bodies contain only byte transitions and epsilon branches. The
// guard has already checked this scalar; retain its real source coordinates.
fn scalar_target(nfa: &NFA, start: StateID, c: char) -> StateID {
    let mut encoded = [0; 4];
    let bytes = c.encode_utf8(&mut encoded).as_bytes();
    let mut pending = vec![(start, 0)];
    let mut seen = HashSet::new();
    while let Some((state, at)) = pending.pop() {
        if at == bytes.len() {
            return state;
        }
        if !seen.insert((state, at)) {
            continue;
        }
        match nfa.state(state) {
            State::Capture { next, .. } => pending.push((*next, at)),
            State::Union { alternates } => {
                pending.extend(alternates.iter().map(|&state| (state, at)))
            }
            State::BinaryUnion { alt1, alt2 } => pending.extend([(*alt2, at), (*alt1, at)]),
            State::ByteRange { trans } if trans.matches_byte(bytes[at]) => {
                pending.push((trans.next, at + 1))
            }
            State::Sparse(trans) => {
                if let Some(next) = trans.matches_byte(bytes[at]) {
                    pending.push((next, at + 1));
                }
            }
            State::Dense(trans) => {
                if let Some(next) = trans.matches_byte(bytes[at]) {
                    pending.push((next, at + 1));
                }
            }
            _ => (),
        }
    }
    unreachable!("validated literal scalar has a byte path")
}
fn atom_continuation(nfa: &NFA, start: StateID, end_slot: usize) -> Option<StateID> {
    let mut pending = vec![start];
    let mut visited = HashSet::new();
    while let Some(state) = pending.pop() {
        if !visited.insert(state) {
            continue;
        }
        match nfa.state(state) {
            State::Capture { next, slot, .. } => {
                if slot.as_usize() == end_slot {
                    return Some(state);
                }
                pending.push(*next);
            }
            State::Look { next, .. } => pending.push(*next),
            State::ByteRange { trans } => pending.push(trans.next),
            State::Sparse(transitions) => {
                pending.extend(transitions.transitions.iter().map(|trans| trans.next))
            }
            State::Dense(transitions) => pending.extend(transitions.transitions.iter().copied()),
            State::Union { alternates } => pending.extend(alternates.iter().copied()),
            State::BinaryUnion { alt1, alt2 } => pending.extend([*alt1, *alt2]),
            State::Match { .. } | State::Fail => {}
        }
    }
    None
}
impl WordNfa {
    pub fn compile(
        template: &str,
        keyword: KeywordSet,
        conditions: Vec<Guard>,
    ) -> Result<Self, Error> {
        let nfa = NFA::compiler()
            .configure(NFA::config().nfa_size_limit(Some(10 * 1024 * 1024)))
            .build(template)
            .map_err(|error| Error::Compile(error.to_string()))?;
        for state in nfa.states() {
            if let State::Look { look, .. } = state
                && !matches!(
                    look,
                    Look::Start
                        | Look::End
                        | Look::StartLF
                        | Look::EndLF
                        | Look::WordStartUnicode
                        | Look::WordEndUnicode
                )
            {
                return Err(Error::Compile(format!("未対応の境界条件です: {look:?}")));
            }
        }
        let mut guards = vec![None; nfa.group_info().slot_len()];
        for (id, guard) in conditions.into_iter().enumerate() {
            let Some(group) = nfa
                .group_info()
                .to_index(PatternID::ZERO, &format!("chk{id}"))
            else {
                // The compiler removes the entire body of a zero repeat.
                continue;
            };
            let (start, _) = nfa
                .group_info()
                .slots(PatternID::ZERO, group)
                .expect("guard slot");
            guards[start] = Some(guard);
        }
        let mut end_slots = vec![None; guards.len()];
        for (slot, guard) in guards.iter().enumerate() {
            if let Some(Guard::AtomEnd(start_guard)) = guard {
                let group = nfa
                    .group_info()
                    .to_index(PatternID::ZERO, &format!("chk{start_guard}"))
                    .expect("atom guard");
                let (start, _) = nfa
                    .group_info()
                    .slots(PatternID::ZERO, group)
                    .expect("atom slot");
                end_slots[start] = Some(slot);
            }
        }
        let mut atom_out = vec![None; nfa.states().len()];
        for (id, state) in nfa.states().iter().enumerate() {
            if let State::Capture { next, slot, .. } = state
                && matches!(&guards[slot.as_usize()], Some(Guard::Atom(_)))
                && let Some(end) = end_slots[slot.as_usize()]
            {
                atom_out[id] = atom_continuation(&nfa, *next, end);
            }
        }
        let source_slots = nfa
            .group_info()
            .pattern_names(PatternID::ZERO)
            .enumerate()
            .filter(|(_, name)| name.is_none_or(|name| !name.starts_with("chk")))
            .flat_map(|(index, _)| {
                let (start, end) = nfa
                    .group_info()
                    .slots(PatternID::ZERO, index)
                    .expect("source group");
                [start, end]
            })
            .collect();
        Ok(Self {
            string_mode: false,
            regstart: None,
            native_start: None,
            source_slots,
            atom_out,
            nfa,
            keyword,
            guards,
        })
    }
    pub fn with_string_mode(mut self, string_mode: bool) -> Self {
        self.string_mode = string_mode;
        self
    }
    pub fn with_regstart(mut self, regstart: Option<char>) -> Self {
        self.regstart = regstart;
        self
    }
    pub fn with_native_start(mut self, start: Option<rv_core::NativeCodepoint>) -> Self {
        self.native_start = start;
        self
    }
    pub fn has_regstart(&self) -> bool {
        self.regstart.is_some()
    }
    fn note_native_pending(&self, active: &mut Active, thread: &Thread) {
        if self.regstart.is_some() {
            let (start, _) = self
                .nfa
                .group_info()
                .slots(PatternID::ZERO, 0)
                .expect("whole capture");
            active.native_pending_start = active.native_pending_start.max(thread.slots[start]);
        }
    }
    fn accepts_start(&self, context: &Context<'_>, active: &Active, line_start: usize) -> bool {
        if context.snapshot.has_raw_bytes()
            && let Some(first) = self.native_start
            && first.value() < 128
            && context.alias.is_some()
            && active.threads.is_empty()
        {
            return false;
        }
        let Some(regstart) = self.regstart else {
            return true;
        };
        let Some(c) = context.current_rune else {
            return false;
        };
        if crate::casefold::fold(c) != crate::casefold::fold(regstart) {
            return false;
        }
        let (slot, _) = self
            .nfa
            .group_info()
            .slots(PatternID::ZERO, 0)
            .expect("whole capture");
        c.is_ascii()
            || active
                .native_pending_start
                .is_some_and(|start| start >= line_start)
            || active
                .threads
                .iter()
                .any(|thread| thread.slots[slot].is_some_and(|start| start >= line_start))
    }
    fn bindings(&self, slots: &[Option<usize>], inherited: &Bindings) -> Bindings {
        let mut bindings = inherited.clone();
        for name in self.names() {
            if let Some(range) = self.group(slots, Some(name)) {
                bindings.insert(name.to_owned(), range);
            }
        }
        bindings
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.nfa
            .group_info()
            .pattern_names(PatternID::ZERO)
            .flatten()
            .filter(|name| !name.starts_with("chk"))
    }
    fn seed(&self, slots: &mut [Option<usize>], bindings: &Bindings) {
        for (name, range) in bindings {
            if let Some(group) = self.nfa.group_info().to_index(PatternID::ZERO, name) {
                let (start, end) = self
                    .nfa
                    .group_info()
                    .slots(PatternID::ZERO, group)
                    .expect("source slots");
                slots[start] = Some(range.start);
                slots[end] = Some(range.end);
            }
        }
    }
    fn match_follows(&self, state: StateID, depth: usize) -> bool {
        if depth > 10 {
            return false;
        }
        match self.nfa.state(state) {
            State::Match { .. } => true,
            State::Capture { next, slot, .. } => match &self.guards[slot.as_usize()] {
                Some(Guard::Never | Guard::Scalar(_)) => false,
                Some(Guard::Atom(atom)) if atom.marks.is_some() => self.atom_out[state.as_usize()]
                    .is_some_and(|end| self.match_follows(end, depth)),
                Some(Guard::Atom(_)) => false,
                _ => self.match_follows(*next, depth),
            },
            State::Look { next, .. } => self.match_follows(*next, depth),
            State::Union { alternates } => alternates
                .iter()
                .any(|&state| self.match_follows(state, depth + 1)),
            State::BinaryUnion { alt1, alt2 } => {
                self.match_follows(*alt1, depth + 1) || self.match_follows(*alt2, depth + 1)
            }
            _ => false,
        }
    }
    fn is_split(&self, state: StateID) -> bool {
        matches!(
            self.nfa.state(state),
            State::Union { .. } | State::BinaryUnion { .. }
        )
    }
    fn failure_chance(&self, state: StateID, depth: usize) -> u16 {
        if depth > 4 {
            return 1;
        }
        match self.nfa.state(state) {
            State::Match { .. } => 0,
            State::Capture { next, slot, .. } => match &self.guards[slot.as_usize()] {
                Some(Guard::Never) => 255,
                Some(Guard::Chance(chance)) => u16::from(*chance),
                Some(Guard::Scalar(_) | Guard::Marks(_)) => 95,
                Some(Guard::Atom(atom)) => u16::from(atom.chance),
                Some(Guard::Backreference { .. }) => 94,
                Some(Guard::Look { .. }) => 5,
                Some(Guard::Visual) => 85,
                _ => self.failure_chance(
                    *next,
                    depth
                        + usize::from(
                            slot.as_usize() > 1 && self.source_slots.contains(&slot.as_usize()),
                        ),
                ),
            },
            State::Look { look, .. } => {
                if matches!(look, Look::WordStartUnicode | Look::WordEndUnicode) {
                    90
                } else {
                    99
                }
            }
            State::Union { alternates }
                if alternates.len() > 2 || alternates.iter().any(|&state| self.is_split(state)) =>
            {
                1
            }
            State::Union { alternates } => alternates
                .iter()
                .map(|&state| self.failure_chance(state, depth + 1))
                .min()
                .unwrap_or(1),
            State::BinaryUnion { alt1, alt2 } if self.is_split(*alt1) || self.is_split(*alt2) => 1,
            State::BinaryUnion { alt1, alt2 } => self
                .failure_chance(*alt1, depth + 1)
                .min(self.failure_chance(*alt2, depth + 1)),
            _ => 50,
        }
    }
    fn invisible(
        &self,
        pending: &PendingLook,
        thread: &mut Thread,
        deferred: bool,
        runtime: &mut Runtime<'_>,
    ) -> Result<bool, Error> {
        let behind = matches!(pending.kind, crate::Look::Behind | crate::Look::NotBehind);
        let negative = matches!(pending.kind, crate::Look::NotAhead | crate::Look::NotBehind);
        let bindings = if deferred {
            runtime.bindings.clone()
        } else {
            self.bindings(&thread.slots, &runtime.bindings)
        };
        let inherited = std::mem::replace(&mut runtime.bindings, bindings.clone());
        let start = if behind {
            if let Some(width) = pending.width.filter(|&width| width > 0) {
                let mut start = pending.at.saturating_sub(width);
                while !runtime.text.is_char_boundary(start) {
                    start -= 1;
                }
                crate::candidate_start(runtime.snapshot, start, 0)
            } else {
                0
            }
        } else {
            pending.at
        };
        let result = pending.program.run(
            Run {
                start,
                final_newline: false,
                anchored: !behind,
                end: behind.then_some(pending.at),
                seed_limit: None,
                bindings,
            },
            runtime,
        );
        runtime.bindings = inherited;
        let found = result?;
        if found.is_some() == negative {
            return Ok(false);
        }
        if let Some(slots) = found {
            let mut bindings = pending.program.bindings(&slots, &Bindings::new());
            bindings
                .retain(|name, _| !(name.starts_with("zs") || deferred && name.starts_with("ze")));
            if deferred {
                let last = pending
                    .program
                    .names()
                    .filter_map(|name| {
                        let id = name.strip_prefix('v')?.parse::<usize>().ok()?;
                        let group = pending
                            .program
                            .nfa
                            .group_info()
                            .to_index(PatternID::ZERO, name)?;
                        let (start, end) = pending
                            .program
                            .nfa
                            .group_info()
                            .slots(PatternID::ZERO, group)?;
                        (slots[start].is_some() || slots[end].is_some()).then_some(id)
                    })
                    .max()
                    .unwrap_or(0);
                for id in 1..=last {
                    if let Some(group) = self
                        .nfa
                        .group_info()
                        .to_index(PatternID::ZERO, &format!("v{id}"))
                    {
                        let (start, end) = self
                            .nfa
                            .group_info()
                            .slots(PatternID::ZERO, group)
                            .expect("source capture");
                        thread.slots[start] = None;
                        thread.slots[end] = None;
                    }
                }
            }
            self.seed(&mut thread.slots, &bindings);
        }
        Ok(true)
    }
    fn closure(
        &self,
        active: &mut Active,
        thread: Thread,
        context: &Context<'_>,
        step: &Step,
        runtime: &mut Runtime<'_>,
    ) -> Result<(), Error> {
        active.stack.push(Pending::Visit(thread, None));
        let mut depth = 0;
        while let Some(pending) = active.stack.pop() {
            let mut thread = match pending {
                Pending::Leave(state) => {
                    active.path[state.as_usize()] = 0;
                    depth -= 1;
                    continue;
                }
                Pending::Visit(thread, _) => thread,
            };
            runtime.charge()?;
            if active.path[thread.state.as_usize()] > 0
                || (runtime.options.is_none()
                    && active.visited[thread.state.as_usize()] == active.generation)
            {
                let cycle_depth = active.path[thread.state.as_usize()];
                if cycle_depth > 0 {
                    // An empty repeat finishes its captures before taking the
                    // pending exit. Retain those slots without traversing a cycle.
                    for pending in &mut active.stack {
                        if let Pending::Visit(exit, Some(origin)) = pending
                            && active.path[origin.as_usize()] >= cycle_depth
                        {
                            exit.slots.clone_from(&thread.slots);
                        }
                    }
                }
                continue;
            }
            if runtime.options.is_some()
                && !active.dynamic_seen.insert(DynamicState {
                    state: thread.state,
                    slots: self
                        .source_slots
                        .iter()
                        .map(|&slot| thread.slots[slot])
                        .collect(),
                    pending: thread.pending.as_ref().map(|pending| {
                        (
                            std::sync::Arc::as_ptr(&pending.program) as usize,
                            pending.at,
                        )
                    }),
                    capture_at: thread.capture_at,
                })
            {
                continue;
            }
            depth += 1;
            active.path[thread.state.as_usize()] = depth;
            active.stack.push(Pending::Leave(thread.state));
            active.visited[thread.state.as_usize()] = active.generation;
            match self.nfa.state(thread.state) {
                State::Look { look, next } => {
                    self.note_native_pending(active, &thread);
                    if context.matches(*look) {
                        thread.state = *next;
                        active.stack.push(Pending::Visit(thread, None));
                    }
                }
                State::Capture { next, slot, .. } => {
                    if let Some(guard) = &self.guards[slot.as_usize()] {
                        if !context.boundary() {
                            continue;
                        }
                        if matches!(
                            guard,
                            Guard::Scalar(_)
                                | Guard::Backreference { .. }
                                | Guard::Look { .. }
                                | Guard::Visual
                                | Guard::MatchEdge
                        ) {
                            // Native queues these states before testing their next input.
                            // Our guards test early, but they must still count as
                            // a live Native state when choosing the next start.
                            self.note_native_pending(active, &thread);
                        }
                        match guard {
                            Guard::Never => continue,
                            Guard::Visual
                                if !runtime
                                    .visual
                                    .as_ref()
                                    .is_some_and(|bounds| bounds.contains(&context.at)) =>
                            {
                                continue;
                            }
                            Guard::Visual => {}
                            Guard::Backreference { id, ignore_case } => {
                                let bindings = self.bindings(&thread.slots, &runtime.bindings);
                                let Some(end) = runtime.backreference(
                                    *id,
                                    *ignore_case,
                                    bindings.get(&format!("v{id}")).cloned(),
                                    context.at,
                                )?
                                else {
                                    continue;
                                };
                                if end > context.at {
                                    thread.state = *next;
                                    thread.wake = Some(Delay {
                                        remaining: end - context.at,
                                        prepared: None,
                                    });
                                    active.threads.push(thread);
                                    continue;
                                }
                            }
                            Guard::Atom(atom) => {
                                if matches!(
                                    atom.native,
                                    Some(crate::composition::NativePredicate::Exact(_))
                                ) && atom.marks.is_none()
                                    && !context.atom(atom, context.rune_end)
                                {
                                    continue;
                                }
                                thread.scalar_origin = (matches!(
                                    atom.native,
                                    Some(crate::composition::NativePredicate::Exact(_))
                                ) && atom.marks.is_none())
                                .then_some(context.at);
                                active.threads.push(thread);
                                continue;
                            }
                            Guard::AtomEnd(_) => {}
                            Guard::Transition => {
                                if (context.at == context.length || self.match_follows(*next, 0))
                                    && let Some(pending) = thread.pending.take()
                                    && !self.invisible(&pending, &mut thread, true, runtime)?
                                {
                                    continue;
                                }
                            }
                            Guard::Look {
                                kind,
                                width,
                                program,
                            } => {
                                let pending = PendingLook {
                                    kind: *kind,
                                    width: *width,
                                    program: program.clone(),
                                    at: context.at,
                                };
                                let follows = self.failure_chance(*next, 0);
                                let inside =
                                    program.failure_chance(program.nfa.start_anchored(), 0);
                                let behind =
                                    matches!(kind, crate::Look::Behind | crate::Look::NotBehind);
                                let directly = thread.pending.is_some()
                                    || self.match_follows(*next, 0)
                                    || if behind {
                                        (width.is_some_and(|width| width > 0) || follows == 0)
                                            && follows * 10 < inside
                                    } else {
                                        follows < inside
                                    };
                                if directly {
                                    if !self.invisible(&pending, &mut thread, false, runtime)? {
                                        continue;
                                    }
                                } else {
                                    thread.pending = Some(pending);
                                }
                            }
                            _ if !context.guard(guard, step) => continue,
                            _ => {}
                        }
                    }
                    if matches!(self.guards[slot.as_usize()], Some(Guard::Scalar(_))) {
                        thread.scalar_origin = Some(context.at);
                        if context
                            .alias
                            .is_some_and(|(value, _)| value != 10 || !context.string_mode)
                        {
                            thread.state = scalar_target(
                                &self.nfa,
                                *next,
                                context.current_rune.expect("scalar"),
                            );
                            thread.wake = Some(Delay {
                                remaining: context.rune_end - context.at,
                                prepared: Some((0, context.rune_end)),
                            });
                            active.threads.push(thread);
                            continue;
                        }
                    }
                    thread.slots[slot.as_usize()] = Some(thread.capture_at.unwrap_or(context.at));
                    thread.state = *next;
                    active.stack.push(Pending::Visit(thread, None));
                }
                State::Union { alternates } => {
                    for state in alternates.iter().rev() {
                        active.stack.push(Pending::Visit(
                            Thread {
                                state: *state,
                                slots: thread.slots.clone(),
                                scalar_origin: thread.scalar_origin,
                                wake: None,
                                capture_at: thread.capture_at,
                                pending: thread.pending.clone(),
                            },
                            Some(thread.state),
                        ));
                    }
                }
                State::BinaryUnion { alt1, alt2 } => {
                    active.stack.push(Pending::Visit(
                        Thread {
                            state: *alt2,
                            slots: thread.slots.clone(),
                            scalar_origin: thread.scalar_origin,
                            wake: None,
                            capture_at: thread.capture_at,
                            pending: thread.pending.clone(),
                        },
                        Some(thread.state),
                    ));
                    thread.state = *alt1;
                    active.stack.push(Pending::Visit(thread, None));
                }
                State::Fail => {}
                _ => active.threads.push(thread),
            }
        }
        Ok(())
    }
    /// 最左の一致を探す。`seed_limit`より後ろでは照合を始めない。
    pub fn find_limited(
        &self,
        snapshot: &Snapshot,
        start: usize,
        final_newline: bool,
        seed_limit: Option<usize>,
    ) -> Option<Vec<Option<usize>>> {
        self.run(
            Run {
                start,
                final_newline,
                anchored: false,
                end: None,
                seed_limit,
                bindings: Bindings::new(),
            },
            &mut Runtime {
                snapshot,
                text: "",
                visual: None,
                options: None,
                remaining: 0,
                backreference_cache: None,
                bindings: Bindings::new(),
            },
        )
        .expect("linear execution is infallible")
    }
    pub fn find_line(
        &self,
        snapshot: &Snapshot,
        text: &str,
        start: usize,
        visual: Option<RangeInclusive<usize>>,
        options: &crate::CompileOptions,
    ) -> Result<Option<Vec<Option<usize>>>, Error> {
        self.run(
            Run {
                start,
                final_newline: false,
                anchored: false,
                end: None,
                seed_limit: None,
                bindings: Bindings::new(),
            },
            &mut Runtime {
                snapshot,
                text,
                visual,
                options: Some(options),
                remaining: options.backtrack_limit,
                backreference_cache: None,
                bindings: Bindings::new(),
            },
        )
    }
    fn run(
        &self,
        run: Run,
        runtime: &mut Runtime<'_>,
    ) -> Result<Option<Vec<Option<usize>>>, Error> {
        let mut current = Active::new(self.nfa.states().len());
        let mut next = Active::new(self.nfa.states().len());
        let mut context = Context::new(
            runtime.snapshot,
            run.start,
            run.final_newline,
            self.keyword,
            self.string_mode,
        );
        let mut empty = vec![None; self.nfa.group_info().slot_len()];
        self.seed(&mut empty, &run.bindings);
        let mut step = Step {
            cluster_end: run.start,
            scalar_end: run.start,
            next_start: run.start,
            short: false,
        };
        let mut line_start = run.start;
        if self.accepts_start(&context, &current, line_start) {
            self.closure(
                &mut current,
                Thread {
                    state: self.nfa.start_anchored(),
                    slots: empty.clone(),
                    scalar_origin: None,
                    wake: None,
                    capture_at: None,
                    pending: None,
                },
                &context,
                &step,
                runtime,
            )?;
        }
        let mut found = None;
        loop {
            if context.alias.is_some_and(|(value, _)| value == 0)
                && self.native_start.is_some()
                && current.threads.is_empty()
            {
                current.clear();
                context.advance_source(context.alias.expect("native NUL").1);
                step.next_start = context.at;
                if self.accepts_start(&context, &current, line_start) {
                    self.closure(
                        &mut current,
                        Thread {
                            state: self.nfa.start_anchored(),
                            slots: empty.clone(),
                            scalar_origin: None,
                            wake: None,
                            capture_at: None,
                            pending: None,
                        },
                        &context,
                        &step,
                        runtime,
                    )?;
                }
                continue;
            }
            let byte = context.byte();
            if byte.is_some() && context.at == step.next_start {
                step.short = current
                    .threads
                    .iter()
                    .take_while(|thread| {
                        thread.wake.is_some()
                            || !matches!(self.nfa.state(thread.state), State::Match { .. })
                            || run.end.is_some_and(|end| end != context.at)
                    })
                    .any(|thread| thread.scalar_origin == Some(context.at));
                step.cluster_end = context.cluster_end();
                step.scalar_end = context.rune_end;
                step.next_start = if step.short {
                    context.rune_end
                } else {
                    step.cluster_end
                };
            }
            let mut after = context.clone();
            if byte.is_some() {
                after.advance();
            }
            let mut preceding_scalar = false;
            for mut thread in current.threads.drain(..) {
                if thread.wake.is_none()
                    && let State::Capture { slot, .. } = self.nfa.state(thread.state)
                    && let Some(Guard::Atom(atom)) = &self.guards[slot.as_usize()]
                {
                    let end = if preceding_scalar
                        || (matches!(
                            atom.native,
                            Some(crate::composition::NativePredicate::Exact(_))
                        ) && atom.marks.is_none())
                    {
                        context.rune_end
                    } else {
                        step.cluster_end
                    };
                    if !context.atom(atom, end) {
                        continue;
                    }
                    thread.state =
                        self.atom_out[thread.state.as_usize()].expect("atom continuation");
                    thread.wake = Some(Delay {
                        remaining: 0,
                        prepared: Some((0, end)),
                    });
                }

                if let Some(mut delay) = thread.wake.take() {
                    if byte.is_some() {
                        if delay.prepared.is_none() {
                            let end = if preceding_scalar {
                                context.rune_end
                            } else {
                                step.cluster_end
                            };
                            let consumed = end - context.at;
                            delay.prepared = Some((delay.remaining.saturating_sub(consumed), end));
                        }
                        let (remaining, capture_at) =
                            delay.prepared.expect("scheduled reference step");
                        if after.at == step.next_start {
                            if remaining == 0 {
                                // Native adds capture offsets using the length seen
                                // by this state, then later scalars may shorten the
                                // actual shared input advance.
                                thread.capture_at = Some(capture_at);
                                self.closure(&mut next, thread, &after, &step, runtime)?;
                            } else {
                                thread.wake = Some(Delay {
                                    remaining,
                                    prepared: None,
                                });
                                next.threads.push(thread);
                            }
                        } else {
                            thread.wake = Some(delay);
                            next.threads.push(thread);
                        }
                    }
                    continue;
                }
                preceding_scalar |= thread.scalar_origin == Some(context.at);
                let target = match self.nfa.state(thread.state) {
                    State::Match { .. } => {
                        if run.end.is_none_or(|end| end == context.at) {
                            found = Some(thread.slots);
                            break;
                        }
                        continue;
                    }
                    State::ByteRange { trans } => {
                        byte.filter(|b| trans.matches_byte(*b)).map(|_| trans.next)
                    }
                    State::Sparse(transitions) => byte.and_then(|b| transitions.matches_byte(b)),
                    State::Dense(transitions) => byte.and_then(|b| transitions.matches_byte(b)),
                    _ => unreachable!("closure contains only consuming and match states"),
                };
                if let Some(target) = target {
                    thread.state = target;
                    thread.capture_at = None;
                    self.closure(&mut next, thread, &after, &step, runtime)?;
                }
            }
            let seeding = run.seed_limit.is_none_or(|limit| after.at <= limit);
            if byte.is_none()
                || run.end.is_some_and(|end| context.at >= end)
                || ((found.is_some() || !seeding) && next.threads.is_empty())
            {
                return Ok(found);
            }
            if byte == Some(b'\n') {
                line_start = after.at;
            }
            if found.is_none()
                && !run.anchored
                && seeding
                && after.at == step.next_start
                && self.accepts_start(&after, &next, line_start)
            {
                self.closure(
                    &mut next,
                    Thread {
                        state: self.nfa.start_anchored(),
                        slots: empty.clone(),
                        scalar_origin: None,
                        wake: None,
                        capture_at: None,
                        pending: None,
                    },
                    &after,
                    &step,
                    runtime,
                )?;
            }
            current.clear();
            std::mem::swap(&mut current, &mut next);
            context = after;
        }
    }
    pub fn group(&self, slots: &[Option<usize>], name: Option<&str>) -> Option<Range<usize>> {
        let index = name.map_or(Some(0), |name| {
            self.nfa.group_info().to_index(PatternID::ZERO, name)
        })?;
        let (start, end) = self.nfa.group_info().slots(PatternID::ZERO, index)?;
        Some(slots[start]?..slots[end]?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_reference_does_not_require_a_larger_compiled_pattern() {
        let captured = "a\0\u{301}".repeat(20_000);
        let text = captured.repeat(2);
        let snapshot = rv_core::Buffer::new(text.clone()).snapshot();
        let options = crate::CompileOptions::default();
        let mut runtime = Runtime {
            snapshot: &snapshot,
            text: &text,
            visual: None,
            options: Some(&options),
            remaining: options.backtrack_limit,
            backreference_cache: None,
            bindings: Bindings::new(),
        };
        assert_eq!(
            runtime
                .backreference(1, false, Some(0..captured.len()), captured.len())
                .unwrap(),
            Some(text.len())
        );
    }
}
