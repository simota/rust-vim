use crate::{
    BufferId, Command, Editor, Effect, MotionForce, MotionKind, Operator, Register, RegisterKind,
    RegisterName,
};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};

pub(super) struct SubstituteOperator {
    command: Command,
    buffer: BufferId,
    start: Pos,
    kind: MotionKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OperatorContext {
    Normal,
    Visual,
    Ex(crate::ExSilence),
    Resume,
}

impl OperatorContext {
    fn warns_readonly(self) -> bool {
        matches!(self, Self::Normal | Self::Visual)
    }
}

impl Editor {
    pub(super) fn start_substitute_operator(
        &mut self,
        command: Command,
        force: Option<MotionForce>,
    ) -> Vec<Effect> {
        let kind = match (force, self.last_motion_kind) {
            (Some(MotionForce::Line), _) => MotionKind::Linewise,
            (Some(MotionForce::Character), MotionKind::Exclusive) => MotionKind::Inclusive,
            (Some(MotionForce::Character), _) => MotionKind::Exclusive,
            (None, kind) => kind,
        };
        let window = &self.windows[self.active_window];
        self.pending_substitute_operator = Some(SubstituteOperator {
            command,
            buffer: window.buffer,
            start: window.cursor,
            kind,
        });
        self.execute_ex("%s//~/&")
    }

    pub(super) fn finish_substitute_operator(&mut self) -> Vec<Effect> {
        if self.pending_substitute.is_some() || self.pending_readonly.is_some() {
            return Vec::new();
        }
        let Some(task) = self.pending_substitute_operator.take() else {
            return Vec::new();
        };
        if self.windows[self.active_window].buffer != task.buffer {
            return Vec::new();
        }
        let Command::Operate { op, register, .. } = task.command else {
            unreachable!("operator pending during substitution");
        };
        let start = self.buffer().editing_floor_pos(task.start);
        let end = self.windows[self.active_window].cursor;
        let result = crate::operator_motion::normalize(self.buffer(), start, end, task.kind, op)
            .expect("substitution left valid operator positions");
        self.last_motion_kind = result.kind;
        self.begin_change(task.command);
        if op.is_case() {
            let cursor = result.range.start;
            self.case_range_with_cursor(op, result, cursor);
        } else {
            self.set_cursor(result.range.start);
            self.operate_range(op, result, register, false);
        }
        self.check_pcmark();
        self.finish_change();
        self.clipboard_write_effects()
    }

    pub(super) fn operate_motion(
        &mut self,
        op: Operator,
        motion: crate::Motion,
        count: Option<u32>,
        register: Option<RegisterName>,
    ) {
        if let crate::Motion::SearchRepeat { reverse } = motion {
            self.repeat_search(reverse, count, Some(op), register);
            return;
        }
        if motion.is_extra() {
            self.operate_extra_motion(op, motion, count, register);
            return;
        }
        self.last_motion_kind = motion.kind();
        if let crate::Motion::Mark { name, .. } = motion {
            match self.file_marks.get(&name) {
                Some(crate::marks::FileMark::RemovedBuffer { .. }) => {
                    self.report_text_cursor_message("E20: Mark not set".into());
                    self.cancel_change();
                    return;
                }
                Some(crate::marks::FileMark::InBuffer(id))
                    if *id != self.windows[self.active_window].buffer =>
                {
                    self.cancel_change();
                    return;
                }
                _ => {}
            }
            self.windows[self.active_window].desired_column = None;
        }
        let pos = self.windows[self.active_window].cursor;
        let resolved_motion = if let crate::Motion::Mark {
            name: '`',
            linewise,
        } = motion
        {
            crate::Motion::Mark {
                name: '\'',
                linewise,
            }
        } else {
            motion
        };
        let metrics = self.text_metrics();
        let Some(mut result) = self.with_context_marks(|buffer| {
            crate::operator_motion::resolve_operator_motion_with_metrics(
                buffer,
                pos,
                resolved_motion,
                count,
                op,
                metrics,
            )
        }) else {
            self.cancel_change();
            if matches!(motion, crate::Motion::WordBack | crate::Motion::WordBackBig) {
                self.execute_motion(motion, count);
            }
            return;
        };
        self.last_motion_kind = if motion == crate::Motion::Right
            && self
                .buffer()
                .line_content(result.range.end.line)
                .is_some_and(|line| !line.is_empty() && result.range.end.byte == line.len_bytes())
        {
            MotionKind::Inclusive
        } else {
            result.kind
        };
        if matches!(
            motion,
            crate::Motion::FirstLine
                | crate::Motion::LastLine
                | crate::Motion::LastLineEnd
                | crate::Motion::Mark { .. }
        ) {
            self.set_pcmark();
        }
        if result.kind == crate::MotionKind::Linewise
            && matches!(motion, crate::Motion::Up | crate::Motion::Down)
        {
            let (next, _) = crate::motion::destination_with_columns(
                self.buffer(),
                pos,
                if motion == crate::Motion::Up {
                    'k'
                } else {
                    'j'
                },
                self.windows[self.active_window].desired_column,
                count.unwrap_or(1),
                self.text_metrics(),
            )
            .expect("resolved vertical motion");
            result.range.start = if (pos.line, pos.byte) <= (next.line, next.byte) {
                pos
            } else {
                next
            };
        }
        if op == Operator::Yank
            && register.is_none_or(|name| name.as_char() != '_')
            && motion == crate::Motion::SpaceRight
            && result.kind == crate::MotionKind::Exclusive
            && result.range.end.byte > 0
            && result.range.end.byte
                == self
                    .buffer()
                    .line_content(result.range.end.line)
                    .unwrap()
                    .len_bytes()
        {
            let end = result.range.end;
            self.operate_range(op, result, register, false);
            let id = self.windows[self.active_window].buffer;
            let first = self.buffers[id].mark('[').unwrap();
            self.buffers[id].set_operation_marks(
                first,
                Pos {
                    byte: end.byte - 1,
                    ..end
                },
            );
            return;
        }
        let backward = op == Operator::Yank
            && result.kind == crate::MotionKind::Linewise
            && (result.range.start.line, result.range.start.byte) < (pos.line, pos.byte);
        self.operate_range(
            op,
            result,
            register,
            matches!(motion, crate::Motion::Mark { .. }),
        );
        if backward {
            self.execute_motion(motion, count);
        }
    }
    pub(super) fn operate_object(
        &mut self,
        op: Operator,
        object: crate::TextObject,
        count: u32,
        register: Option<RegisterName>,
    ) {
        if matches!(
            object,
            crate::TextObject::InnerParen
                | crate::TextObject::AroundParen
                | crate::TextObject::Block { .. }
        ) {
            self.set_pcmark();
        }
        let pos = self.windows[self.active_window].cursor;
        match crate::text_object::select(
            self.buffer(),
            pos,
            object,
            count,
            op,
            self.paragraph_macros(),
        ) {
            Ok(result) => {
                self.last_motion_kind = result.kind;
                let start = result.range.start;
                let linewise = result.kind == crate::MotionKind::Linewise;
                self.operate_range(op, result, register, false);
                if op == Operator::Yank && linewise {
                    self.set_cursor(start);
                }
            }
            Err(pos) => {
                self.cancel_change();
                let mut pos = self.buffer().floor_pos(pos);
                let line = self.buffer().line_content(pos.line).unwrap();
                if pos.byte == line.len_bytes() && pos.byte > 0 {
                    pos.byte = line.previous_boundary(pos.byte).unwrap();
                }
                self.set_cursor(pos);
            }
        }
    }
    pub(super) fn operate_range(
        &mut self,
        op: Operator,
        result: crate::MotionResult,
        register: Option<RegisterName>,
        numbered: bool,
    ) {
        self.operate_range_in_context(op, result, register, numbered, OperatorContext::Normal);
    }
    pub(super) fn operate_range_in_context(
        &mut self,
        op: Operator,
        result: crate::MotionResult,
        register: Option<RegisterName>,
        numbered: bool,
        context: OperatorContext,
    ) {
        if context == OperatorContext::Visual {
            self.last_motion_kind = result.kind;
        }
        if op.is_case() {
            self.case_range(op, result);
            return;
        }
        if op.is_shift() {
            let mut last = result.range.end.line;
            if result.kind == crate::MotionKind::Exclusive
                && result.range.end.byte == 0
                && last > result.range.start.line
            {
                last -= 1;
            }
            let amount = std::mem::replace(&mut self.shift_amount, 1);
            // do_pending_operator() puts the cursor on oap->start first.
            self.set_cursor(result.range.start);
            self.shift_lines(op == Operator::ShiftLeft, result.range.start, last, amount);
            return;
        }
        self.operate_range_record(op, result, register, numbered, context);
    }
    pub(super) fn operate_range_record(
        &mut self,
        op: Operator,
        result: crate::MotionResult,
        register: Option<RegisterName>,
        numbered: bool,
        context: OperatorContext,
    ) {
        let record = context != OperatorContext::Resume;
        if result.kind == crate::MotionKind::Linewise {
            self.operate_line_range_record(
                op,
                result.range.start.line,
                result.range.end.line + 1,
                register,
                result.range.start,
                context,
            );
            return;
        }
        let start = result.range.start;
        let empty_region = result.kind == crate::MotionKind::Exclusive && start == result.range.end;
        if (op == Operator::Yank || !empty_region) && !self.writable_register(register) {
            self.set_cursor(start);
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        let mut end = result.range.end;
        if result.kind == crate::MotionKind::Inclusive {
            end.byte = self
                .buffer()
                .line_content(end.line)
                .unwrap()
                .editing_next_boundary(end.byte)
                .unwrap_or(end.byte);
        }
        let text = selected_text(self.buffer(), start, end);
        let empty = text.is_empty();
        if op != Operator::Yank
            && (op == Operator::Change
                || !empty
                || (!empty_region && !self.buffer().is_empty_buffer()))
            && self.reject_unmodifiable()
        {
            self.set_cursor(start);
            self.cancel_change();
            return;
        }
        if record
            && (op == Operator::Yank
                || !empty
                || (op == Operator::Change
                    && result.kind == crate::MotionKind::Inclusive
                    && context != OperatorContext::Visual
                    && !self.buffer().is_empty_buffer()))
        {
            self.registers.record_with_numbered(
                op,
                register,
                Register {
                    text,
                    kind: RegisterKind::Charwise,
                },
                numbered,
            );
        }
        if op == Operator::Yank {
            let mut last = result.range.end;
            if result.kind == crate::MotionKind::Inclusive
                && let Some(next) = self
                    .buffer()
                    .line_content(last.line)
                    .unwrap()
                    .editing_next_boundary(last.byte)
            {
                last.byte = next - 1;
            }
            let len = self.buffer().line_content(last.line).unwrap().len_bytes();
            if last.byte == len && len > 0 {
                last.byte -= 1;
            }
            let id = self.windows[self.active_window].buffer;
            if register.is_none_or(|name| name.as_char() != '_') {
                self.buffers[id].set_operation_marks(start, last);
            }
            self.set_cursor(start);
            if end.line > start.line {
                self.report_yank(end.line - start.line + 1, register, context);
            }
            return;
        }
        if empty && op == Operator::Delete && result.kind == crate::MotionKind::Inclusive {
            self.set_cursor(start);
            return;
        }
        if context.warns_readonly()
            && (op == Operator::Change || !empty || !self.buffer().is_empty_buffer())
            && let Some(request) = self.readonly_warning_request()
        {
            if register.is_none_or(|name| name.as_char() != '_')
                && (!empty
                    || (op == Operator::Change
                        && result.kind == crate::MotionKind::Inclusive
                        && !self.buffer().is_empty_buffer()))
            {
                let mut last = result.range.end;
                if result.kind == crate::MotionKind::Inclusive {
                    last.byte = self
                        .buffer()
                        .line_content(last.line)
                        .unwrap()
                        .editing_next_boundary(last.byte)
                        .map_or(last.byte, |byte| byte - 1);
                }
                let len = self.buffer().line_content(last.line).unwrap().len_bytes();
                if last.byte == len && len > 0 {
                    last.byte -= 1;
                }
                let id = self.windows[self.active_window].buffer;
                self.buffers[id].set_operation_marks(start, last);
            }
            self.set_cursor(start);
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::OperateRange {
                    op,
                    result,
                    register,
                    numbered,
                },
                false,
            );
            return;
        }
        if empty {
            if op == Operator::Change || !self.buffer().is_empty_buffer() {
                self.with_context_marks(|buffer| buffer.save_undo_lines(start.line, 1, start));
            }
            self.set_cursor(start);
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        let old_line_count = self.buffer().line_count();
        let first = self.buffer().native_position(start).unwrap();
        let last = self.buffer().native_position(end).unwrap();
        let mut after = start;
        if op == Operator::Delete
            && end.byte == self.buffer().line_content(end.line).unwrap().len_bytes()
            && start.byte > 0
        {
            after.byte = self
                .buffer()
                .line_content(start.line)
                .unwrap()
                .editing_previous_boundary(start.byte)
                .unwrap_or(0);
        }
        let after_native = self.buffer().native_position(after).unwrap();
        let prepared = self
            .buffer()
            .prepare_native_edit(first..last, "".into(), after_native)
            .unwrap();
        let after = prepared.cursor_after;
        let id = self.windows[self.active_window].buffer;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                edits: vec![prepared.edit],
                mark_policy: prepared.mark_policy,
                cursor_before: start,
                cursor_after: after,
            })
        });
        let mark_start = self.buffer().native_mark_position(first);
        self.buffers[id].set_operation_marks(mark_start, mark_start);
        self.buffers[id].set_change_mark(if end.line > start.line {
            Pos {
                line: start.line + 1,
                byte: 0,
            }
        } else {
            mark_start
        });
        // check_cursor_col() keeps the cursor past the end of the line while
        // a command typed after Insert Ctrl-O runs (restart_edit).
        let after = if op == Operator::Delete && self.ctrl_o_restart.is_some() {
            self.buffer().floor_pos(start)
        } else {
            after
        };
        self.set_cursor(after);
        self.clear_readonly_after_line_change(old_line_count);
        if op == Operator::Change {
            self.windows[self.active_window].cursor = after;
            self.enter_insert('i');
        }
    }
    pub(super) fn operate_lines(
        &mut self,
        op: Operator,
        count: u32,
        register: Option<RegisterName>,
    ) {
        self.last_motion_kind = MotionKind::Linewise;
        if count > 1
            && self.windows[self.active_window].cursor.line == self.buffer().line_count() - 1
        {
            self.cancel_change();
            return;
        }
        let first = self.windows[self.active_window].cursor.line;
        let end = first
            .saturating_add(count as usize)
            .min(self.buffer().line_count());
        let line = self
            .buffer()
            .line_content(end - 1)
            .expect("line operator end");
        let byte = line
            .char_indices()
            .find(|(_, c)| !matches!(c, ' ' | '\t'))
            .map_or_else(
                || line.previous_boundary(line.len_bytes()).unwrap_or(0),
                |(byte, _)| byte,
            );
        let destination = Pos {
            line: end - 1,
            byte,
        };
        let original = self.windows[self.active_window].cursor;
        let undo_start = if (original.line, original.byte) <= (destination.line, destination.byte) {
            original
        } else {
            destination
        };
        self.operate_line_range(op, first, end, register, undo_start);
    }
    pub(super) fn operate_line_range(
        &mut self,
        op: Operator,
        first: usize,
        end: usize,
        register: Option<RegisterName>,
        undo_start: Pos,
    ) {
        self.operate_line_range_record(
            op,
            first,
            end,
            register,
            undo_start,
            OperatorContext::Normal,
        );
    }
    pub(super) fn operate_line_range_record(
        &mut self,
        op: Operator,
        first: usize,
        end: usize,
        register: Option<RegisterName>,
        undo_start: Pos,
        context: OperatorContext,
    ) {
        if op.is_shift() {
            let amount = std::mem::replace(&mut self.shift_amount, 1);
            let start = if undo_start.line == first {
                undo_start
            } else {
                Pos {
                    line: first,
                    byte: 0,
                }
            };
            self.set_cursor(start);
            self.shift_lines(op == Operator::ShiftLeft, start, end - 1, amount);
            return;
        }
        if op.is_case() {
            self.case_range(
                op,
                crate::MotionResult {
                    range: Pos {
                        line: first,
                        byte: if undo_start.line == first {
                            undo_start.byte
                        } else {
                            0
                        },
                    }..Pos {
                        line: end - 1,
                        byte: 0,
                    },
                    kind: crate::MotionKind::Linewise,
                },
            );
            return;
        }
        let record = context != OperatorContext::Resume;
        if !self.writable_register(register) {
            if op != Operator::Yank {
                self.set_cursor(undo_start);
            }
            if op == Operator::Change {
                self.enter_insert('i');
            }
            return;
        }
        if op != Operator::Yank
            && (op == Operator::Change || !self.buffer().is_empty_buffer())
            && self.reject_unmodifiable()
        {
            self.set_cursor(undo_start);
            self.cancel_change();
            return;
        }
        if op != Operator::Yank && self.buffer().is_empty_buffer() {
            if op == Operator::Change {
                if context.warns_readonly()
                    && let Some(request) = self.readonly_warning_request()
                {
                    self.suspend_readonly(
                        request,
                        crate::readonly_warning::ReadonlyIntent::OperateLines {
                            op,
                            first,
                            end,
                            register,
                            undo_start,
                        },
                        false,
                    );
                    return;
                }
                self.with_context_marks(|buffer| buffer.save_undo_lines(first, 1, undo_start));
                self.enter_insert('i');
            }
            return;
        }
        let start_byte = self
            .buffer()
            .pos_to_byte(Pos {
                line: first,
                byte: 0,
            })
            .unwrap();
        let end_byte = if end < self.buffer().line_count() {
            self.buffer()
                .pos_to_byte(Pos { line: end, byte: 0 })
                .unwrap()
        } else {
            self.buffer().len_bytes()
        };
        let mut text = self.buffer().byte_text(start_byte..end_byte);
        if end == self.buffer().line_count() {
            text.push('\n');
        }
        if record {
            self.registers.record(
                op,
                register,
                Register {
                    text,
                    kind: RegisterKind::Linewise,
                },
            );
        }
        if op == Operator::Yank {
            if register.is_some_and(|name| name.as_char() == '_') {
                return;
            }
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].set_linewise_operation_marks(first, end - 1);
            self.report_yank(end - first, register, context);
            return;
        }
        if let OperatorContext::Ex(silence) = context
            && let Some(request) = self.readonly_warning_with_silence(silence)
        {
            if register.is_none_or(|name| name.as_char() != '_') {
                let id = self.windows[self.active_window].buffer;
                self.buffers[id].set_linewise_operation_marks(first, end - 1);
            }
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::ExDelete {
                    first,
                    end,
                    register,
                    undo_start,
                },
                false,
            );
            return;
        }
        if context.warns_readonly()
            && let Some(request) = self.readonly_warning_request()
        {
            if register.is_none_or(|name| name.as_char() != '_') {
                let id = self.windows[self.active_window].buffer;
                self.buffers[id].set_linewise_operation_marks(first, end - 1);
            }
            self.set_cursor(Pos {
                line: first,
                byte: undo_start.byte,
            });
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::OperateLines {
                    op,
                    first,
                    end,
                    register,
                    undo_start,
                },
                false,
            );
            return;
        }
        let start = self
            .buffer()
            .pos_to_byte(Pos {
                line: first,
                byte: 0,
            })
            .expect("line start");
        let next = if end < self.buffer().line_count() {
            self.buffer()
                .pos_to_byte(Pos { line: end, byte: 0 })
                .expect("next line")
        } else {
            self.buffer().len_bytes()
        };
        // 'autoindent' keeps the first line's indent (Vim's op_delete for OP_CHANGE).
        let kept_indent = if op == Operator::Change && self.bool_option("autoindent") {
            let line = self.line_string(first);
            line[..crate::everyday_edit::indent_bytes(&line)].to_owned()
        } else {
            String::new()
        };
        let (range, text, policy, after) = if op == Operator::Change {
            (
                start..next,
                if end < self.buffer().line_count() {
                    format!("{kept_indent}\n")
                } else {
                    kept_indent.clone()
                },
                MarkPolicy::Linewise {
                    at: first + 1,
                    deleted: end - first - 1,
                    inserted: 0,
                },
                Pos {
                    line: first,
                    byte: kept_indent.len(),
                },
            )
        } else {
            let deleting_tail = end == self.buffer().line_count();
            let start = if deleting_tail && first > 0 {
                start - 1
            } else {
                start
            };
            let remaining = self.buffer().line_count() - (end - first);
            let line = first.min(remaining.saturating_sub(1));
            let byte = if remaining == 0 {
                0
            } else {
                let source = if deleting_tail { first - 1 } else { end };
                let content = self.buffer().line_content(source).expect("remaining line");
                content
                    .char_indices()
                    .find(|(_, c)| !matches!(c, ' ' | '\t'))
                    .map_or_else(
                        || content.previous_boundary(content.len_bytes()).unwrap_or(0),
                        |(byte, _)| byte,
                    )
            };

            (
                start..next,
                String::new(),
                MarkPolicy::Linewise {
                    at: first,
                    deleted: end - first,
                    inserted: 0,
                },
                Pos { line, byte },
            )
        };
        let old_line_count = self.buffer().line_count();
        let operation_start = Pos {
            byte: self.buffer().native_byte_column(undo_start).unwrap(),
            ..undo_start
        };
        let id = self.windows[self.active_window].buffer;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Save,
                edits: vec![Edit {
                    range,
                    text: text.into(),
                }],
                mark_policy: policy,
                cursor_before: if op == Operator::Change && end - first > 1 {
                    Pos {
                        line: first + 1,
                        byte: undo_start.byte,
                    }
                } else {
                    undo_start
                },
                cursor_after: after,
            })
        });
        if op == Operator::Change && end - first > 1 {
            self.with_context_marks(|buffer| buffer.save_undo_lines(first, 1, after));
        }
        self.buffers[id].set_native_operation_marks(operation_start, operation_start);
        self.buffers[id].set_change_mark(Pos {
            line: first,
            byte: 0,
        });
        self.set_cursor(after);
        if op == Operator::Delete
            && self.buffer().is_empty_buffer()
            && !self.input_silent
            && !matches!(context, OperatorContext::Ex(silence) if silence != crate::ExSilence::Inherit)
        {
            self.report_text_cursor_message("--No lines in buffer--".into());
        }
        if !matches!(context, OperatorContext::Ex(_)) {
            self.clear_readonly_after_line_change(old_line_count);
            if op == Operator::Delete
                && !self.input_silent
                && self.global.is_none()
                && !self.buffer().is_empty_buffer()
            {
                let delta = self.buffer().line_count() as isize - old_line_count as isize;
                if let Some(message) = self.line_delta_report(delta) {
                    self.report_text_cursor_message(message);
                }
            }
        }
        if op == Operator::Change {
            self.enter_insert('i');
            self.did_ai = self.bool_option("autoindent");
        }
    }

    fn report_yank(
        &mut self,
        count: usize,
        register: Option<RegisterName>,
        context: OperatorContext,
    ) {
        if !matches!(context, OperatorContext::Normal | OperatorContext::Visual)
            || self.normal_ex_silence() != crate::ExSilence::Inherit
        {
            return;
        }
        let Some(message) = self.yank_line_report(count, register) else {
            return;
        };
        let display = if self.short_message(b'T') {
            crate::truncate_native_message(
                message.as_bytes(),
                usize::from(self.message_footer_columns().saturating_sub(1)),
                self.ambiwidth(),
            )
            .as_str()
            .to_owned()
        } else {
            message.clone()
        };
        self.show_yank_report(crate::MessageLine::new(message.into_bytes(), display));
    }

    pub fn yank_line_report(&self, count: usize, register: Option<RegisterName>) -> Option<String> {
        if count <= self.report_threshold() || register.is_some_and(|name| name.as_char() == '_') {
            return None;
        }
        let unit = if count == 1 { "line" } else { "lines" };
        let mut message = format!("{count} {unit} yanked");
        if let Some(name) = register {
            message.push_str(&format!(" into \"{}", name.as_char()));
        }
        Some(message)
    }

    pub fn show_yank_report(&mut self, report: crate::MessageLine) {
        if report.fits_footer(self.message_footer_columns(), self.ambiwidth()) {
            self.report_text_cursor_message_lines(vec![report]);
        } else {
            self.show_message_output_lines(vec![report]);
        }
    }
}

fn selected_text(buffer: &rv_core::Buffer, start: Pos, end: Pos) -> rv_core::ByteText {
    buffer
        .native_byte_text(
            buffer.native_position(start).unwrap()..buffer.native_position(end).unwrap(),
        )
        .unwrap()
}
