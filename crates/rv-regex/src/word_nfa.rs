//! ロープ上のThompson NFA。境界のLookだけをVimの文字種で評価する。
use crate::{Error, cursor::SnapshotCursor};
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
}
#[derive(Clone)]
struct Thread {
    state: StateID,
    slots: Vec<Option<usize>>,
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
    keyword: KeywordSet,
}
fn class(keyword: KeywordSet, c: char) -> u32 {
    if c == '\n' { 0 } else { keyword.class(c) }
}
impl<'a> Context<'a> {
    fn new(snapshot: &'a Snapshot, start: usize, final_newline: bool, keyword: KeywordSet) -> Self {
        let mut position = start;
        let mut previous_byte = None;
        let mut before = 0;
        while let Some(at) = position.checked_sub(1) {
            let (text, offset) = snapshot.chunk_at_byte(at).expect("previous chunk");
            let prefix = &text[..position - offset];
            let character = prefix.chars().next_back().expect("previous character");
            if position == start {
                previous_byte = prefix.as_bytes().last().copied();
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
            cursor: SnapshotCursor::new(snapshot, start, final_newline),
            at: start,
            length: snapshot.len_bytes() + usize::from(final_newline),
            previous_byte,
            before,
            after: 0,
            rune_end: start,
            composing: false,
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
            return;
        }
        let character = self.cursor.text()[self.at - self.cursor.offset()..]
            .chars()
            .next()
            .expect("current character");
        self.composing =
            rv_core::is_composing(character) && self.at > 0 && self.previous_byte != Some(b'\n');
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
            self.read_rune();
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
    pub fn compile(template: &str, keyword: KeywordSet) -> Result<Self, Error> {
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
        Ok(Self { nfa, keyword })
    }
    fn closure(
        &self,
        active: &mut Active,
        state: StateID,
        slots: Vec<Option<usize>>,
        context: &Context<'_>,
    ) {
        active
            .stack
            .push(Pending::Visit(Thread { state, slots }, None));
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
        self.closure(
            &mut current,
            self.nfa.start_anchored(),
            empty.clone(),
            &context,
        );
        let mut found = None;
        loop {
            let byte = context.byte();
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
                    self.closure(&mut next, target, thread.slots, &after);
                }
            }
            if byte.is_none() || (found.is_some() && next.threads.is_empty()) {
                return found;
            }
            if found.is_none() && after.boundary() {
                self.closure(&mut next, self.nfa.start_anchored(), empty.clone(), &after);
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
