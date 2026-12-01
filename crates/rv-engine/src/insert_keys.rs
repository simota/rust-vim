//! Insert mode control keys beyond the M1 table, following Vim 8.2's edit.c:
//! `Ctrl-W` and `Ctrl-U` (`ins_bs` word and line modes), Backspace over
//! 'softtabstop'/'smarttab' blanks, `Ctrl-T` and `Ctrl-D` (`ins_shift`),
//! `Ctrl-R {register}` (`ins_reg`) and `Ctrl-O` (`ins_ctrl_o`).
use crate::{Editor, Key, KeySource, QueuedKey, RegisterName};
use rv_core::{ByteText, Pos, Transaction};

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r')
}

impl Editor {
    /// Handles an Insert mode control character; returns true when it did.
    pub(super) fn insert_control_key(&mut self, c: char) -> bool {
        match c {
            '\x14' | '\x04' => {
                self.insert_shift(c == '\x04');
                true
            }
            '\x12' => {
                self.insert_register_pending = true;
                true
            }
            '\x0f' => {
                self.insert_ctrl_o();
                true
            }
            '\x08' => self.soft_backspace(),
            '\x19' | '\x05' => {
                if let Some(copied) = self.char_from_adjacent_line(c == '\x19') {
                    self.insert_key(Key::Char(copied));
                } else {
                    self.flush_generated_input();
                }
                true
            }
            '\x0e' | '\x10' => {
                self.insert_complete(c == '\x10');
                true
            }
            _ => false,
        }
    }

    /// The start of the text `Ctrl-W` (`line` false) or `Ctrl-U` deletes
    /// before `pos` (Vim's `ins_bs` loop), or `None` when nothing is deleted.
    pub(super) fn insert_word_deletion_start(&self, pos: Pos, line: bool) -> Option<usize> {
        let text = self.line_string(pos.line);
        let content = self.buffer().line_content(pos.line)?;
        let mut mincol = 0;
        if line && self.bool_option("autoindent") {
            let first = crate::everyday_edit::indent_bytes(&text);
            if first < pos.byte {
                mincol = first;
            }
        }
        let insert_start = self.buffer().native_mark_position(self.insert_start);
        let nostop = self.backspace_nostop();
        let class_at = |byte: usize| text[byte..].chars().next().map_or(0, crate::word_class);
        let mut cur = pos.byte;
        let mut cclass = class_at(cur);
        let mut not_space = false;
        let mut temp = false;
        loop {
            let previous = content.editing_previous_boundary(cur)?;
            let cc = text[previous..].chars().next()?;
            let prev_cclass = cclass;
            cclass = crate::word_class(cc);
            if !line {
                if !not_space && !is_space(cc) {
                    not_space = true;
                    temp = crate::word_class(cc) >= 2;
                } else if not_space
                    && (is_space(cc)
                        || (crate::word_class(cc) >= 2) != temp
                        || prev_cclass != cclass)
                {
                    break;
                }
            }
            cur = previous;
            let at_insert_start = insert_start.line == pos.line && insert_start.byte == cur;
            if !(cur > mincol && (nostop || !at_insert_start)) {
                break;
            }
        }
        (cur < pos.byte).then_some(cur)
    }

    /// Vim's ins_copychar(): the character above (`Ctrl-Y`) or below
    /// (`Ctrl-E`) at the cursor's screen column.
    fn char_from_adjacent_line(&self, above: bool) -> Option<char> {
        let pos = self.windows[self.active_window].cursor;
        let line = if above {
            pos.line.checked_sub(1)?
        } else {
            (pos.line + 1 < self.buffer().line_count()).then_some(pos.line + 1)?
        };
        let metrics = crate::TextMetrics {
            columns: 0,
            ..self.text_metrics()
        };
        let current = self.buffer().line_content(pos.line)?;
        let want = crate::motion::column_of(current, pos.byte, metrics);
        let other = self.buffer().line_content(line)?;
        let text = self.line_string(line);
        let mut column = 0;
        let mut previous = None;
        let mut chosen = None;
        for (byte, grapheme) in other.graphemes() {
            if column >= want {
                chosen = Some(byte);
                break;
            }
            previous = Some(byte);
            column += metrics.cells(other, byte, &grapheme, column).total();
        }
        let byte = if column > want { previous } else { chosen }?;
        text[byte..].chars().next()
    }

    fn backspace_nostop(&self) -> bool {
        match self.option("backspace") {
            Some(crate::OptionValue::Str(value)) => {
                value.as_encoded_bytes() == b"3"
                    || value
                        .as_encoded_bytes()
                        .split(|&b| b == b',')
                        .any(|item| item == b"nostop")
            }
            _ => false,
        }
    }

    /// Backspace over blanks with 'softtabstop' or 'smarttab' in the indent.
    fn soft_backspace(&mut self) -> bool {
        let pos = self.windows[self.active_window].cursor;
        if pos.byte == 0 {
            return false;
        }
        let smarttab = self.bool_option("smarttab");
        let soft_tab_stop = self.soft_tab_stop();
        if !smarttab && soft_tab_stop == 0 {
            // Neither rule applies; skip copying the line.
            return false;
        }
        let text = self.line_string(pos.line);
        let in_indent = text[..pos.byte].bytes().all(|b| matches!(b, b' ' | b'\t'));
        let smart = smarttab && in_indent;
        let previous = text[..pos.byte].chars().next_back();
        let soft = soft_tab_stop != 0
            && (previous == Some('\t')
                || (previous == Some(' ') && (!self.inserted_space || self.insert_arrow_used)));
        if !(smart || soft) || self.reject_unmodifiable() {
            return false;
        }
        self.inserted_space = false;
        let ts = if smart {
            self.shift_width()
        } else {
            soft_tab_stop
        };
        let metrics = crate::TextMetrics {
            columns: 0,
            ..self.text_metrics()
        };
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let vcol = crate::motion::column_of(line, pos.byte, metrics);
        let start_vcol = vcol;
        let previous_start = line.editing_previous_boundary(pos.byte).unwrap_or(0);
        let previous_end =
            vcol.saturating_sub(1)
                .max(crate::motion::column_of(line, previous_start, metrics));
        let want = previous_end / ts * ts;
        let mut start = pos.byte;
        let mut column = vcol;
        while column > want && start > 0 {
            let before = text[..start].chars().next_back().expect("blank");
            if !matches!(before, ' ' | '\t') {
                break;
            }
            start -= 1;
            column = crate::motion::column_of(line, start, metrics);
        }
        let mut replacement = String::new();
        while column + replacement.len() < want {
            replacement.push(' ');
        }
        if column + replacement.len() >= start_vcol {
            // Back where we started: delete one character instead.
            replacement.clear();
            start = previous_start;
        }
        let begin = self
            .buffer()
            .native_position(Pos { byte: start, ..pos })
            .expect("blank start");
        let here = self.buffer().native_position(pos).expect("cursor");
        self.apply_insert_edit(begin..here, replacement.into(), Key::Backspace);
        true
    }

    /// Applies an Insert mode edit replacing `range`, as one more step of the
    /// current insertion, and records `key` for `.`.
    fn apply_insert_edit(
        &mut self,
        range: std::ops::Range<rv_core::NativePos>,
        text: ByteText,
        key: Key,
    ) {
        let after = rv_core::NativePos {
            line: range.start.line,
            column: range.start.column + text.native_offset(text.len()),
        };
        let pos = self.windows[self.active_window].cursor;
        let Some(prepared) = self.buffer().prepare_native_edit(range, text, after) else {
            return;
        };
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
            })
        });
        self.insert_undo_saved = true;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_change_mark(prepared.cursor_after);
        self.set_cursor(prepared.cursor_after);
        if let Some(record) = self.insert_recording.as_mut() {
            record.push(key);
        }
    }

    /// `Ctrl-T` and `Ctrl-D` (with `0 Ctrl-D` and `^ Ctrl-D`).
    fn insert_shift(&mut self, left: bool) {
        if self.reject_unmodifiable() {
            return;
        }
        let pos = self.windows[self.active_window].cursor;
        let mut text = self.line_string(pos.line);
        let last_typed = self
            .insert_recording
            .as_ref()
            .and_then(|record| record.last().copied());
        let mut cursor = pos.byte;
        let remove_all = left
            && cursor > 0
            && matches!(last_typed, Some(Key::Char('0' | '^')))
            && matches!(text.as_bytes()[cursor - 1], b'0' | b'^');
        if remove_all {
            cursor -= 1;
            text.remove(cursor);
        }
        let ts = self.tab_width();
        let old_indent = crate::everyday_edit::indent_bytes(&text);
        let old_width = crate::everyday_edit::indent_width(&text, ts);
        let width = self.shift_width();
        let new_width = if remove_all {
            0
        } else {
            // ins_shift() always rounds like 'shiftround'.
            let mut steps = old_width / width;
            if left {
                if old_width.is_multiple_of(width) {
                    steps = steps.saturating_sub(1);
                }
            } else {
                steps += 1;
            }
            steps * width
        };
        let indent =
            crate::everyday_edit::indent_string(new_width, ts, self.bool_option("expandtab"));
        let mut new_text = indent.clone();
        new_text.push_str(&text[old_indent..]);
        let new_cursor = if cursor >= old_indent {
            cursor - old_indent + indent.len()
        } else {
            // In the indent: keep the distance to the first non-blank.
            let cursor_width = crate::everyday_edit::indent_width(&text[..cursor], ts);
            let target = new_width.saturating_sub(old_width - cursor_width);
            let mut byte = 0;
            let mut column = 0;
            for c in indent.chars() {
                let step = if c == '\t' { ts - column % ts } else { 1 };
                if column + step > target {
                    break;
                }
                column += step;
                byte += 1;
            }
            if column < target {
                let pad = " ".repeat(target - column);
                new_text.insert_str(byte, &pad);
                byte += pad.len();
            }
            byte
        };
        let old_line = self.line_string(pos.line);
        if new_text != old_line {
            let line_start = self
                .buffer()
                .pos_to_byte(Pos {
                    line: pos.line,
                    byte: 0,
                })
                .expect("shifted line");
            let undo_save = if self.insert_undo_saved {
                rv_core::UndoSave::Continue
            } else {
                rv_core::UndoSave::Save
            };
            let after = Pos {
                line: pos.line,
                byte: new_cursor,
            };
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    undo_save,
                    mark_policy: rv_core::MarkPolicy::Substitute,
                    edits: vec![rv_core::Edit {
                        range: line_start..line_start + old_line.len(),
                        text: new_text.clone().into(),
                    }],
                    cursor_before: pos,
                    cursor_after: after,
                })
            });
            self.insert_undo_saved = true;
            let id = self.windows[self.active_window].buffer;
            if indent != text[..old_indent] {
                // set_indent(..., SIN_CHANGED) reports the line from column 0.
                self.buffers[id].set_change_mark(Pos {
                    line: pos.line,
                    byte: 0,
                });
            } else if remove_all {
                self.buffers[id].set_change_mark(Pos {
                    line: pos.line,
                    byte: cursor,
                });
            }
            // change_indent() moves Insstart with the text after the indent,
            // or to column 0 when the cursor was in or touching the indent.
            if self.insert_start.line == pos.line && self.insert_start.column != 0 {
                self.insert_start.column = if cursor <= old_indent
                    || self.insert_start.column + indent.len() <= old_indent
                {
                    0
                } else {
                    self.insert_start.column + indent.len() - old_indent
                };
            }
        }
        self.set_cursor(Pos {
            line: pos.line,
            byte: new_cursor,
        });
        if let Some(record) = self.insert_recording.as_mut() {
            // The typed 0 or ^ stays recorded so that . removes all indent again.
            record.push(Key::Char(if left { '\x04' } else { '\x14' }));
        }
        let blank = new_text.bytes().all(|b| matches!(b, b' ' | b'\t'));
        self.did_ai = self.did_ai && blank;
    }

    /// The register name after `Ctrl-R`: inserts its text as if typed.
    pub(super) fn insert_register(&mut self, key: Key) {
        let literal = match key {
            Key::Char('\x12' | '\x0f' | '\x10') | Key::Control('r' | 'o' | 'p') => {
                self.insert_register_literal = true;
                self.insert_register_pending = true;
                return;
            }
            _ => std::mem::take(&mut self.insert_register_literal),
        };
        let Key::Char(name) = key else {
            self.flush_generated_input();
            return;
        };
        let Some(register) = RegisterName::new(name)
            .filter(|_| name != '=')
            .and_then(|name| self.register(name).map(std::borrow::Cow::into_owned))
        else {
            self.flush_generated_input();
            return;
        };
        let mut keys = Vec::new();
        for value in crate::ex_normal::native_characters(&register.text) {
            let key = Key::from_native(value);
            match key {
                Key::Char('\n') => keys.push(Key::Enter),
                Key::Char(c) if literal && (c < ' ' && c != '\t' || c == '\x7f') => {
                    keys.push(Key::Char('\x16'));
                    keys.push(key);
                }
                key => keys.push(key),
            }
        }
        self.prepend_keys(
            keys.into_iter()
                .map(|key| QueuedKey {
                    key,
                    source: KeySource::Script,
                    remap: false,
                })
                .collect(),
        );
    }

    /// `Ctrl-O`: leave Insert mode for one command, then come back.
    fn insert_ctrl_o(&mut self) {
        let pos = self.windows[self.active_window].cursor;
        let at_end = self
            .buffer()
            .line_content(pos.line)
            .is_some_and(|line| pos.byte >= line.len_bytes());
        self.insert_count = 1;
        // edit() updates curswant to the Insert-mode cursor column on every
        // key unless a cursor key set it; the column of a Tab in Insert mode
        // is its first cell. The command after Ctrl-O starts from that
        // curswant and edit() compares it again when it restarts.
        if !self.insert_arrow_used
            && let Some(line) = self.buffer().line_content(pos.line)
        {
            let column = crate::motion::column_of(line, pos.byte, self.text_metrics());
            self.windows[self.active_window].desired_column =
                Some(crate::motion::Column::Cells(column));
        }
        self.ctrl_o_restart = Some(at_end);
        self.ctrl_o_command_done = false;
        self.ctrl_o_keep_cursor = !at_end;
        self.insert_key(Key::Escape);
        self.ctrl_o_keep_cursor = false;
    }

    /// Re-enters Insert mode after the command `Ctrl-O` ran.
    pub(super) fn resume_insert_after_ctrl_o(&mut self) {
        if self.mode != crate::Mode::Normal || self.command_line.is_some() || !self.parser.is_idle()
        {
            return;
        }
        if !self.ctrl_o_command_done {
            return;
        }
        let Some(at_end) = self.ctrl_o_restart.take() else {
            return;
        };
        self.ctrl_o_command_done = false;
        let pos = self.windows[self.active_window].cursor;
        // Vim's edit() restart: append when the cursor is on the last
        // character and Insert mode was left at the end of the line, or the
        // wanted column is past the end (after `$`).
        let wants_end = match self.windows[self.active_window].desired_column {
            Some(crate::motion::Column::End) => true,
            // curswant > w_virtcol (Insert-mode column), e.g. after Ctrl-O j
            // onto a shorter line.
            Some(crate::motion::Column::Cells(column)) => {
                self.buffer().line_content(pos.line).is_some_and(|line| {
                    column > crate::motion::column_of(line, pos.byte, self.text_metrics())
                })
            }
            None => false,
        };
        let append = (at_end || wants_end)
            && self
                .buffer()
                .line_content(pos.line)
                .is_some_and(|line| line.editing_next_boundary(pos.byte) == Some(line.len_bytes()));
        self.begin_change(crate::Command::EnterInsert {
            entry: if append {
                crate::InsertEntry::Append
            } else {
                crate::InsertEntry::Insert
            },
            count: None,
        });
        self.enter_insert(if append { 'a' } else { 'i' });
        // edit() restarts with arrow_used set, as after a cursor key: the
        // insert before Ctrl-O stays the change `.` repeats, the '.'
        // register and the '[ '] marks until something is typed, and typing
        // starts a new insert (stop_arrow()).
        if self.mode == crate::Mode::Insert {
            self.insert_recording = None;
            self.pending_change = None;
            self.insert_arrow_used = true;
        }
    }
}
