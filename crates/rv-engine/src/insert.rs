use crate::{Editor, Key, Mode, emacs_keys::EmacsKey};
use rv_core::{ByteText, Pos, Transaction};

impl Editor {
    fn previous_pos(&self, pos: Pos) -> Option<Pos> {
        let byte = self
            .buffer()
            .line_content(pos.line)?
            .editing_previous_boundary(pos.byte)?;
        Some(Pos { byte, ..pos })
    }

    fn backspace_allows(&self, flag: u8) -> bool {
        let Some(crate::OptionValue::Str(value)) = self.option("backspace") else {
            unreachable!("backspace option")
        };
        // Vim's can_bs() reads a level digit, otherwise searches the flag byte.
        match value.as_encoded_bytes() {
            b"3" => true,
            b"2" => flag != b'p',
            b"1" => flag != b's',
            b"0" => false,
            value => value.contains(&flag),
        }
    }

    fn insert_deletion(&self, key: Key, pos: Pos) -> Option<std::ops::Range<rv_core::NativePos>> {
        let native = |pos| {
            self.buffer()
                .native_position(pos)
                .expect("deletion position")
        };
        let here = native(pos);
        if is_insert_delete(key) {
            let line = self.buffer().line_content(pos.line).expect("cursor line");
            let end = if let Some(byte) = line.editing_next_boundary(pos.byte) {
                Pos { byte, ..pos }
            } else if self.backspace_allows(b'o') && pos.line + 1 < self.buffer().line_count() {
                Pos {
                    line: pos.line + 1,
                    byte: 0,
                }
            } else {
                return None;
            };
            return Some(here..native(end));
        }
        if !self.backspace_allows(b's')
            && (self.insert_arrow_used
                || (here.line, here.column) <= (self.insert_start.line, self.insert_start.column))
        {
            return None;
        }
        let start = if pos.byte > 0 && matches!(key, Key::Char('\x17' | '\x15')) {
            Pos {
                byte: self.insert_word_deletion_start(pos, key == Key::Char('\x15'))?,
                ..pos
            }
        } else if pos.byte > 0 {
            self.previous_pos(pos)?
        } else if pos.line > 0 && self.backspace_allows(b'o') {
            let line = pos.line - 1;
            Pos {
                line,
                byte: self
                    .buffer()
                    .line_content(line)
                    .expect("previous line")
                    .len_bytes(),
            }
        } else {
            return None;
        };
        Some(native(start)..here)
    }

    pub(super) fn enter_insert(&mut self, entry: char) {
        if self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        self.insert_arrow_used = false;
        self.command_line_redraw_generation = self.command_line_redraw_generation.wrapping_add(1);
        if self.show_mode() {
            self.command_line_echo = None;
        }
        if self.history_message_keeps_text_cursor() {
            self.clear_history_report();
            self.message = None;
        }
        self.begin_insert_change(entry);
        self.generated_insert_run = false;
        self.terminal_insert_run = 0;
        self.insert_undo_saved = false;
        self.insert_count = 1;
        self.insert_open_line = matches!(entry, 'o' | 'O');
        self.did_ai = false;
        self.inserted_space = false;
        self.insert_register_pending = false;
        self.insert_completion = None;
        self.insert_completion_missed = false;
        self.clear_lsp_completion();
        self.replace_stack = (entry == 'R').then(Vec::new);
        let pos = self.windows[self.active_window].cursor;
        let content = self.buffer().line_content(pos.line).expect("cursor line");
        let byte = match entry {
            'a' => content.editing_next_boundary(pos.byte).unwrap_or(pos.byte),
            'I' => content
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or(content.len_bytes(), |(byte, _)| byte),
            'A' | 'o' => content.len_bytes(),
            'O' => 0,
            _ => pos.byte,
        };
        self.mode = Mode::Insert;
        self.set_cursor(Pos {
            line: pos.line,
            byte,
        });
        if matches!(entry, 'o' | 'O') {
            self.insert_key_with_policy(
                Key::Enter,
                rv_core::MarkPolicy::Linewise {
                    at: pos.line + usize::from(entry == 'o'),
                    deleted: 0,
                    inserted: 1,
                },
                Some(pos),
                false,
                None,
            );
            if entry == 'O' {
                self.set_cursor(Pos {
                    line: pos.line,
                    byte: 0,
                });
                if self.bool_option("autoindent") {
                    let text = self.line_string(pos.line + 1);
                    let width = crate::everyday_edit::indent_width(&text, self.tab_width());
                    let indent = crate::everyday_edit::indent_string(
                        width,
                        self.tab_width(),
                        self.bool_option("expandtab"),
                    );
                    if !indent.is_empty() {
                        let at = self
                            .buffer()
                            .pos_to_byte(Pos {
                                line: pos.line,
                                byte: 0,
                            })
                            .expect("opened line");
                        let cursor = self.windows[self.active_window].cursor;
                        self.with_context_marks(|buffer| {
                            buffer.apply(Transaction {
                                undo_save: rv_core::UndoSave::Continue,
                                mark_policy: rv_core::MarkPolicy::Text,
                                edits: vec![rv_core::Edit {
                                    range: at..at,
                                    text: indent.clone().into(),
                                }],
                                cursor_before: cursor,
                                cursor_after: cursor,
                            })
                        });
                        self.set_cursor(Pos {
                            line: pos.line,
                            byte: indent.len(),
                        });
                    }
                    self.did_ai = true;
                }
            }
        }
        if matches!(entry, 'o' | 'O') {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].set_change_mark(self.windows[self.active_window].cursor);
        }
        self.insert_undo_saved = false;
        let pos = self.windows[self.active_window].cursor;
        self.insert_start = self.buffer().native_position(pos).expect("insert start");
        self.insert_recording = Some(Vec::new());
    }

    fn insert_arrow(&mut self, key: Key) {
        // Replace-mode history is tied to the cursor; after a move, Backspace
        // only moves left instead of restoring characters elsewhere.
        if let Some(stack) = self.replace_stack.as_mut() {
            stack.clear();
        }
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let desired = self.windows[self.active_window].desired_column;
        let (next, desired) = match key {
            Key::Left => (
                Pos {
                    byte: line.editing_previous_boundary(pos.byte).unwrap_or(pos.byte),
                    ..pos
                },
                None,
            ),
            Key::Right => (
                Pos {
                    byte: line.editing_next_boundary(pos.byte).unwrap_or(pos.byte),
                    ..pos
                },
                None,
            ),
            Key::Special { .. } if key.horizontal_word().is_some() => {
                let (forward, _) = key.horizontal_word().expect("horizontal word key");
                let key = if forward { 'w' } else { 'b' };
                (
                    crate::word::visual_destination(self.buffer(), pos, key, 1).0,
                    None,
                )
            }
            Key::Special { .. } if key.line_edge().is_some() => {
                let edge = key.line_edge().expect("line-edge key");
                let line = if edge.control {
                    if edge.end {
                        self.buffer().line_count() - 1
                    } else {
                        0
                    }
                } else {
                    pos.line
                };
                let byte = if edge.end {
                    self.buffer()
                        .line_content(line)
                        .expect("edge line")
                        .len_bytes()
                } else {
                    0
                };
                let column = if edge.end {
                    crate::motion::Column::End
                } else {
                    crate::motion::Column::Cells(0)
                };
                (Pos { line, byte }, Some(column))
            }
            Key::Up | Key::Down => {
                if (key == Key::Up && pos.line == 0)
                    || (key == Key::Down && pos.line + 1 == self.buffer().line_count())
                {
                    return;
                }
                crate::motion::visual_destination(
                    self.buffer(),
                    pos,
                    if key == Key::Up { 'k' } else { 'j' },
                    desired,
                    1,
                    self.text_metrics(),
                )
                .expect("cursor destination")
            }
            _ => unreachable!("arrow key"),
        };
        if next != pos || key.line_edge().is_some() {
            if let Some(record) = self.insert_recording.take() {
                let id = self.windows[self.active_window].buffer;
                let start = self.buffer().native_mark_position(self.insert_start);
                self.buffers[id].set_operation_marks(start, pos);
                self.finish_insert_segment(&record);
                self.last_insert = Some(record);
            }
            self.insert_arrow_used = true;
            self.insert_count = 1;
            self.insert_open_line = false;
            self.generated_insert_run = false;
            self.set_cursor(next);
            self.windows[self.active_window].desired_column = desired;
        }
    }

    pub(super) fn insert_key(&mut self, key: Key) {
        self.clear_lsp_completion();
        if !matches!(key, Key::Char(c) if c.is_ascii() && !c.is_ascii_control()) {
            self.terminal_insert_run = 0;
        }
        if let Some(mut literal) = self.insert_literal.take() {
            let code = key.native_code() as i32;
            let protocol = (!literal.no_reduce_keys
                && self
                    .current_input
                    .is_some_and(|input| input.source == crate::KeySource::Typed))
            .then(|| self.consume_literal_protocol(code))
            .flatten();
            let (value, replay) = if let Key::Native(value) = key {
                (value.value() as i32, false)
            } else if let Some(decoded) = literal.push(protocol.map_or(code, |(code, _)| code)) {
                decoded
            } else {
                self.insert_literal = Some(literal);
                return;
            };
            if let Some(codepoint) = u32::try_from(value).ok().and_then(|value| {
                rv_core::NativeCodepoint::new(if value == 10 { 0 } else { value })
            }) {
                self.insert_resolved_key(Key::Native(codepoint), true, None);
            } else if value < 0 {
                let modifiers = protocol.map_or_else(
                    || match key {
                        Key::Special { modifiers, .. } => modifiers,
                        _ => 0,
                    },
                    |(_, modifiers)| modifiers,
                );
                self.insert_symbolic_literal(value, modifiers);
            }
            if replay && let Some(mut input) = self.current_input {
                input.key = if let Some((code, modifiers)) = protocol {
                    if let Some(character) = u32::try_from(code).ok().and_then(char::from_u32) {
                        Key::received_character(character, modifiers)
                    } else if let Some(identity) =
                        code.checked_neg().and_then(|code| u16::try_from(code).ok())
                    {
                        Key::from_terminal_code(identity.to_le_bytes(), modifiers)
                    } else {
                        return;
                    }
                } else {
                    key
                };
                self.prepend_keys(vec![input]);
            }
            return;
        }
        if std::mem::take(&mut self.insert_register_pending) {
            self.insert_register(key);
            return;
        }
        if matches!(
            key,
            Key::Char('\x16' | '\x11') | Key::Control('\x16' | '\x11')
        ) || matches!(key, Key::Modified { modifiers: 2 | 4 | 6, .. }
            if matches!(key.native_code(), 17 | 22))
        {
            self.insert_literal = Some(crate::command_line_literal::LiteralNumber::start(key));
            return;
        }
        if self.emacs_keys_enabled()
            && let Some(emacs) = EmacsKey::from_key(key)
        {
            match emacs.insert_key() {
                Some(target) => self.insert_resolved_key(target, false, None),
                None => self.insert_kill_line(),
            }
            return;
        }
        self.insert_resolved_key(key, false, None);
    }

    fn insert_kill_line(&mut self) {
        let delete = Key::from_terminal_code(*b"kD", 0);
        loop {
            let pos = self.windows[self.active_window].cursor;
            let len = self
                .buffer()
                .line_content(pos.line)
                .expect("cursor line")
                .len_bytes();
            if pos.byte >= len {
                return;
            }
            let version = self.buffer().version();
            self.insert_resolved_key(delete, false, None);
            if self.buffer().version() == version {
                return;
            }
        }
    }

    fn insert_symbolic_literal(&mut self, code: i32, modifiers: u8) {
        let Some(name) = self
            .ex_handler
            .as_ref()
            .and_then(|handler| handler.command_line_special_key(code, modifiers))
        else {
            return;
        };
        if !name.as_str().starts_with('<') || !name.as_str().ends_with('>') {
            return;
        }
        let prefix = name.slice(0..name.len() - 1);
        let lead =
            Key::Native(rv_core::NativeCodepoint::new(u32::from('<')).expect("literal lead"));
        if self.reject_unmodifiable() {
            return;
        }
        self.insert_resolved_key(lead, true, Some(&prefix));
        self.generated_insert_run = false;
        self.prepend_script(vec![Key::Char('>')]);
    }

    fn insert_resolved_key(&mut self, key: Key, quoted: bool, literal_prefix: Option<&ByteText>) {
        self.insert_completion_missed = false;
        if !quoted && self.completion_key(key) {
            return;
        }
        if matches!(key, Key::Left | Key::Right | Key::Up | Key::Down)
            || key.line_edge().is_some()
            || key.horizontal_word().is_some()
        {
            self.insert_arrow(key);
            return;
        }
        let key = match key {
            Key::Control(c) | Key::Modified { character: c, .. } => Key::Char(c),
            Key::Alt(c) => Key::Char(if c.is_ascii() {
                char::from(c as u8 | 0x80)
            } else {
                c
            }),
            key => key,
        };
        if !quoted
            && let Key::Char(c) = key
            && self.insert_control_key(c)
        {
            return;
        }
        if !quoted && key == Key::Backspace && self.insert_control_key('\x08') {
            return;
        }
        if key == Key::Char(' ') {
            self.inserted_space = true;
        }
        if (matches!(key, Key::Enter | Key::Native(_))
            || matches!(key, Key::Char(c) if !c.is_ascii_control() || matches!(c, '\t' | '\x0c')))
            && self.reject_unmodifiable()
        {
            return;
        }
        let deletes = matches!(key, Key::Backspace | Key::Char('\x08' | '\x17' | '\x15'))
            || is_insert_delete(key);
        if deletes
            && self
                .insert_deletion(key, self.windows[self.active_window].cursor)
                .is_none()
        {
            return;
        }
        if self.insert_arrow_used
            && (deletes
                || matches!(key, Key::Enter)
                || matches!(key, Key::Native(_))
                || matches!(key, Key::Char(c) if !c.is_ascii_control() || matches!(c, '\t' | '\x0c')))
        {
            self.insert_arrow_used = false;
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].close_undo_group();
            self.insert_undo_saved = false;
            self.insert_start = self
                .buffer()
                .native_position(self.windows[self.active_window].cursor)
                .expect("insert start");
            self.begin_insert_change('i');
            self.insert_recording = Some(Vec::new());
        }
        if self.replace_stack.is_some()
            && matches!(key, Key::Backspace | Key::Char('\x08'))
            && self.replace_backspace()
        {
            return;
        }
        if key == Key::Escape && std::mem::take(&mut self.did_ai) && !self.insert_arrow_used {
            self.remove_untouched_autoindent();
        }
        // Vim's ins_bs() keeps did_ai unless it joins lines.
        let keeps_ai = matches!(key, Key::Enter | Key::Escape)
            || (matches!(key, Key::Backspace | Key::Char('\x08' | '\x17' | '\x15'))
                && self.windows[self.active_window].cursor.byte > 0);
        if !keeps_ai {
            self.did_ai = false;
        }
        if key == Key::Escape {
            let arrow_used = self.insert_arrow_used;
            self.insert_arrow_used = false;
            if self.message.as_deref() == Some(crate::READONLY_WARNING)
                && self.global.is_none()
                && self.normal_frames.is_empty()
                && (self
                    .current_input
                    .is_none_or(|input| input.source == crate::KeySource::Typed)
                    || self.queued_keys().next().is_none())
            {
                self.message = None;
                self.readonly_insert_warning = false;
            }
            self.generated_insert_run = false;
            if let Some(record) = self.insert_recording.take() {
                self.save_insert_change(&record);
                self.last_insert = Some(record);
            }
            let unit = self.last_insert.as_deref().unwrap_or(&[]);
            if self.insert_count > 1 && (!unit.is_empty() || self.insert_open_line) {
                self.insert_count -= 1;
                let mut replay = Vec::new();
                if self.insert_open_line {
                    replay.push(Key::Enter);
                }
                replay.extend_from_slice(unit);
                replay.push(Key::Escape);
                self.prepend_script(replay);
                return;
            }
            self.insert_count = 1;
            self.replace_stack = None;
            let id = self.windows[self.active_window].buffer;
            let start = self.buffer().native_mark_position(self.insert_start);
            let end = self.windows[self.active_window].cursor;
            if !arrow_used {
                self.buffers[id].set_operation_marks(start, end);
            }
            self.buffers[id].set_mark('^', end);
            self.insert_key_with_policy(
                key,
                rv_core::MarkPolicy::Text,
                None,
                quoted,
                literal_prefix,
            );
            self.finish_change();
            self.check_pcmark();
        } else {
            let version = self.buffer().version();
            self.insert_key_with_policy(
                key,
                rv_core::MarkPolicy::Text,
                None,
                quoted,
                literal_prefix,
            );
            if deletes && self.windows[self.active_window].cursor.byte <= 1 {
                self.did_ai = false;
            }
            if self.buffer().version() != version
                && let Some(record) = self.insert_recording.as_mut()
            {
                record_insert_keys(record, key, quoted, literal_prefix);
            }
            if self.buffer().version() != version
                && self.message.as_deref() == Some(crate::READONLY_WARNING)
                && !self.readonly_insert_warning_visible()
            {
                self.message = None;
                self.command_line_echo = None;
            }
        }
    }
    fn insert_key_with_policy(
        &mut self,
        key: Key,
        policy: rv_core::MarkPolicy,
        before: Option<Pos>,
        quoted: bool,
        literal_prefix: Option<&ByteText>,
    ) {
        let generated_literal = self
            .current_input
            .is_some_and(|input| input.source != crate::KeySource::Typed)
            && (matches!(key, Key::Char(c) if c.is_ascii() && !c.is_ascii_control())
                || matches!(key, Key::Native(value) if value.value() < 128));
        let run = std::mem::take(&mut self.terminal_insert_run);
        let terminal_literal = literal_prefix.is_none()
            && (matches!(key, Key::Char(c) if c.is_ascii() && !c.is_ascii_control())
                || quoted && matches!(key, Key::Native(value) if value.value() < 128))
            && (run != 0 || self.insert_key_has_lookahead);
        // Vim's insertchar() takes up to 100 pending single-byte characters.
        let continuing = (1..100).contains(&run);
        // insertchar() inserts a run of queued single-byte characters with
        // one ins_str(), reporting the change at the start of the run, but
        // never in Replace mode, where every character is an ins_char().
        let mark_change = if terminal_literal {
            quoted || !continuing
        } else {
            quoted
                || !generated_literal
                || !self.generated_insert_run
                || self.replace_stack.is_some()
        };
        self.generated_insert_run = generated_literal;
        let pos = self.windows[self.active_window].cursor;
        let native = self.buffer().native_position(pos).expect("cursor position");
        let (range, text) = match key {
            Key::Escape => {
                self.mode = Mode::Normal;
                if !self.ctrl_o_keep_cursor
                    && let Some(previous) = self.previous_pos(pos)
                {
                    self.set_cursor(previous);
                }
                return;
            }
            Key::Backspace
            | Key::Char('\x08' | '\x17' | '\x15')
            | Key::Special {
                name: [b'k', b'D'],
                modifiers: 0,
            } => {
                let Some(range) = self.insert_deletion(key, pos) else {
                    return;
                };
                (range, rv_core::ByteText::default())
            }
            Key::Enter => {
                let opening_above =
                    matches!(policy, rv_core::MarkPolicy::Linewise { at, .. } if at == pos.line);
                if self.bool_option("autoindent") && !opening_above {
                    // Vim's open_line(): copy the indent, drop the blanks the
                    // cursor moves to the new line, and empty a line that only
                    // holds an untouched autoindent.
                    let text = self.line_string(pos.line);
                    // Vim measures the indent of the line truncated at the cursor.
                    let width =
                        crate::everyday_edit::indent_width(&text[..pos.byte], self.tab_width());
                    let indent = crate::everyday_edit::indent_string(
                        width,
                        self.tab_width(),
                        self.bool_option("expandtab"),
                    );
                    let after_blanks = text[pos.byte..]
                        .bytes()
                        .take_while(|b| matches!(b, b' ' | b'\t'))
                        .count();
                    let before = if self.did_ai {
                        text[..pos.byte].trim_end_matches([' ', '\t']).len()
                    } else {
                        pos.byte
                    };
                    let start = self
                        .buffer()
                        .native_position(Pos {
                            byte: before,
                            ..pos
                        })
                        .expect("autoindent start");
                    let end = self
                        .buffer()
                        .native_position(Pos {
                            byte: pos.byte + after_blanks,
                            ..pos
                        })
                        .expect("autoindent end");
                    self.did_ai = true;
                    (start..end, format!("\n{indent}").into())
                } else {
                    (native..native, "\n".into())
                }
            }
            Key::Native(value) => (
                native..native,
                literal_prefix
                    .cloned()
                    .unwrap_or_else(|| ByteText::from(value)),
            ),
            Key::Char('\t') if self.special_tab(pos) => {
                // Vim's ins_tab() with 'expandtab', 'softtabstop' or 'smarttab'.
                let text = self.line_string(pos.line);
                let metrics = crate::TextMetrics {
                    columns: 0,
                    ..self.text_metrics()
                };
                let line = self.buffer().line_content(pos.line).expect("cursor line");
                let column = crate::motion::column_of(line, pos.byte, metrics);
                let in_indent = text[..pos.byte].bytes().all(|b| matches!(b, b' ' | b'\t'));
                let step = if self.bool_option("smarttab") && in_indent {
                    self.shift_width()
                } else if self.soft_tab_stop() != 0 {
                    self.soft_tab_stop()
                } else {
                    self.tab_width()
                };
                let target = column + step - column % step;
                if self.bool_option("expandtab") {
                    (native..native, " ".repeat(target - column).into())
                } else {
                    let run = text[..pos.byte].trim_end_matches([' ', '\t']).len();
                    let start_column = crate::motion::column_of(line, run, metrics);
                    let ts = self.tab_width();
                    let mut blanks = String::new();
                    let mut at = start_column;
                    while at + (ts - at % ts) <= target {
                        blanks.push('\t');
                        at += ts - at % ts;
                    }
                    blanks.push_str(&" ".repeat(target - at));
                    let start = self
                        .buffer()
                        .native_position(Pos { byte: run, ..pos })
                        .expect("tab run");
                    (start..native, blanks.into())
                }
            }
            Key::Char(c) if !c.is_ascii_control() || matches!(c, '\t' | '\x0c') => {
                (native..native, c.to_string().into())
            }
            Key::Char(_)
            | Key::Alt(_)
            | Key::Control(_)
            | Key::Modified { .. }
            | Key::Left
            | Key::Right
            | Key::Up
            | Key::Down
            | Key::Special { .. } => return,
        };
        if self.reject_unmodifiable() {
            return;
        }
        let mut range = range;
        if self.replace_stack.is_some() && range.start == range.end && !text.is_empty() {
            let replaced = (text.as_str() != "\n")
                .then(|| self.replaced_unit(pos))
                .flatten();
            if let Some((end, original)) = &replaced {
                range.end = *end;
                let _ = original;
            }
            if let Some(stack) = self.replace_stack.as_mut() {
                stack.push(replaced.map(|(_, original)| original));
            }
        }
        let start = range.start;
        // Vim leaves '.' at the start of the line a deletion joined away, and
        // moves the insert start only when that line held it.
        let joined_line =
            (text.is_empty() && range.end.line > start.line).then_some(range.end.line);
        if joined_line.is_some() && range.end.line <= self.insert_start.line {
            self.insert_start = start;
        }
        let after = if text.contains('\n') {
            rv_core::NativePos {
                line: start.line + 1,
                column: text.native_offset(text.len()) - 1,
            }
        } else {
            rv_core::NativePos {
                line: start.line,
                column: start.column + text.native_offset(text.len()),
            }
        };
        let prepared = self
            .buffer()
            .prepare_native_edit(range, text, after)
            .expect("native insert");
        let wrap_margin = self.at_insert_wrap_margin(pos);
        if terminal_literal && (self.insert_key_has_lookahead || self.input.front_key().is_some()) {
            self.terminal_insert_run = if continuing && !wrap_margin {
                run + 1
            } else {
                1
            };
        }
        if self.defer_startup_insert(
            (key, quoted, literal_prefix),
            &prepared,
            policy,
            mark_change,
        ) {
            return;
        }
        let mut after = prepared.cursor_after;
        let mut policy = if matches!(policy, rv_core::MarkPolicy::Text) {
            prepared.mark_policy
        } else {
            policy
        };
        let wrap = literal_prefix
            .is_none()
            .then(|| self.plan_insert_wrap(key, pos))
            .flatten();
        let mark_change = mark_change || wrap.is_some() || wrap_margin;
        let mut edits = vec![prepared.edit];
        if let Some(wrap) = wrap {
            after.line += wrap.edits.len();
            after.byte = after.byte - wrap.last_break_end + wrap.last_prefix_len;
            policy = rv_core::MarkPolicy::InsertWrap;
            edits.extend(wrap.edits.into_iter().rev());
        }
        let id = self.windows[self.active_window].buffer;
        let undo_save = if self.insert_undo_saved {
            rv_core::UndoSave::Continue
        } else {
            rv_core::UndoSave::Save
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save,
                mark_policy: policy,
                edits,
                cursor_before: before.unwrap_or(pos),
                cursor_after: after,
            })
        });
        self.insert_undo_saved = true;
        if mark_change {
            let start = if policy == rv_core::MarkPolicy::InsertWrap {
                self.previous_pos(after).unwrap_or(after)
            } else {
                self.buffer()
                    .native_storage_position(start)
                    .expect("insert start")
            };
            self.buffers[id].set_change_mark(start);
        }
        if let Some(line) = joined_line {
            self.buffers[id].set_change_mark(Pos { line, byte: 0 });
        }
        self.set_cursor(after);
    }
}

fn is_insert_delete(key: Key) -> bool {
    key == Key::Special {
        name: *b"kD",
        modifiers: 0,
    }
}

pub(super) fn record_insert_keys(
    record: &mut Vec<Key>,
    key: Key,
    quoted: bool,
    literal_prefix: Option<&ByteText>,
) {
    if quoted {
        record.push(Key::Char('\x16'));
    }
    record.push(key);
    if let Some(prefix) = literal_prefix {
        record.extend(prefix.as_str().chars().skip(1).map(Key::Char));
    }
}

pub(super) fn record_insert_text(record: &mut Vec<Key>, text: &ByteText, newline: Key) {
    for (offset, character) in text.as_str().char_indices() {
        if character == '\n' {
            record.push(newline);
        } else {
            let literal = text
                .raw_byte_at(offset)
                .and_then(rv_core::NativeCodepoint::from_invalid_utf8_byte)
                .unwrap_or_else(|| character.into());
            record_insert_keys(record, Key::Native(literal), true, None);
        }
    }
}

impl Editor {
    pub(super) fn paste_terminal_text(&mut self, text: ByteText) -> Vec<crate::Effect> {
        if self.command_line.is_some() {
            self.paste_into_command_line(&text);
            return Vec::new();
        }
        if self.parser.waiting_for_command_character() {
            let key = text
                .as_str()
                .chars()
                .next()
                .map(|character| match character {
                    '\x1b' => Key::Escape,
                    '\r' => Key::Enter,
                    character => text
                        .raw_byte_at(0)
                        .and_then(rv_core::NativeCodepoint::from_invalid_utf8_byte)
                        .map_or(Key::Char(character), Key::Native),
                });
            if let Some(key) = key {
                return self.handle(crate::Event::DirectKey(key));
            }
            self.parser.reset();
            return Vec::new();
        }
        if self.parser.operator_pending() {
            self.parser.reset();
            return Vec::new();
        }
        if self.reject_unmodifiable() {
            return Vec::new();
        }
        let text = text.replace('\r', "\n");
        let insert_mode = self.mode == Mode::Insert;
        let visual = self.visual_selection();
        if !insert_mode {
            if let Some((anchor, cursor, kind)) = visual {
                let first = if (anchor.line, anchor.byte) <= (cursor.line, cursor.byte) {
                    anchor
                } else {
                    cursor
                };
                let version = self.buffer().version();
                self.operate_visual(crate::Operator::Delete, None);
                if self.buffer().version() == version {
                    return Vec::new();
                }
                let before_selection = kind == crate::VisualKind::Character
                    && self.cursor() < (first.line, first.byte)
                    && !self.buffer().is_empty_buffer();
                self.begin_insert_change('a');
                self.enter_insert(if before_selection { 'a' } else { 'i' });
                self.insert_undo_saved = true;
            } else {
                if text.is_empty() {
                    return Vec::new();
                }
                // Vim inserts at column zero and appends elsewhere. The
                // change recorded for dot-repeat always uses append.
                self.begin_insert_change('a');
                self.enter_insert(if self.cursor().1 == 0 { 'i' } else { 'a' });
            }
        }
        self.apply_pasted_text(text);
        if !insert_mode {
            self.insert_resolved_key(Key::Escape, false, None);
        }
        Vec::new()
    }

    fn paste_into_command_line(&mut self, text: &ByteText) {
        self.discard_command_completion();
        self.command_line_literal = false;
        self.command_line_literal_number = Default::default();
        self.command_line_register = None;
        let line = self.command_line.as_mut().expect("paste command line");
        let start = self.command_line_cursor.unwrap_or(line.len());
        let append = start == line.len();
        line.insert_text(start, text);
        if !append {
            self.command_line_cursor = Some(start + text.len());
            self.redraw_command_line_echo();
        } else {
            self.append_command_line_echo(start);
        }
        self.command_line_typed = true;
        self.sync_command_line_cursor();
    }

    pub(super) fn restart_insert_after_arrow(&mut self, start: rv_core::NativePos) {
        if std::mem::take(&mut self.insert_arrow_used) {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].close_undo_group();
            self.insert_undo_saved = false;
            self.insert_start = start;
            self.begin_insert_change('i');
            self.insert_recording = Some(Vec::new());
        }
    }

    fn apply_pasted_text(&mut self, text: ByteText) {
        if text.is_empty() {
            return;
        }
        self.generated_insert_run = false;
        self.terminal_insert_run = 0;
        self.insert_literal = None;
        self.clear_lsp_completion();
        let active = self.active_window;
        let id = self.windows[active].buffer;
        let pos = self.windows[active].cursor;
        let native = self.buffer().native_position(pos).expect("paste position");
        self.restart_insert_after_arrow(native);
        let line_breaks = text.as_str().bytes().filter(|&byte| byte == b'\n').count();
        let column = text.as_str().rfind('\n').map_or_else(
            || native.column + text.native_offset(text.len()),
            |last| text.native_offset(text.len()) - text.native_offset(last + 1),
        );
        let after = rv_core::NativePos {
            line: native.line + line_breaks,
            column,
        };
        if let Some(record) = self.insert_recording.as_mut() {
            record_insert_text(record, &text, Key::Enter);
        }
        let prepared = self
            .buffer()
            .prepare_native_edit(native..native, text, after)
            .expect("paste edit");
        let undo_save = if self.insert_undo_saved {
            rv_core::UndoSave::Continue
        } else {
            rv_core::UndoSave::Save
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save,
                mark_policy: prepared.mark_policy,
                edits: vec![prepared.edit],
                cursor_before: pos,
                cursor_after: prepared.cursor_after,
            });
        });
        self.insert_undo_saved = true;
        let start = self
            .buffer()
            .native_storage_position(native)
            .expect("paste start");
        self.buffers[id].set_change_mark(start);
        self.set_cursor(prepared.cursor_after);
    }
}

impl Editor {
    /// The native end and text of the character Replace mode overwrites at
    /// `pos`, or `None` at the end of the line.
    fn replaced_unit(&self, pos: Pos) -> Option<(rv_core::NativePos, ByteText)> {
        let line = self.buffer().line_content(pos.line)?;
        if pos.byte >= line.len_bytes() {
            return None;
        }
        let end = line.editing_next_boundary(pos.byte)?;
        let start_abs = self.buffer().pos_to_byte(pos)?;
        let end_pos = Pos {
            line: pos.line,
            byte: end,
        };
        let end_abs = self.buffer().pos_to_byte(end_pos)?;
        Some((
            self.buffer().native_position(end_pos)?,
            self.buffer().byte_text(start_abs..end_abs),
        ))
    }

    /// Backspace in Replace mode: restores what the last typed character
    /// replaced. Returns false when the ordinary deletion should run (the
    /// character was appended or was a line break).
    fn replace_backspace(&mut self) -> bool {
        let Some(stack) = self.replace_stack.as_mut() else {
            return false;
        };
        let pos = self.windows[self.active_window].cursor;
        match stack.pop() {
            None => {
                // Before the start of the replacement only the cursor moves.
                let line = self.buffer().line_content(pos.line).expect("cursor line");
                if let Some(byte) = line.previous_boundary(pos.byte) {
                    self.set_cursor(Pos { byte, ..pos });
                }
                true
            }
            Some(None) => false,
            Some(Some(original)) => {
                let line = self.buffer().line_content(pos.line).expect("cursor line");
                let Some(previous) = line.previous_boundary(pos.byte) else {
                    return true;
                };
                let start = Pos {
                    byte: previous,
                    ..pos
                };
                let (Some(start_abs), Some(end_abs)) = (
                    self.buffer().pos_to_byte(start),
                    self.buffer().pos_to_byte(pos),
                ) else {
                    return true;
                };
                self.with_context_marks(|buffer| {
                    buffer.apply(Transaction {
                        undo_save: rv_core::UndoSave::Continue,
                        mark_policy: rv_core::MarkPolicy::Text,
                        edits: vec![rv_core::Edit {
                            range: start_abs..end_abs,
                            text: original,
                        }],
                        cursor_before: pos,
                        cursor_after: start,
                    })
                });
                if let Some(record) = self.insert_recording.as_mut() {
                    record.push(Key::Backspace);
                }
                // replace_do_bs() puts the original character back with
                // ins_char(), which reports the change at its column.
                let id = self.windows[self.active_window].buffer;
                self.buffers[id].set_change_mark(start);
                self.set_cursor(start);
                true
            }
        }
    }
}

impl Editor {
    /// Vim's stop_insert(): an autoindent nothing was typed after is removed.
    fn remove_untouched_autoindent(&mut self) {
        let pos = self.windows[self.active_window].cursor;
        let mut text = self.line_string(pos.line);
        let mut cur = pos.byte.min(text.len());
        let mut deleted = 0..0;
        let cc = loop {
            if cur >= text.len() && cur > 0 {
                cur = text.floor_char_boundary(cur - 1);
            }
            match text[cur..].chars().next() {
                Some(c @ (' ' | '\t')) => {
                    text.remove(cur);
                    deleted = if deleted.is_empty() {
                        cur..cur + 1
                    } else {
                        cur.min(deleted.start)..deleted.end.max(cur + 1)
                    };
                    let _ = c;
                }
                other => break other,
            }
        };
        if let Some(c) = cc
            && cur + c.len_utf8() >= text.len()
        {
            cur += c.len_utf8();
        }
        if !deleted.is_empty() {
            let line_start = self
                .buffer()
                .pos_to_byte(Pos {
                    line: pos.line,
                    byte: 0,
                })
                .expect("insert line");
            let old_len = self
                .buffer()
                .line_content(pos.line)
                .expect("line")
                .len_bytes();
            let removed = old_len - text.len();
            let start = deleted.start;
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    undo_save: rv_core::UndoSave::Continue,
                    mark_policy: rv_core::MarkPolicy::Text,
                    edits: vec![rv_core::Edit {
                        range: line_start + start..line_start + start + removed,
                        text: ByteText::default(),
                    }],
                    cursor_before: pos,
                    cursor_after: Pos { byte: start, ..pos },
                })
            });
        }
        self.windows[self.active_window].cursor = Pos { byte: cur, ..pos };
    }
}

impl Editor {
    pub(crate) fn soft_tab_stop(&self) -> usize {
        match self.int_option("softtabstop") {
            0 => 0,
            value if value < 0 => self.shift_width(),
            value => value as usize,
        }
    }

    /// Whether Tab needs ins_tab()'s special handling instead of a literal tab.
    fn special_tab(&self, pos: Pos) -> bool {
        if self.bool_option("expandtab") || self.soft_tab_stop() != 0 {
            return true;
        }
        let text = self.line_string(pos.line);
        let in_indent = text[..pos.byte.min(text.len())]
            .bytes()
            .all(|b| matches!(b, b' ' | b'\t'));
        self.bool_option("smarttab") && in_indent && self.shift_width() != self.tab_width()
    }
}
