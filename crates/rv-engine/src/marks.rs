use crate::{Editor, Mode};
use rv_core::Pos;

impl Editor {
    pub fn execute_address_jump(&mut self, line: usize) {
        self.set_cursor(Pos {
            line: line.saturating_sub(1).min(self.buffer().line_count() - 1),
            byte: 0,
        });
        self.execute_motion(crate::Motion::FirstNonBlank, None);
    }
    pub fn mark(&self, name: char) -> Option<Pos> {
        if matches!(name, '\'' | '`') {
            return self.windows[self.active_window].context_marks[0];
        }
        let id = self
            .file_marks
            .get(&name)
            .copied()
            .unwrap_or(self.windows[self.active_window].buffer);
        self.buffers.get(id)?.mark(name)
    }

    pub(super) fn with_context_marks<T>(
        &mut self,
        edit: impl FnOnce(&mut rv_core::Buffer) -> T,
    ) -> T {
        let window = &mut self.windows[self.active_window];
        self.buffers[window.buffer].with_context_marks(&mut window.context_marks, edit)
    }
    pub(super) fn set_pcmark(&mut self) {
        if self.global.is_some() {
            return;
        }
        let window = &mut self.windows[self.active_window];
        window.context_marks = [Some(window.cursor), window.context_marks[0]];
    }
    pub(super) fn check_pcmark(&mut self) {
        if self.global.is_some() {
            return;
        }
        let window = &mut self.windows[self.active_window];
        if let Some(previous) = window.context_marks[1].take()
            && (window.context_marks[0].is_none() || window.context_marks[0] == Some(window.cursor))
        {
            window.context_marks[0] = Some(previous);
        }
    }

    pub(super) fn jump_to_mark(&mut self, name: char, linewise: bool) {
        self.windows[self.active_window].desired_column = None;
        let current = self.windows[self.active_window].buffer;
        let target = self.file_marks.get(&name).copied().unwrap_or(current);
        let Some(pos) = self.mark(name) else {
            self.message = Some("マークが設定されていません".into());
            self.flush_generated_input();
            return;
        };
        self.set_pcmark();
        if target != current {
            if self.is_modified() {
                self.message = Some("未保存の変更があります".into());
                self.flush_generated_input();
                return;
            }
            if matches!(self.mode, Mode::Visual { .. }) {
                self.leave_visual();
            }
            let cursor = self.windows[self.active_window].cursor;
            self.buffers[current].set_mark('"', cursor);
            self.ensure_window_options(self.active_window, target);
            let window = &mut self.windows[self.active_window];
            window.alternate = Some(current);
            window.buffer = target;
            window.topline = 0;
            window.top_screen_row = 0;
        }
        let unaligned = !linewise
            && self
                .buffer()
                .line_content(pos.line)
                .is_some_and(|line| pos.byte < line.len_bytes())
            && self.buffer().pos_to_byte(pos).is_none();
        if let Some(pos) = crate::motion::mark_destination_at(self.buffer(), pos, linewise) {
            self.set_cursor(pos);
            self.windows[self.active_window].desired_column = None;
            if unaligned {
                self.windows[self.active_window].context_marks[1] = None;
            }
        }
    }
}
