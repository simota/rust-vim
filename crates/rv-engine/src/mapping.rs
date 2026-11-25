use crate::{Editor, Effect, Key, KeySource, Mode, QueuedKey, TimerId};
fn same_key(left: &Key, right: &Key) -> bool {
    left.mapping_identity() == right.mapping_identity()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingMode {
    Normal,
    Visual,
    Operator,
    Insert,
    Command,
    // vmapの共有所属を保持する。編集UIの遷移先ではない。
    Select,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingScope {
    Global,
    Buffer,
}
#[derive(Clone, Debug)]
pub struct MappingListing {
    pub modes: Vec<MappingMode>,
    pub lhs: Vec<Key>,
    pub rhs: Vec<Key>,
    pub remap: bool,
    pub script: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct MappingOptions {
    pub remap: bool,
    pub nowait: bool,
    pub unique: bool,
    pub silent: bool,
    pub script: bool,
    pub scope: MappingScope,
}
impl Default for MappingOptions {
    fn default() -> Self {
        Self {
            remap: true,
            nowait: false,
            unique: false,
            silent: false,
            script: false,
            scope: MappingScope::Global,
        }
    }
}
#[derive(Clone)]
struct Definition {
    rhs: Vec<Key>,
    remap: bool,
    simplified: bool,
    nowait: bool,
    order: u64,
    silent: bool,
    script: bool,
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
                .position(|(k, _)| same_key(k, key))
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
            node = &node.children.iter().find(|(k, _)| same_key(k, key))?.1;
        }
        node.definition.as_ref()
    }
    fn remove(&mut self, lhs: &[Key]) {
        if let Some((first, rest)) = lhs.split_first() {
            if let Some(index) = self
                .children
                .iter()
                .position(|(key, _)| same_key(key, first))
            {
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
    fn completion_keys(&self, prefix: &mut Vec<Key>, out: &mut Vec<Vec<Key>>) {
        if self.definition.is_some() {
            out.push(prefix.clone());
        }
        for (key, child) in &self.children {
            prefix.push(*key);
            child.completion_keys(prefix, out);
            prefix.pop();
        }
    }
    fn partial_candidates<'a>(&'a self, scope: usize, candidates: &mut Vec<Candidate<'a>>) {
        for (_, child) in &self.children {
            if let Some(definition) = &child.definition {
                candidates.push(Candidate {
                    scope,
                    length: None,
                    definition,
                });
            }
            child.partial_candidates(scope, candidates);
        }
    }
    fn failed_prefix_length(&self, input: &[QueuedKey]) -> usize {
        let mut node = self;
        for (index, key) in input.iter().enumerate() {
            if node.children.is_empty() {
                return 0;
            }
            let Some((_, child)) = node.children.iter().find(|(k, _)| same_key(k, &key.key)) else {
                return index;
            };
            node = child;
        }
        0
    }
    fn candidates<'a>(
        &'a self,
        input: &[QueuedKey],
        scope: usize,
        out: &mut Vec<Candidate<'a>>,
    ) -> Option<&'a Node> {
        let mut node = self;
        for (index, key) in input.iter().enumerate() {
            if !key.remap {
                return None;
            }
            let (_, child) = node.children.iter().find(|(k, _)| same_key(k, &key.key))?;
            node = child;
            if let Some(definition) = &node.definition {
                out.push(Candidate {
                    scope,
                    length: Some(index + 1),
                    definition,
                });
            }
        }
        (!node.children.is_empty()).then_some(node)
    }
}
struct Candidate<'a> {
    scope: usize,
    length: Option<usize>,
    definition: &'a Definition,
}
fn probe<'a>(
    roots: impl Iterator<Item = &'a Node>,
    input: &[QueuedKey],
    allow_wait: bool,
) -> (Option<(usize, Definition)>, bool) {
    let mut candidates = Vec::new();
    let mut partial_nodes = Vec::new();
    for (scope, root) in roots.enumerate() {
        if let Some(node) = root.candidates(input, scope, &mut candidates) {
            partial_nodes.push((scope, node));
        }
    }
    let longest = candidates
        .iter()
        .max_by_key(|candidate| {
            (
                candidate.length.unwrap(),
                std::cmp::Reverse(candidate.scope),
            )
        })
        .map(|candidate| (candidate.length.unwrap(), candidate.definition));
    let partial = allow_wait && !partial_nodes.is_empty();
    if !partial
        || !candidates
            .iter()
            .any(|candidate| candidate.definition.nowait)
    {
        return (
            longest.map(|(length, definition)| (length, definition.clone())),
            partial,
        );
    }
    for (scope, node) in partial_nodes {
        node.partial_candidates(scope, &mut candidates);
    }
    candidates.sort_by(|a, b| {
        a.scope
            .cmp(&b.scope)
            .then_with(|| b.definition.order.cmp(&a.definition.order))
    });
    let mut best: Option<(usize, &Definition)> = None;
    for candidate in candidates {
        if let Some(length) = candidate.length {
            if best.is_none_or(|(current, _)| length > current) {
                best = Some((length, candidate.definition));
            }
        } else if best.is_none_or(|(_, definition)| !definition.nowait) {
            return (
                best.map(|(length, definition)| (length, definition.clone())),
                true,
            );
        }
    }
    (
        best.map(|(length, definition)| (length, definition.clone())),
        false,
    )
}

#[derive(Default)]
pub(crate) struct Mappings {
    roots: [Node; 6],
    maximum: [usize; 6],
    next_order: u64,
}
pub(crate) struct PendingMapping {
    id: TimerId,
    mode: MappingMode,
    keys: Vec<QueuedKey>,
    expired: bool,
}
pub(crate) enum MappingStep {
    Literal,
    TimedOut,
    Expanded,
    Waiting(Vec<Effect>),
}
pub fn validate_mapping_lhs(keys: &[Key]) -> Result<(), String> {
    mapping_lhs_bytes(keys).map(drop)
}

fn mapping_lhs_bytes(keys: &[Key]) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    for &key in keys {
        // Keep the modifier prefix even when the key has a simplified alias.
        let (key, modifiers) = match key {
            Key::Control(c) => (Key::Char(c), 4),
            Key::Alt(c) => (Key::Char(c), 8),
            Key::Modified {
                character,
                modifiers,
            } => (Key::Char(character), modifiers),
            Key::Special { name, modifiers } => (Key::Special { name, modifiers: 0 }, modifiers),
            key => (key, 0),
        };
        if modifiers != 0 {
            bytes.extend_from_slice(&[0x80, 0xfc, modifiers]);
        }
        let code = key.native_code();
        if code < 0 {
            let [first, second] = (code.unsigned_abs() as u16).to_le_bytes();
            bytes.extend_from_slice(&[0x80, first, second]);
        } else {
            let mut utf8 = [0; 4];
            let legacy;
            let encoded = if let Some(character) = char::from_u32(code as u32) {
                character.encode_utf8(&mut utf8).as_bytes()
            } else {
                legacy = rv_core::ByteText::from_native_codepoint(code as u32)
                    .expect("native mapping character")
                    .to_bytes();
                legacy.as_slice()
            };
            for &byte in encoded {
                if byte == 0x80 {
                    bytes.extend_from_slice(&[0x80, 0xfe, b'X']);
                } else {
                    bytes.push(byte);
                }
            }
        }
        if bytes.len() > 50 {
            return Err("E474: Invalid argument".into());
        }
    }
    if bytes.is_empty() {
        Err("E474: Invalid argument".into())
    } else {
        Ok(bytes)
    }
}
impl Editor {
    fn mapping_table(&self, scope: MappingScope) -> Option<&Mappings> {
        match scope {
            MappingScope::Global => Some(&self.mappings),
            MappingScope::Buffer => self
                .local_mappings
                .get(&self.windows[self.active_window].buffer),
        }
    }
    fn mapping_table_mut(&mut self, scope: MappingScope) -> &mut Mappings {
        match scope {
            MappingScope::Global => &mut self.mappings,
            MappingScope::Buffer => self
                .local_mappings
                .entry(self.windows[self.active_window].buffer)
                .or_default(),
        }
    }
    fn existing_mapping_table_mut(&mut self, scope: MappingScope) -> Option<&mut Mappings> {
        match scope {
            MappingScope::Global => Some(&mut self.mappings),
            MappingScope::Buffer => self
                .local_mappings
                .get_mut(&self.windows[self.active_window].buffer),
        }
    }
    pub fn set_mapping(
        &mut self,
        modes: &[MappingMode],
        lhs: Vec<Key>,
        rhs: Vec<Key>,
        remap: bool,
    ) -> Result<(), String> {
        self.set_mapping_with_options(
            modes,
            lhs,
            rhs,
            MappingOptions {
                remap,
                ..MappingOptions::default()
            },
        )
    }
    pub fn set_mapping_with_options(
        &mut self,
        modes: &[MappingMode],
        lhs: Vec<Key>,
        rhs: Vec<Key>,
        options: MappingOptions,
    ) -> Result<(), String> {
        let encoded_lhs = mapping_lhs_bytes(&lhs)?;
        let duplicate = |table: &Mappings| {
            modes
                .iter()
                .any(|mode| table.roots[*mode as usize].get(&lhs).is_some())
        };
        if options.unique {
            let diagnostic = if options.scope == MappingScope::Buffer && duplicate(&self.mappings) {
                Some("E225: global mapping already exists for ")
            } else if self.mapping_table(options.scope).is_some_and(&duplicate) {
                Some("E227: mapping already exists for ")
            } else {
                None
            };
            if let Some(prefix) = diagnostic {
                let mut bytes = prefix.as_bytes().to_vec();
                bytes.extend_from_slice(&encoded_lhs);
                let mac = self.file_options().format == rv_core::FileFormat::Mac;
                return Err(crate::format_native_message(&bytes, mac)
                    .display()
                    .to_owned());
            }
        }
        let table = self.mapping_table_mut(options.scope);
        let requested = modes
            .iter()
            .fold(0u8, |mask, mode| mask | (1 << (*mode as usize)));
        let reusable = modes
            .iter()
            .filter_map(|mode| {
                table.roots[*mode as usize]
                    .get(&lhs)
                    .map(|definition| definition.order)
            })
            .filter(|order| {
                let active = table
                    .roots
                    .iter()
                    .enumerate()
                    .fold(0u8, |mask, (index, root)| {
                        if root
                            .get(&lhs)
                            .is_some_and(|definition| definition.order == *order)
                        {
                            mask | (1 << index)
                        } else {
                            mask
                        }
                    });
                active & !requested == 0
            })
            .max();
        let order = reusable.unwrap_or_else(|| {
            table.next_order = table
                .next_order
                .checked_add(1)
                .expect("mapping order overflow");
            table.next_order
        });
        for mode in modes {
            let index = *mode as usize;
            table.roots[index].insert(
                &lhs,
                Definition {
                    rhs: rhs.clone(),
                    remap: options.remap && !options.script,
                    simplified: false,
                    nowait: options.nowait,
                    order,
                    silent: options.silent,
                    script: options.script,
                },
            );
            table.maximum[index] = table.maximum[index].max(lhs.len());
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
        self.set_mapping_pair_with_options(
            modes,
            simplified,
            primary,
            rhs,
            MappingOptions {
                remap,
                ..MappingOptions::default()
            },
        )
    }
    pub fn set_mapping_pair_with_options(
        &mut self,
        modes: &[MappingMode],
        simplified: Vec<Key>,
        primary: Vec<Key>,
        rhs: Vec<Key>,
        options: MappingOptions,
    ) -> Result<(), String> {
        if simplified != primary {
            self.set_mapping_with_options(modes, simplified.clone(), rhs.clone(), options)?;
            let table = self.mapping_table_mut(options.scope);
            for mode in modes {
                let mut node = &mut table.roots[*mode as usize];
                for key in &simplified {
                    node = &mut node
                        .children
                        .iter_mut()
                        .find(|(k, _)| same_key(k, key))
                        .unwrap()
                        .1;
                }
                node.definition.as_mut().unwrap().simplified = true;
            }
        }
        self.set_mapping_with_options(modes, primary, rhs, options)
    }
    pub fn report_short_mapping_listing(&mut self, line: crate::ByteText) {
        // Vim writes the matched row over the command without clearing cells to its right.
        if let Some(mut echo) = self
            .completed_command_line_echo()
            .filter(|echo| echo.rows(self.cols) == 1)
            .cloned()
            && !line.as_str().chars().any(char::is_control)
        {
            echo.overwrite_message(&line, self.cols);
            self.report_file_message_echo(&line, echo);
        } else {
            self.report_raw_text_cursor_message(line.as_str().to_owned());
        }
    }
    pub fn mapping_definitions(&self, mode: MappingMode) -> Vec<(Vec<Key>, Vec<Key>, bool)> {
        self.mapping_definitions_in_scope(MappingScope::Global, mode)
    }
    pub fn mapping_completion_keys(
        &self,
        scope: MappingScope,
        modes: &[MappingMode],
    ) -> Vec<Vec<Key>> {
        let mut keys = Vec::new();
        if let Some(table) = self.mapping_table(scope) {
            for &mode in modes {
                table.roots[mode as usize].completion_keys(&mut Vec::new(), &mut keys);
            }
        }
        keys
    }
    pub fn mapping_listing_in_scope(
        &self,
        scope: MappingScope,
        modes: &[MappingMode],
    ) -> Vec<MappingListing> {
        let Some(table) = self.mapping_table(scope) else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        for &mode in modes {
            for (lhs, rhs, remap) in self.mapping_definitions_in_scope(scope, mode) {
                let shared = self.mapping_modes_in_scope(scope, mode, &lhs);
                if modes.iter().find(|requested| shared.contains(requested)) != Some(&mode) {
                    continue;
                }
                let first = match lhs[0] {
                    Key::Native(value) => rv_core::ByteText::from(value).to_bytes()[0],
                    Key::Char('\0') => 0x80,
                    Key::Char(c) => c.encode_utf8(&mut [0; 4]).as_bytes()[0],
                    Key::Enter => b'\r',
                    Key::Escape => 0x1b,
                    _ => 0x80,
                };
                let bucket = if shared.iter().any(|mode| {
                    matches!(
                        mode,
                        MappingMode::Normal
                            | MappingMode::Visual
                            | MappingMode::Select
                            | MappingMode::Operator
                    )
                }) {
                    first
                } else {
                    first ^ 0x80
                };
                let definition = table.roots[mode as usize].get(&lhs).unwrap();
                entries.push((
                    bucket,
                    std::cmp::Reverse(definition.order),
                    MappingListing {
                        modes: shared,
                        lhs,
                        rhs,
                        remap,
                        script: definition.script,
                    },
                ));
            }
        }
        entries.sort_by_key(|(bucket, order, _)| (*bucket, *order));
        entries.into_iter().map(|(_, _, entry)| entry).collect()
    }
    pub fn mapping_definitions_in_scope(
        &self,
        scope: MappingScope,
        mode: MappingMode,
    ) -> Vec<(Vec<Key>, Vec<Key>, bool)> {
        let mut out = Vec::new();
        if let Some(table) = self.mapping_table(scope) {
            table.roots[mode as usize].entries(&mut Vec::new(), &mut out, false);
        }
        out
    }
    pub fn mapping_modes_in_scope(
        &self,
        scope: MappingScope,
        mode: MappingMode,
        lhs: &[Key],
    ) -> Vec<MappingMode> {
        let Some(table) = self.mapping_table(scope) else {
            return Vec::new();
        };
        let Some(definition) = table.roots[mode as usize].get(lhs) else {
            return Vec::new();
        };
        [
            MappingMode::Normal,
            MappingMode::Visual,
            MappingMode::Operator,
            MappingMode::Insert,
            MappingMode::Command,
            MappingMode::Select,
        ]
        .into_iter()
        .filter(|mode| {
            table.roots[*mode as usize]
                .get(lhs)
                .is_some_and(|current| current.order == definition.order)
        })
        .collect()
    }
    pub fn mapping_is_script_only(
        &self,
        scope: MappingScope,
        mode: MappingMode,
        lhs: &[Key],
    ) -> bool {
        self.mapping_table(scope)
            .and_then(|table| table.roots[mode as usize].get(lhs))
            .is_some_and(|definition| definition.script)
    }
    pub fn remove_mapping(&mut self, modes: &[MappingMode], keys: &[Key]) -> Result<(), String> {
        self.remove_mapping_in_scope(MappingScope::Global, modes, keys)
    }
    pub fn remove_mapping_in_scope(
        &mut self,
        scope: MappingScope,
        modes: &[MappingMode],
        keys: &[Key],
    ) -> Result<(), String> {
        validate_mapping_lhs(keys)?;
        self.pending_mapping = None;
        let Some(table) = self.existing_mapping_table_mut(scope) else {
            return Err("E31: No such mapping".into());
        };
        let lhs = modes
            .iter()
            .any(|mode| table.roots[*mode as usize].get(keys).is_some());
        let mut removed = false;
        for mode in modes {
            if lhs {
                if table.roots[*mode as usize].get(keys).is_some() {
                    table.roots[*mode as usize].remove(keys);
                    removed = true;
                }
            } else {
                let mut definitions = Vec::new();
                table.roots[*mode as usize].entries(&mut Vec::new(), &mut definitions, true);
                for (from, rhs, _) in definitions {
                    if rhs == keys {
                        table.roots[*mode as usize].remove(&from);
                        removed = true;
                    }
                }
            }
        }
        if removed {
            Ok(())
        } else {
            Err("E31: No such mapping".into())
        }
    }
    pub fn clear_mappings(&mut self, modes: &[MappingMode]) {
        self.clear_mappings_in_scope(MappingScope::Global, modes);
    }
    pub fn clear_mappings_in_scope(&mut self, scope: MappingScope, modes: &[MappingMode]) {
        self.pending_mapping = None;
        if let Some(table) = self.existing_mapping_table_mut(scope) {
            for mode in modes {
                table.roots[*mode as usize] = Node::default();
                table.maximum[*mode as usize] = 0;
            }
        }
    }
    /// Whether a physical Ctrl-C sets the terminal interrupt flag in this state.
    pub fn physical_ctrl_c_interrupts(&self) -> bool {
        if self.command_line.is_some() && self.command_line_literal {
            return false;
        }
        if self.range_confirmation_is_pending() {
            return false;
        }
        if self.completion_page_active()
            || self.message_acknowledgement.is_some()
            || self.history_output.is_some()
            || self.pending_readonly.is_some()
            || self.pending_shell.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
            || self.pending_ex.is_some()
            || self.pending_substitute.is_some()
            || self.pending_history_output.is_some()
            || !self.normal_frames.is_empty()
            || self.global.is_some()
            || self.macro_active
        {
            return true;
        }
        let mode = if self.command_line.is_some() {
            MappingMode::Command
        } else {
            match self.mode {
                Mode::Insert => MappingMode::Insert,
                Mode::Visual { .. } => MappingMode::Visual,
                Mode::Normal if self.parser.operator_pending() => MappingMode::Operator,
                Mode::Normal => MappingMode::Normal,
            }
        };
        !std::iter::once(&self.mappings)
            .chain(self.mapping_table(MappingScope::Buffer))
            .any(|table| {
                table.roots[mode as usize]
                    .children
                    .iter()
                    .any(|(key, _)| *key == Key::Char('\x03'))
            })
    }
    fn mapping_mode(&self) -> Option<MappingMode> {
        if self.range_confirmation_is_pending() || self.file_change_active() {
            return None;
        }
        if self.completion_page_active()
            || self.message_acknowledgement.is_some()
            || self.pending_substitute.is_some()
            || self.record_register_pending
            || self.command_line_register.is_some()
            || self.command_line_literal
            || self.insert_literal.is_some()
        {
            return None;
        }
        if self.command_line.is_some() {
            return (!self.paste_enabled()).then_some(MappingMode::Command);
        }
        match self.mode {
            Mode::Insert if self.paste_enabled() && self.paste_toggle_keys.is_empty() => None,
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
        let local = self.mapping_table(MappingScope::Buffer);
        let local_root = local.map(|table| &table.roots[mode as usize]);
        let toggle = if matches!(mode, MappingMode::Normal | MappingMode::Insert) {
            self.paste_toggle_keys.as_slice()
        } else {
            &[]
        };
        if toggle.is_empty()
            && root.children.is_empty()
            && local_root.is_none_or(|root| root.children.is_empty())
        {
            self.pending_mapping = None;
            return MappingStep::Literal;
        }
        let (keys, barrier) = self.input.mapping_prefix(
            self.mappings.maximum[mode as usize]
                .max(local.map_or(0, |table| table.maximum[mode as usize]))
                .max(toggle.len())
                + 1,
        );
        if keys.is_empty() {
            self.pending_mapping = None;
            return MappingStep::Literal;
        }
        let expired = self
            .pending_mapping
            .as_ref()
            .is_some_and(|wait| wait.mode == mode && wait.keys == keys && wait.expired);
        let (best, mut incomplete) = if mode == MappingMode::Insert && self.paste_enabled() {
            (None, false)
        } else {
            probe(
                local_root.into_iter().chain(std::iter::once(root)),
                &keys,
                !barrier && !expired,
            )
        };
        if best.is_none()
            && !incomplete
            && !expired
            && !toggle.is_empty()
            && toggle.iter().zip(&keys).all(|(expected, received)| {
                let key = received.key;
                same_key(expected, &key)
                    || key
                        .merge_character_modifier()
                        .is_some_and(|key| same_key(expected, &key))
            })
        {
            if keys.len() >= toggle.len() {
                let length = toggle.len();
                self.pending_mapping = None;
                for _ in 0..length {
                    let key = self.input.pop_front().expect("pastetoggle key");
                    self.note_input_source(key);
                    if !key.source.is_internal() {
                        self.input_buffer_event(crate::InputBufferEvent::Consume(key));
                    }
                }
                self.clear_completed_command_line_echo();
                let paste = !self.paste_enabled();
                self.set_option("paste", crate::OptionValue::Bool(paste))
                    .expect("paste boolean");
                return MappingStep::Expanded;
            }
            incomplete = true;
        }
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
        if !expired && self.input.has_terminal_front() {
            let failed = local_root
                .into_iter()
                .chain(std::iter::once(root))
                .map(|root| root.failed_prefix_length(&keys))
                .max()
                .unwrap_or(0);
            if best.as_ref().is_some_and(|(length, _)| failed >= *length) {
                self.pending_mapping = None;
                return MappingStep::Literal;
            }
        }
        self.pending_mapping = None;
        let Some((length, definition)) = best else {
            return if expired {
                MappingStep::TimedOut
            } else {
                MappingStep::Literal
            };
        };
        let recorded_start = keys[..length]
            .iter()
            .any(|key| key.source == KeySource::Typed)
            .then(|| self.recording_length())
            .flatten();
        let observed_prefix = self
            .input_buffer_events
            .as_ref()
            .filter(|_| !keys[..length].iter().any(|key| key.source.is_internal()))
            .map(|_| keys[..length].to_vec());
        let inherited_silent = self.input.front_is_silent();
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
            if let Some(prefix) = observed_prefix {
                self.input_buffer_event(crate::InputBufferEvent::Mapping {
                    prefix,
                    replacement: Vec::new(),
                });
            }
            self.fail_global();
            self.flush_generated_input();
            self.message = Some("マッピングの再帰が深すぎます".into());
            return MappingStep::Expanded;
        }
        if let Some(prefix) = observed_prefix {
            self.input_buffer_event(crate::InputBufferEvent::Mapping {
                prefix,
                replacement: definition.rhs.clone(),
            });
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
        self.input
            .prepend_with_silence(rhs, 1, inherited_silent || definition.silent);
        MappingStep::Expanded
    }
    pub(crate) fn mapping_timer(&mut self, id: TimerId) -> Option<Vec<Effect>> {
        let wait = self.pending_mapping.as_mut().filter(|wait| wait.id == id)?;
        wait.expired = true;
        Some(self.drain_input())
    }
    pub fn mapping_timer_is_waiting(&self, id: TimerId) -> bool {
        self.pending_mapping
            .as_ref()
            .is_some_and(|wait| wait.id == id && !wait.expired)
    }
    /// Display the temporary character while a mapping read is blocked.
    pub fn set_mapping_wait_preview(&mut self, enabled: bool) -> bool {
        let visible = enabled
            && self.mapping_is_waiting()
            && (self.mode == Mode::Insert || self.command_line.is_some());
        let changed = self.mapping_wait_preview != visible;
        self.mapping_wait_preview = visible;
        changed
    }
    pub fn mapping_wait_preview(&self) -> Option<char> {
        if !self.mapping_wait_preview {
            return None;
        }
        let wait = self.pending_mapping.as_ref().filter(|wait| !wait.expired)?;
        let Key::Char(c) = wait.keys.last()?.key else {
            return None;
        };
        (c.is_ascii() && !c.is_ascii_control()).then_some(c)
    }
    pub fn mapping_is_waiting(&self) -> bool {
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
