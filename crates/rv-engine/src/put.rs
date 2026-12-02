use crate::{Editor, ExSilence, MessageLine, RegisterKind, RegisterName};
use rv_core::{ByteText, Edit, MarkPolicy, NativePos, Pos, Transaction, UndoSave};
#[derive(Clone)]
pub(super) struct PutPlan {
    pub start: usize,
    pub text: rv_core::ByteText,
    pub policy: MarkPolicy,
    pub before: Pos,
    pub after: Pos,
    single_line_mark: Option<Pos>,
    advance: bool,
}

#[derive(Clone, Copy)]
enum LinewiseCursor {
    First,
    Last,
    Following,
}

impl Editor {
    pub fn execute_ex_put(
        &mut self,
        address: usize,
        before: bool,
        register: Option<RegisterName>,
        silence: ExSilence,
    ) -> Result<(), String> {
        self.ex_put_at_address(address, before, register, silence, false)
    }

    pub fn execute_ex_indented_put(
        &mut self,
        address: usize,
        before: bool,
        register: Option<RegisterName>,
        silence: ExSilence,
    ) -> Result<(), String> {
        self.ex_put_at_address(address, before, register, silence, true)
    }

    fn ex_put_at_address(
        &mut self,
        address: usize,
        before: bool,
        register: Option<RegisterName>,
        silence: ExSilence,
        adjust_indent: bool,
    ) -> Result<(), String> {
        self.ensure_modifiable()?;
        self.set_ex_current_line(address.max(1) as i64);
        self.clear_ex_line_context();
        self.put_ex_register(before || address == 0, register, silence, adjust_indent)
    }

    pub(super) fn put_ex_register(
        &mut self,
        before: bool,
        register: Option<RegisterName>,
        silence: ExSilence,
        adjust_indent: bool,
    ) -> Result<(), String> {
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        let pos = self.windows[self.active_window].cursor;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(pos, pos);
        let special = ":/%#".contains(name.as_char());
        if name.as_char() == '.' {
            let replay = self
                .last_insert_replay(1)
                .ok_or("E29: No inserted text yet")?;
            // Vim queues this replay, so a following Ex command can move the cursor first.
            self.prepend_keys(replay);
            self.prepend_keys(vec![crate::QueuedKey {
                key: crate::Key::Char(if before { 'i' } else { 'a' }),
                source: crate::KeySource::Script,
                remap: false,
            }]);
            return Ok(());
        }
        let value = self
            .register_for_buffer(name)
            .map(std::borrow::Cow::into_owned);
        if special && value.is_none() {
            return Err(match name.as_char() {
                ':' => "E30: No previous command line",
                '/' => "E35: No previous regular expression",
                '%' => "E32: No file name",
                '#' => "E23: No alternate file",
                _ => unreachable!(),
            }
            .into());
        }
        if let Some(request) = self.readonly_warning_with_silence(silence) {
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::ExPut {
                    before,
                    register,
                    adjust_indent,
                },
                false,
            );
            return Ok(());
        }
        self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line + 1, 0, pos));
        let text = if name.as_char() == '_' {
            ByteText::from("\n")
        } else {
            let value =
                value.ok_or_else(|| format!("E353: Nothing in register {}", name.as_char()))?;
            let mut text = if special {
                value.text.replace('\n', "\0")
            } else {
                value.text
            };
            if !matches!(value.kind, RegisterKind::Linewise) {
                text.push('\n');
            }
            text
        };
        let text = if adjust_indent {
            let tabstop = self.tab_width();
            let destination = self
                .buffer()
                .line_content(pos.line)
                .expect("addressed line");
            let target_indent =
                crate::everyday_edit::indent_width_chars(destination.chars(), tabstop);
            adjust_linewise_indent(&text, target_indent, tabstop, self.bool_option("expandtab"))
        } else {
            text
        };
        let at = pos.line + usize::from(!before);
        let old_line_count = self.buffer().line_count();
        let plan = self.linewise_put_plan(text, at, pos, LinewiseCursor::Last);
        let undo_save = if self.buffer().is_empty_buffer() {
            self.with_context_marks(|buffer| buffer.save_undo_lines(0, 1, pos));
            UndoSave::Continue
        } else {
            UndoSave::Save
        };
        let start = plan.start;
        self.apply_put_plan_edit(plan, start, undo_save);
        self.clear_readonly_after_line_change(old_line_count);
        if at < old_line_count {
            self.clear_completed_command_line_echo();
            self.command_line_redraw_generation =
                self.command_line_redraw_generation.wrapping_add(1);
        }
        Ok(())
    }

    pub fn ex_put_report(&self, inserted: usize, silence: ExSilence) -> Option<MessageLine> {
        (inserted > 0 && silence == ExSilence::Inherit && !self.global_is_active())
            .then(|| self.line_delta_report(inserted as isize))
            .flatten()
            .map(Into::into)
    }

    pub(super) fn reject_unmodifiable_put(&mut self) -> bool {
        if self.ensure_modifiable().is_ok() {
            return false;
        }
        let pos = self.windows[self.active_window].cursor;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(pos, pos);
        self.reject_unmodifiable();
        self.cancel_change();
        true
    }
    pub(super) fn interrupt_readonly_put(
        &mut self,
        before: bool,
        count: u32,
        register: Option<RegisterName>,
        advance: bool,
    ) {
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        let empty =
            self.buffer().line_count() == 1 && self.buffer().line_content(0).unwrap().is_empty();
        let stop = if name.as_char() == '_' {
            true
        } else if let Some(value) = self.register(name) {
            value.kind != RegisterKind::Linewise || empty
        } else {
            false
        };
        if stop {
            let pos = self.windows[self.active_window].cursor;
            self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line + 1, 0, pos));
        } else {
            self.put(before, count, register, advance);
        }
    }
    pub(super) fn put(
        &mut self,
        before: bool,
        count: u32,
        register: Option<RegisterName>,
        advance: bool,
    ) {
        if self.reject_unmodifiable_put() {
            return;
        }
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        if name.as_char() == '.' {
            self.put_last_insert(before, count, advance);
            return;
        }
        let old_line_count = self.buffer().line_count();
        let pos = self.windows[self.active_window].cursor;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(pos, pos);
        if let Some(request) = self.readonly_warning_request() {
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::Put {
                    before,
                    count,
                    register,
                    advance,
                },
                false,
            );
            return;
        }
        self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line + 1, 0, pos));
        let value = if name.as_char() == '_' {
            Some(crate::Register {
                text: "".into(),
                kind: RegisterKind::Charwise,
            })
        } else {
            self.register_for_buffer(name)
                .map(std::borrow::Cow::into_owned)
        };
        let Some(mut value) = value else {
            if self.ex_silence() != crate::ExSilence::MessagesAndErrors {
                self.flush_generated_input();
                self.report_text_cursor_message(format!(
                    "E353: Nothing in register {}",
                    name.as_char()
                ));
            }
            return;
        };
        if ":/%#".contains(name.as_char()) {
            value.text = value.text.replace('\n', "\0");
        }
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let mut single_line_mark = None;
        let (start, text, policy, after) = match value.kind {
            RegisterKind::Linewise => {
                let target = pos.line + usize::from(!before);
                let cursor = if advance {
                    LinewiseCursor::Following
                } else {
                    LinewiseCursor::First
                };
                let plan =
                    self.linewise_put_plan(value.text.repeat(count as usize), target, pos, cursor);
                (plan.start, plan.text, plan.policy, plan.after)
            }
            RegisterKind::Charwise => {
                if value.text.is_empty() {
                    let changed = if before {
                        pos
                    } else {
                        Pos {
                            byte: line.editing_next_boundary(pos.byte).unwrap_or(pos.byte),
                            ..pos
                        }
                    };
                    let at = self.buffer().pos_to_byte(pos).unwrap();
                    self.with_context_marks(|buffer| {
                        buffer.apply(Transaction {
                            undo_save: rv_core::UndoSave::Save,
                            edits: vec![Edit {
                                range: at..at,
                                text: "".into(),
                            }],
                            mark_policy: MarkPolicy::Text,
                            cursor_before: pos,
                            cursor_after: pos,
                        })
                    });
                    self.buffers[id].set_change_mark(changed);
                    return;
                }
                let byte = if before
                    || line
                        .raw_utf8_at(pos.byte)
                        .is_some_and(|(value, _)| value == 0)
                {
                    pos.byte
                } else {
                    line.editing_next_boundary(pos.byte).unwrap_or(pos.byte)
                };
                let text = value.text.repeat(count as usize);
                let insertion = Pos { byte, ..pos };
                let Some(start) = self.buffer().pos_to_byte(insertion) else {
                    self.put_partial_charwise(insertion, pos, text, advance);
                    self.finish_put(old_line_count, pos.line + 1 < old_line_count);
                    return;
                };
                let multiline = text.contains('\n');
                if !multiline {
                    single_line_mark = Some(Pos {
                        byte: byte + last_native_byte(&text),
                        ..pos
                    });
                }
                let after = if advance {
                    if let Some((preceding, last)) = text.as_str().rsplit_once('\n') {
                        Pos {
                            line: pos.line + preceding.bytes().filter(|&b| b == b'\n').count() + 1,
                            byte: last.len(),
                        }
                    } else {
                        Pos {
                            byte: byte + text.len(),
                            ..pos
                        }
                    }
                } else if text.starts_with('\n') {
                    Pos {
                        byte: line.editing_previous_boundary(byte).unwrap_or(0),
                        ..pos
                    }
                } else {
                    single_line_mark.unwrap_or(Pos { byte, ..pos })
                };
                (start, text, MarkPolicy::Text, after)
            }
            RegisterKind::Blockwise { width } => {
                self.put_block(before, count, value, width, advance);
                self.finish_put(old_line_count, false);
                return;
            }
        };
        let plan = PutPlan {
            start,
            text,
            policy,
            before: pos,
            after,
            single_line_mark,
            advance,
        };
        if self.defer_startup_put(&plan) {
            return;
        }
        let undo_save =
            if matches!(policy, MarkPolicy::Linewise { .. }) && self.buffer().is_empty_buffer() {
                self.with_context_marks(|buffer| buffer.save_undo_lines(0, 1, pos));
                rv_core::UndoSave::Continue
            } else {
                rv_core::UndoSave::Save
            };
        self.apply_put_plan(plan, start, undo_save);
    }

    fn linewise_put_plan(
        &self,
        mut text: ByteText,
        at: usize,
        before: Pos,
        cursor: LinewiseCursor,
    ) -> PutPlan {
        let inserted = text.as_str().bytes().filter(|&b| b == b'\n').count();
        let after = if matches!(cursor, LinewiseCursor::Following) {
            Pos {
                line: at + inserted - usize::from(at == self.buffer().line_count()),
                byte: 0,
            }
        } else {
            let offset = if matches!(cursor, LinewiseCursor::Last) {
                inserted - 1
            } else {
                0
            };
            let line = text.slice(text.split_ranges('\n').nth(offset).expect("inserted line"));
            let byte = line
                .as_str()
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(|| line_end(&line), |(byte, _)| byte);
            Pos {
                line: at + offset,
                byte,
            }
        };
        let start = if at < self.buffer().line_count() {
            self.buffer()
                .pos_to_byte(Pos { line: at, byte: 0 })
                .unwrap()
        } else {
            text.pop();
            let mut appended = ByteText::from("\n");
            appended.push_text(&text);
            text = appended;
            self.buffer().len_bytes()
        };
        PutPlan {
            start,
            text,
            policy: MarkPolicy::Linewise {
                at,
                deleted: 0,
                inserted,
            },
            before,
            after,
            single_line_mark: None,
            advance: false,
        }
    }

    pub(super) fn apply_put_plan(
        &mut self,
        plan: PutPlan,
        end: usize,
        undo_save: rv_core::UndoSave,
    ) {
        let old_line_count = self.buffer().line_count();
        let has_following_line = match plan.policy {
            MarkPolicy::Linewise { at, .. } => at < old_line_count,
            _ => plan.before.line + 1 < old_line_count,
        };
        self.apply_put_plan_edit(plan, end, undo_save);
        self.finish_put(old_line_count, has_following_line);
    }

    fn apply_put_plan_edit(&mut self, plan: PutPlan, end: usize, undo_save: UndoSave) {
        let PutPlan {
            start,
            text,
            policy,
            before: pos,
            mut after,
            single_line_mark,
            advance,
        } = plan;
        let id = self.windows[self.active_window].buffer;
        let inserted_len = text.len();
        let operation_start = match policy {
            MarkPolicy::Linewise { at, .. } => Pos { line: at, byte: 0 },
            _ if advance && text.starts_with('\n') => {
                let insertion = self.buffer().byte_to_pos(start).unwrap();
                let line = self.buffer().line_content(insertion.line).unwrap();
                Pos {
                    byte: line.editing_previous_boundary(insertion.byte).unwrap_or(0),
                    ..insertion
                }
            }
            _ => self.buffer().byte_to_pos(start).unwrap(),
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save,
                edits: vec![Edit {
                    range: start..end,
                    text,
                }],
                mark_policy: policy,
                cursor_before: pos,
                cursor_after: after,
            })
        });
        let operation_end = if let Some(last) = single_line_mark {
            let (mark, cursor) = self.single_line_put_end(last);
            if after == last {
                after = cursor;
            }
            mark
        } else {
            match policy {
                MarkPolicy::Linewise { at, inserted, .. } => {
                    let row = at + inserted - 1;
                    let byte = self
                        .buffer()
                        .line_content(row)
                        .unwrap()
                        .char_indices()
                        .last()
                        .map_or(0, |(byte, _)| byte);
                    Pos { line: row, byte }
                }
                _ if advance => self.advancing_multiline_mark(after),
                _ => {
                    let mut end = self.buffer().byte_to_pos(start + inserted_len).unwrap();
                    if end.byte > 0 {
                        end.byte = self
                            .buffer()
                            .line_content(end.line)
                            .unwrap()
                            .char_indices()
                            .take_while(|(byte, _)| *byte < end.byte)
                            .last()
                            .map_or(0, |(byte, _)| byte);
                    }
                    end
                }
            }
        };
        self.buffers[id].set_operation_marks(operation_start, operation_end);
        self.buffers[id].set_change_mark(operation_start);
        let line = self
            .buffer()
            .line_content(after.line)
            .expect("put cursor line");
        if after.byte >= line.len_bytes() {
            after.byte = line
                .editing_previous_boundary(line.len_bytes())
                .unwrap_or(0);
        }
        self.set_cursor(after);
    }

    fn finish_put(&mut self, old_line_count: usize, has_following_line: bool) {
        self.clear_readonly_after_line_change(old_line_count);
        let inserted = self.buffer().line_count().saturating_sub(old_line_count);
        if inserted > 0 && has_following_line {
            self.clear_completed_command_line_echo();
        }
        if self.global.is_none()
            && self.ex_silence() == crate::ExSilence::Inherit
            && self.message.is_none()
            && let Some(message) = self.line_delta_report(inserted as isize)
        {
            self.report_text_cursor_message(message);
        }
    }

    fn put_partial_charwise(
        &mut self,
        insertion: Pos,
        before: Pos,
        text: rv_core::ByteText,
        advance: bool,
    ) {
        let first = self.buffer().native_position(insertion).unwrap();
        let text_starts_with_newline = text.starts_with('\n');
        let line = self.buffer().line_content(insertion.line).unwrap();
        let preceding_byte = line.editing_previous_boundary(insertion.byte).unwrap_or(0);
        let inserted = rv_core::Buffer::with_empty_buffer(text.clone(), false);
        let last_line = inserted.line_count() - 1;
        let content = inserted.line_content(last_line).unwrap();
        let byte_column = |byte| {
            inserted
                .native_byte_column(Pos {
                    line: last_line,
                    byte,
                })
                .unwrap()
        };
        let after = if advance {
            rv_core::NativePos {
                line: first.line + last_line,
                column: usize::from(last_line == 0) * first.column
                    + byte_column(content.len_bytes()),
            }
        } else if text_starts_with_newline {
            self.buffer()
                .native_position(Pos {
                    byte: preceding_byte,
                    ..insertion
                })
                .unwrap()
        } else if text.contains('\n') {
            first
        } else {
            rv_core::NativePos {
                line: first.line,
                column: first.column
                    + inserted
                        .native_byte_column(Pos {
                            line: 0,
                            byte: text.len(),
                        })
                        .unwrap()
                    - 1,
            }
        };
        let single_line = !text.contains('\n');
        let byte = content.char_indices().last().map_or(0, |(byte, _)| byte);
        let last = rv_core::NativePos {
            line: first.line + last_line,
            column: usize::from(last_line == 0) * first.column
                + inserted
                    .native_byte_column(Pos {
                        line: last_line,
                        byte,
                    })
                    .unwrap(),
        };
        let prepared = self
            .buffer()
            .prepare_native_edit(first..first, text, after)
            .unwrap();
        let after = prepared.cursor_after;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                edits: vec![prepared.edit],
                mark_policy: prepared.mark_policy,
                cursor_before: before,
                cursor_after: after,
            })
        });
        let start = if advance && first.line != last.line && text_starts_with_newline {
            Pos {
                line: insertion.line,
                byte: preceding_byte,
            }
        } else {
            self.buffer().native_mark_position(first)
        };
        let (last, after) = match (single_line, advance) {
            (true, false) => self.single_line_put_end(after),
            (false, true) => (self.advancing_multiline_mark(after), after),
            _ => (self.buffer().native_mark_position(last), after),
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(start, last);
        self.buffers[id].set_change_mark(start);
        let mut after = after;
        let line = self.buffer().line_content(after.line).unwrap();
        if advance && after.byte >= line.len_bytes() {
            after.byte = line
                .editing_previous_boundary(line.len_bytes())
                .unwrap_or(0);
        }
        self.set_cursor(after);
    }
    fn advancing_multiline_mark(&self, end: Pos) -> Pos {
        let column = self
            .buffer()
            .native_byte_column(end)
            .expect("end of pasted text");
        self.buffer().native_mark_position(NativePos {
            line: end.line,
            column: if column > 1 { column - 1 } else { column },
        })
    }

    fn single_line_put_end(&self, pos: Pos) -> (Pos, Pos) {
        let line = self.buffer().line_content(pos.line).unwrap();
        // Vim computes mb_head_off in the final line, then adjusts a NUL cursor.
        let mark = Pos {
            byte: line.native_head(pos.byte).unwrap(),
            ..pos
        };
        let mut cursor = mark;
        if mark.byte > 0
            && line
                .native_character(mark.byte)
                .is_some_and(|(value, _)| value == 0)
        {
            cursor.byte = line.native_previous_byte(mark.byte).unwrap_or(0);
        }
        (mark, cursor)
    }
}
fn adjust_linewise_indent(
    text: &ByteText,
    target_indent: usize,
    tabstop: usize,
    expandtab: bool,
) -> ByteText {
    use crate::everyday_edit::{indent_bytes, indent_string, indent_width};

    let mut result = ByteText::from("");
    let mut source_indent = None;
    for range in text
        .split_ranges('\n')
        .take_while(|range| range.end < text.len())
    {
        if !range.is_empty() {
            let line = &text.as_str()[range.clone()];
            let width = indent_width(line, tabstop);
            let base = *source_indent.get_or_insert(width);
            let wanted = target_indent.saturating_add(width).saturating_sub(base);
            result.push_text(&indent_string(wanted, tabstop, expandtab).into());
            result.push_text(&text.slice(range.start + indent_bytes(line)..range.end));
        }
        result.push('\n');
    }
    result
}

fn line_end(text: &rv_core::ByteText) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    if text.has_raw_bytes() {
        let buffer = rv_core::Buffer::with_empty_buffer(text.clone(), false);
        let line = buffer.line_content(0).unwrap();
        return line
            .editing_previous_boundary(line.len_bytes())
            .unwrap_or(0);
    }
    text.as_str()
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(byte, _)| byte)
}

fn last_native_byte(text: &rv_core::ByteText) -> usize {
    if !text.has_raw_bytes() {
        return text.len() - 1;
    }
    let buffer = rv_core::Buffer::with_empty_buffer(text.clone(), false);
    let length = buffer
        .native_byte_column(Pos {
            line: 0,
            byte: text.len(),
        })
        .unwrap();
    buffer
        .native_storage_position(rv_core::NativePos {
            line: 0,
            column: length - 1,
        })
        .unwrap()
        .byte
}
