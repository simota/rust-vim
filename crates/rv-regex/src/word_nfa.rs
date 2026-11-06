//! 公開Thompson NFAをロープ上で実行し、Vimの文字種・結合列・共有ステップを評価する。
use crate::{Error, composition::Guard, cursor::SnapshotCursor};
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
use std::ops::Range;

pub(super) struct WordNfa {
    nfa: NFA,
    keyword: KeywordSet,
    guards: Vec<Option<Guard>>,
}
#[derive(Clone)]
struct Thread {
    state: StateID,
    slots: Vec<Option<usize>>,
    scalar_origin: Option<usize>,
}
// Native's successful scalar states shorten the input step for all competing
// states before the first match. Keep that decision until the next native step.
struct Step {
    scalar_end: usize,
    next_start: usize,
    short: bool,
}
enum Pending {
    Visit(Thread, Option<StateID>),
    Leave(StateID),
}
struct Active {
    threads: Vec<Thread>,
    stack: Vec<Pending>,
    path: Vec<usize>,
    visited: Vec<u64>,
    generation: u64,
}
impl Active {
    fn new(states: usize) -> Self {
        Self {
            threads: Vec::new(),
            stack: Vec::new(),
            path: vec![0; states],
            visited: vec![0; states],
            generation: 1,
        }
    }
    fn clear(&mut self) {
        self.threads.clear();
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
    cursor: SnapshotCursor<'a>,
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
impl<'a> Context<'a> {
    fn new(snapshot: &'a Snapshot, start: usize, final_newline: bool, keyword: KeywordSet) -> Self {
        let virtual_end = start > snapshot.len_bytes();
        let mut position = if virtual_end { 0 } else { start };
        let mut previous_byte = virtual_end.then_some(b'\n');
        let mut before = 0;
        let mut previous_rune = virtual_end.then_some('\n');
        while let Some(at) = position.checked_sub(1) {
            let (text, offset) = snapshot.chunk_at_byte(at).expect("previous chunk");
            let prefix = &text[..position - offset];
            let character = prefix.chars().next_back().expect("previous character");
            if position == start {
                previous_byte = prefix.as_bytes().last().copied();
                previous_rune = Some(character);
            }
            before = class(keyword, character);
            position -= character.len_utf8();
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
            cursor: SnapshotCursor::new(snapshot, start.min(snapshot.len_bytes()), final_newline),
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
        (self.at < self.length).then(|| self.cursor.chunk()[self.at - self.cursor.offset()])
    }
    fn boundary(&self) -> bool {
        self.byte().is_none_or(|b| b & 0xc0 != 0x80)
    }
    fn read_rune(&mut self) {
        if self.at == self.length {
            self.after = 0;
            self.composing = false;
            self.next_composing = false;
            self.current_rune = None;
            return;
        }
        let character = self.cursor.text()[self.at - self.cursor.offset()..]
            .chars()
            .next()
            .expect("current character");
        self.current_rune = Some(character);
        self.next_composing = rv_core::is_composing(character);
        self.composing = self.next_composing && self.at > 0 && self.previous_byte != Some(b'\n');
        self.after = if self.composing {
            self.before
        } else {
            class(self.keyword, character)
        };
        self.rune_end = self.at + character.len_utf8();
    }
    fn advance(&mut self) {
        self.previous_byte = self.byte();
        self.at += 1;
        if self.at < self.length && self.at == self.cursor.offset() + self.cursor.chunk().len() {
            assert!(self.cursor.advance(), "next snapshot chunk");
        }
        if self.at == self.rune_end {
            self.before = self.after;
            self.previous_rune = self.current_rune;
            self.read_rune();
        }
    }
    fn cluster_end(&self) -> usize {
        let mut cursor = self.cursor.clone();
        let mut at = self.at;
        let mut previous = None;
        while at < self.length {
            if at == cursor.offset() + cursor.chunk().len() && !cursor.advance() {
                break;
            }
            let c = cursor.text()[at - cursor.offset()..]
                .chars()
                .next()
                .expect("cluster scalar");
            if let Some(previous) = previous
                && !crate::composition::joins(previous, c)
            {
                break;
            }
            at += c.len_utf8();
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
            Guard::Scalar(regex) => {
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
            Guard::Marks(required) => {
                let mut cursor = self.cursor.clone();
                let mut at = self.at;
                let mut marks = ['\0'; 6];
                let mut count = 0;
                let mut previous = '\0';
                // NFA_COMPOSING ignores the first scalar for a mark-only atom,
                // and checks membership among the first six following marks.
                for first in [true, false].into_iter().chain(std::iter::repeat(false)) {
                    if at >= self.length {
                        break;
                    }
                    if at == cursor.offset() + cursor.chunk().len() && !cursor.advance() {
                        break;
                    }
                    let c = cursor.text()[at - cursor.offset()..]
                        .chars()
                        .next()
                        .expect("cluster scalar");
                    if first {
                        if c == '\n' {
                            return false;
                        }
                    } else {
                        if !crate::composition::joins(previous, c) {
                            break;
                        }
                        marks[count] = c;
                        count += 1;
                        if count == marks.len() {
                            break;
                        }
                    }
                    previous = c;
                    at += c.len_utf8();
                }
                required.iter().all(|c| marks[..count].contains(c))
            }
        }
    }
    fn matches(&self, look: Look) -> bool {
        match look {
            Look::Start => self.at == 0,
            Look::End => self.at == self.length,
            Look::StartLF => self.at == 0 || self.previous_byte == Some(b'\n'),
            Look::EndLF => self.at == self.length || self.byte() == Some(b'\n'),
            Look::WordStartUnicode => {
                self.boundary() && !self.composing && self.after > 1 && self.before != self.after
            }
            Look::WordEndUnicode => {
                self.boundary() && !self.composing && self.before > 1 && self.before != self.after
            }
            _ => false,
        }
    }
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
            let group = nfa
                .group_info()
                .to_index(PatternID::ZERO, &format!("chk{id}"))
                .expect("guard group");
            let (start, _) = nfa
                .group_info()
                .slots(PatternID::ZERO, group)
                .expect("guard slot");
            guards[start] = Some(guard);
        }
        Ok(Self {
            nfa,
            keyword,
            guards,
        })
    }
    fn closure(
        &self,
        active: &mut Active,
        state: StateID,
        slots: Vec<Option<usize>>,
        context: &Context<'_>,
        scalar_origin: Option<usize>,
        step: &Step,
    ) {
        active.stack.push(Pending::Visit(
            Thread {
                state,
                slots,
                scalar_origin,
            },
            None,
        ));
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
            if active.visited[thread.state.as_usize()] == active.generation {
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
            depth += 1;
            active.path[thread.state.as_usize()] = depth;
            active.stack.push(Pending::Leave(thread.state));
            active.visited[thread.state.as_usize()] = active.generation;
            match self.nfa.state(thread.state) {
                State::Look { look, next } => {
                    if context.matches(*look) {
                        thread.state = *next;
                        active.stack.push(Pending::Visit(thread, None));
                    }
                }
                State::Capture { next, slot, .. } => {
                    if self.guards[slot.as_usize()]
                        .as_ref()
                        .is_some_and(|guard| !context.guard(guard, step))
                    {
                        continue;
                    }
                    if matches!(self.guards[slot.as_usize()], Some(Guard::Scalar(_))) {
                        thread.scalar_origin = Some(context.at);
                    }
                    thread.slots[slot.as_usize()] = Some(context.at);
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
    }
    pub fn find(
        &self,
        snapshot: &Snapshot,
        start: usize,
        final_newline: bool,
    ) -> Option<Vec<Option<usize>>> {
        let mut current = Active::new(self.nfa.states().len());
        let mut next = Active::new(self.nfa.states().len());
        let mut context = Context::new(snapshot, start, final_newline, self.keyword);
        let empty = vec![None; self.nfa.group_info().slot_len()];
        let mut step = Step {
            scalar_end: start,
            next_start: start,
            short: false,
        };
        self.closure(
            &mut current,
            self.nfa.start_anchored(),
            empty.clone(),
            &context,
            None,
            &step,
        );
        let mut found = None;
        loop {
            let byte = context.byte();
            if byte.is_some() && context.at == step.next_start {
                step.short = current
                    .threads
                    .iter()
                    .take_while(|thread| {
                        !matches!(self.nfa.state(thread.state), State::Match { .. })
                    })
                    .any(|thread| thread.scalar_origin == Some(context.at));
                step.scalar_end = context.rune_end;
                step.next_start = if step.short {
                    context.rune_end
                } else {
                    context.cluster_end()
                };
            }
            let mut after = context.clone();
            if byte.is_some() {
                after.advance();
            }
            for thread in current.threads.drain(..) {
                let target = match self.nfa.state(thread.state) {
                    State::Match { .. } => {
                        found = Some(thread.slots);
                        break;
                    }
                    State::ByteRange { trans } => {
                        byte.filter(|b| trans.matches_byte(*b)).map(|_| trans.next)
                    }
                    State::Sparse(transitions) => byte.and_then(|b| transitions.matches_byte(b)),
                    State::Dense(transitions) => byte.and_then(|b| transitions.matches_byte(b)),
                    _ => unreachable!("closure contains only consuming and match states"),
                };
                if let Some(target) = target {
                    self.closure(
                        &mut next,
                        target,
                        thread.slots,
                        &after,
                        thread.scalar_origin,
                        &step,
                    );
                }
            }
            if byte.is_none() || (found.is_some() && next.threads.is_empty()) {
                return found;
            }
            if found.is_none() && after.at == step.next_start {
                self.closure(
                    &mut next,
                    self.nfa.start_anchored(),
                    empty.clone(),
                    &after,
                    None,
                    &step,
                );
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
