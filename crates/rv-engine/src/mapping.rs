use crate::{Editor, Effect, Key, KeySource, Mode, QueuedKey, TimerId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingMode {
    Normal,
    Visual,
    Operator,
    Insert,
    Command,
}
#[derive(Clone)]
struct Definition {
    rhs: Vec<Key>,
    remap: bool,
    simplified: bool,
}
#[derive(Default)]
struct Node {
    children: Vec<(Key, Node)>,
    definition: Option<Definition>,
}
impl Node {
    fn insert(&mut self, lhs: &[Key], definition: Definition) {
        let mut node = self;
        for key in lhs {
            let index = node
                .children
                .iter()
                .position(|(k, _)| k == key)
                .unwrap_or_else(|| {
                    node.children.push((*key, Node::default()));
                    node.children.len() - 1
                });
            node = &mut node.children[index].1;
        }
        node.definition = Some(definition);
    }
    fn get(&self, lhs: &[Key]) -> Option<&Definition> {
        let mut node = self;
        for key in lhs {
            node = &node.children.iter().find(|(k, _)| k == key)?.1;
        }
        node.definition.as_ref()
    }
    fn remove(&mut self, lhs: &[Key]) {
        if let Some((first, rest)) = lhs.split_first() {
            if let Some(index) = self.children.iter().position(|(key, _)| key == first) {
                let child = &mut self.children[index].1;
                child.remove(rest);
                if child.children.is_empty() && child.definition.is_none() {
                    self.children.remove(index);
                }
            }
        } else {
            self.definition = None;
        }
    }
    fn entries(
        &self,
        prefix: &mut Vec<Key>,
        out: &mut Vec<(Vec<Key>, Vec<Key>, bool)>,
        include_simplified: bool,
    ) {
        if let Some(definition) = &self.definition
            && (include_simplified || !definition.simplified)
        {
            out.push((prefix.clone(), definition.rhs.clone(), definition.remap));
        }
        for (key, child) in &self.children {
            prefix.push(*key);
            child.entries(prefix, out, include_simplified);
            prefix.pop();
        }
    }
    fn probe(&self, input: &[QueuedKey]) -> (Option<(usize, Definition)>, bool) {
        let mut node = self;
        let mut best = None;
        for (index, key) in input.iter().enumerate() {
            if !key.remap {
                return (best, false);
            }
            let Some((_, child)) = node.children.iter().find(|(k, _)| *k == key.key) else {
                return (best, false);
            };
            node = child;
            if let Some(definition) = &node.definition {
                best = Some((index + 1, definition.clone()));
            }
        }
        (best, !node.children.is_empty())
    }
}
#[derive(Default)]
pub(crate) struct Mappings {
    roots: [Node; 5],
    maximum: [usize; 5],
}
pub(crate) struct PendingMapping {
    id: TimerId,
    mode: MappingMode,
    keys: Vec<QueuedKey>,
    expired: bool,
}
pub(crate) enum MappingStep {
    Literal,
    Expanded,
    Waiting(Vec<Effect>),
}
fn validate_lhs(keys: &[Key]) -> Result<(), String> {
    let encoded_len: usize = keys
        .iter()
        .map(|key| {
            let (prefix, c) = match key {
                Key::Char('\0') | Key::Backspace => return 3,
                Key::Char(c) => (0, *c),
                Key::Alt(c) | Key::Control(c) => (3, *c),
                Key::Enter | Key::Escape => return 1,
            };
            let mut bytes = [0; 4];
            prefix
                + if c == '\0' {
                    3
                } else {
                    c.encode_utf8(&mut bytes)
                        .bytes()
                        .map(|byte| if byte == 0x80 { 3 } else { 1 })
                        .sum::<usize>()
                }
        })
        .sum();
    if keys.is_empty() || encoded_len > 50 {
        Err("マッピング左辺は内部符号化で1〜50バイトにしてください".into())
    } else {
        Ok(())
    }
}
impl Editor {
    pub fn set_mapping(
        &mut self,
        modes: &[MappingMode],
        lhs: Vec<Key>,
        rhs: Vec<Key>,
        remap: bool,
    ) -> Result<(), String> {
        validate_lhs(&lhs)?;
        for mode in modes {
            let index = *mode as usize;
            self.mappings.roots[index].insert(
                &lhs,
                Definition {
                    rhs: rhs.clone(),
                    remap,
                    simplified: false,
                },
            );
            self.mappings.maximum[index] = self.mappings.maximum[index].max(lhs.len());
        }
        self.pending_mapping = None;
        Ok(())
    }
    pub fn set_mapping_pair(
        &mut self,
        modes: &[MappingMode],
        simplified: Vec<Key>,
        primary: Vec<Key>,
        rhs: Vec<Key>,
        remap: bool,
    ) -> Result<(), String> {
        if simplified != primary {
            self.set_mapping(modes, simplified.clone(), rhs.clone(), remap)?;
            for mode in modes {
                let mut node = &mut self.mappings.roots[*mode as usize];
                for key in &simplified {
                    node = &mut node.children.iter_mut().find(|(k, _)| k == key).unwrap().1;
                }
                node.definition.as_mut().unwrap().simplified = true;
            }
        }
        self.set_mapping(modes, primary, rhs, remap)
    }
    pub fn mapping_definitions(&self, mode: MappingMode) -> Vec<(Vec<Key>, Vec<Key>, bool)> {
        let mut out = Vec::new();
        self.mappings.roots[mode as usize].entries(&mut Vec::new(), &mut out, false);
        out
    }
    pub fn remove_mapping(&mut self, modes: &[MappingMode], keys: &[Key]) -> Result<(), String> {
        validate_lhs(keys)?;
        let lhs = modes
            .iter()
            .any(|mode| self.mappings.roots[*mode as usize].get(keys).is_some());
        let mut removed = false;
        for mode in modes {
            if lhs {
                if self.mappings.roots[*mode as usize].get(keys).is_some() {
                    self.mappings.roots[*mode as usize].remove(keys);
                    removed = true;
                }
            } else {
                let mut definitions = Vec::new();
                self.mappings.roots[*mode as usize].entries(
                    &mut Vec::new(),
                    &mut definitions,
                    true,
                );
                for (from, rhs, _) in definitions {
                    if rhs == keys {
                        self.mappings.roots[*mode as usize].remove(&from);
                        removed = true;
                    }
                }
            }
        }
        self.pending_mapping = None;
        if removed {
            Ok(())
        } else {
            Err("マッピングがありません".into())
        }
    }
    pub fn clear_mappings(&mut self, modes: &[MappingMode]) {
        for mode in modes {
            self.mappings.roots[*mode as usize] = Node::default();
            self.mappings.maximum[*mode as usize] = 0;
        }
        self.pending_mapping = None;
    }
    fn mapping_mode(&self) -> Option<MappingMode> {
        if self.message_acknowledgement.is_some()
            || self.pending_substitute.is_some()
            || self.record_register_pending
            || self.command_line_register
        {
            return None;
        }
        if self.command_line.is_some() {
            return Some(MappingMode::Command);
        }
        match self.mode {
            Mode::Insert => Some(MappingMode::Insert),
            _ if !self.parser.mapping_allowed() => None,
            Mode::Visual { .. } => Some(MappingMode::Visual),
            Mode::Normal if self.parser.operator_pending() => Some(MappingMode::Operator),
            Mode::Normal => Some(MappingMode::Normal),
        }
    }
    pub(crate) fn prepare_mapping(&mut self) -> MappingStep {
        let Some(mode) = self.mapping_mode() else {
            self.pending_mapping = None;
            return MappingStep::Literal;
        };
        let root = &self.mappings.roots[mode as usize];
        if root.children.is_empty() {
            self.pending_mapping = None;
            return MappingStep::Literal;
        }
        let (keys, barrier) = self
            .input
            .mapping_prefix(self.mappings.maximum[mode as usize] + 1);
        if keys.is_empty() {
            self.pending_mapping = None;
            return MappingStep::Literal;
        }
        let (best, incomplete) = root.probe(&keys);
        if incomplete && !barrier {
            let same = self
                .pending_mapping
                .as_ref()
                .filter(|wait| wait.mode == mode && wait.keys == keys);
            if !same.is_some_and(|wait| wait.expired) {
                if same.is_some() {
                    return MappingStep::Waiting(Vec::new());
                }
                self.next_timer = self.next_timer.checked_add(1).expect("timer ID overflow");
                let id = TimerId(self.next_timer);
                self.pending_mapping = Some(PendingMapping {
                    id,
                    mode,
                    keys,
                    expired: false,
                });
                let effects =
                    if matches!(self.option("timeout"), Some(crate::OptionValue::Bool(true))) {
                        vec![Effect::SetTimer {
                            id,
                            after: self.timeoutlen,
                        }]
                    } else {
                        Vec::new()
                    };
                return MappingStep::Waiting(effects);
            }
        }
        self.pending_mapping = None;
        let Some((length, definition)) = best else {
            return MappingStep::Literal;
        };
        let recorded_start = keys[..length]
            .iter()
            .any(|key| key.source == KeySource::Typed)
            .then(|| self.recording_length())
            .flatten();
        let mut lhs = Vec::new();
        for _ in 0..length {
            let key = self.input.pop_front().expect("mapping LHS");
            self.note_input_source(key);
            lhs.push(key.key);
        }
        if let Some(start) = recorded_start {
            self.pending_record_start = Some(
                self.pending_record_start
                    .map_or(start, |pending| pending.min(start)),
            );
        }
        self.mapping_depth += 1;
        let maximum = match self.option("maxmapdepth") {
            Some(crate::OptionValue::Int(value)) => *value as usize,
            _ => 1000,
        };
        if self.mapping_depth >= maximum {
            self.fail_global();
            self.flush_generated_input();
            self.message = Some("マッピングの再帰が深すぎます".into());
            return MappingStep::Expanded;
        }
        let skip_first = definition.remap && definition.rhs.starts_with(&lhs);
        let rhs = definition
            .rhs
            .into_iter()
            .enumerate()
            .map(|(index, key)| QueuedKey {
                key,
                source: KeySource::Mapped,
                remap: definition.remap && !(skip_first && index == 0),
            })
            .collect();
        self.input.prepend(rhs, 1);
        MappingStep::Expanded
    }
    pub(crate) fn mapping_timer(&mut self, id: TimerId) -> Option<Vec<Effect>> {
        let wait = self.pending_mapping.as_mut().filter(|wait| wait.id == id)?;
        wait.expired = true;
        Some(self.drain_input())
    }
    pub(crate) fn mapping_is_waiting(&self) -> bool {
        self.pending_mapping
            .as_ref()
            .is_some_and(|wait| !wait.expired)
    }
    pub(crate) fn cancel_mapping(&mut self) {
        self.pending_mapping = None;
        self.mapping_depth = 0;
        self.pending_record_start = None;
        self.current_record_start = None;
    }
}
