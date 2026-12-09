use crate::{Editor, Operator, RegisterName};
use rv_core::Pos;

impl Editor {
    pub fn capture_ex_line_edit_background(&self) -> Option<crate::HistoryBackground> {
        (self.ex_range_confirmation_is_interactive()
            && !self.global_is_active()
            && self.history_output.is_none())
        .then(|| crate::HistoryBackground::capture(self))
    }

    pub fn ex_delete_line_report(
        &self,
        removed: usize,
        silence: crate::ExSilence,
    ) -> Option<crate::MessageLine> {
        if removed == 0
            || silence != crate::ExSilence::Inherit
            || self.global_is_active()
            || self.buffer().is_empty_buffer()
        {
            return None;
        }
        self.line_delta_report(-(removed as isize)).map(Into::into)
    }

    /// Exの解決済み行範囲（0始まり、終端を含まない）を既存オペレータへ渡す。
    pub fn execute_line_operator(
        &mut self,
        op: Operator,
        lines: std::ops::Range<usize>,
        register: Option<RegisterName>,
    ) -> Result<(), String> {
        self.execute_line_operator_with_silence(op, lines, register, crate::ExSilence::Inherit)
    }

    pub fn execute_line_operator_with_silence(
        &mut self,
        op: Operator,
        lines: std::ops::Range<usize>,
        register: Option<RegisterName>,
        silence: crate::ExSilence,
    ) -> Result<(), String> {
        if !matches!(op, Operator::Delete | Operator::Yank) {
            return Err("この行操作には未対応です".into());
        }
        if op == Operator::Delete {
            self.ensure_modifiable()?;
        }
        if lines.start >= lines.end || lines.end > self.buffer().line_count() {
            return Err("行番号が範囲外です".into());
        }
        if register.is_some_and(|name| ".:/%".contains(name.as_char())) {
            return Err("このレジスタには書き込めません".into());
        }
        if op == Operator::Delete && self.global_delete_batch_allowed(&lines, register) {
            self.delete_global_batch(lines.start, silence);
            return Ok(());
        }
        let empty = self.buffer().is_empty_buffer();
        let has_following_line = lines.end < self.buffer().line_count();
        if op == Operator::Delete {
            self.set_pcmark();
            self.set_cursor(Pos {
                line: lines.start,
                byte: 0,
            });
            self.execute_motion(crate::Motion::FirstNonBlank, None);
        }
        let before = self.windows[self.active_window].cursor;
        self.operate_line_range_record(
            op,
            lines.start,
            lines.end,
            register,
            before,
            crate::operator::OperatorContext::Ex(silence),
        );
        if self.pending_readonly.is_some() {
            return Ok(());
        }
        if op == Operator::Delete && !empty {
            if has_following_line {
                self.clear_completed_command_line_echo();
            }
            let id = self.windows[self.active_window].buffer;
            let start = Pos {
                line: lines.start,
                byte: 0,
            };
            self.buffers[id].set_operation_marks(start, start);
        }
        self.check_pcmark();
        Ok(())
    }

    pub fn finish_ex_delete_redraw(&mut self) {
        if self.ex_range_confirmation_is_interactive()
            && !self.global_is_active()
            && self.history_output.is_none()
            && self.message_acknowledgement.is_none()
            && self.text_cursor_message_visible()
            && let Some(message) = self.presentation_message()
            && !message.contains('\n')
            && self.ambiwidth().width(message) < usize::from(self.cols)
        {
            self.clear_message();
        }
    }

    pub(super) fn resume_ex_delete(
        &mut self,
        first: usize,
        end: usize,
        register: Option<RegisterName>,
        undo_start: Pos,
    ) {
        self.operate_line_range_record(
            Operator::Delete,
            first,
            end,
            register,
            undo_start,
            crate::operator::OperatorContext::Resume,
        );
        let id = self.windows[self.active_window].buffer;
        let start = Pos {
            line: first,
            byte: 0,
        };
        self.buffers[id].set_operation_marks(start, start);
        self.check_pcmark();
    }
}
