use crate::{Editor, history_report::HistoryCounts};
use rv_core::{HistoryChange, Pos};
impl Editor {
    /// wall clockは実行ファイルから注入し、engine内で時刻を取得しない。
    pub fn set_time(&mut self, time: isize) {
        self.clock = time;
        for buffer in self.buffers.values_mut() {
            buffer.set_undo_time(time);
        }
    }
    pub(super) fn sync_undo_time(&mut self) {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_undo_time(self.clock);
    }

    pub fn execute_ex_undo(&mut self) {
        if self.reject_unmodifiable() {
            return;
        }
        if !self.defer_readonly_ex_undo() {
            self.undo_changes(false, 1, true);
        }
    }

    pub fn execute_ex_absolute_undo(&mut self, sequence: usize) -> Result<(), String> {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].close_undo_group();
        let target = self.buffers[id]
            .undo_absolute_destination(sequence)
            .ok_or_else(|| format!("E830: Undo number {sequence} not found"))?;
        if !self.defer_readonly_absolute_history(target) {
            self.apply_absolute_history_target(target);
        }
        Ok(())
    }
    pub(super) fn apply_absolute_history_target(&mut self, target: rv_core::HistoryTarget) {
        let mut counts = self.move_to_history_target(target.sequence, true);
        let id = self.windows[self.active_window].buffer;
        assert!(self.buffers[id].finish_undo_target(target));
        counts.prefer_absolute_header(self);
        self.show_history_counts(counts);
    }
    fn history_cursor(&mut self, change: &HistoryChange) {
        let saved = change.saved_cursor;
        let mut row = change.cursor_line.min(self.buffer().line_count() - 1);
        if !change.cursor_before_start && saved.line.checked_add(1) == Some(row) && row > 0 {
            row -= 1;
        }
        let line = self
            .buffer()
            .line_content(row)
            .expect("history cursor line");
        let byte = if !change.cursor_before_start && saved.line == row {
            saved.byte
        } else {
            line.char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || line.previous_boundary(line.len_bytes()).unwrap_or(0),
                    |(byte, _)| byte,
                )
        };
        let mut pos = Pos { line: row, byte };
        if pos.byte >= line.len_bytes() {
            pos.byte = line.previous_boundary(line.len_bytes()).unwrap_or(0);
        }
        self.windows[self.active_window].cursor = pos;
        self.clear_ex_line_context();
    }
    pub(super) fn undo_changes(&mut self, redo: bool, count: u32, ex: bool) {
        let id = self.windows[self.active_window].buffer;
        let count = if !redo && self.buffers[id].undo_group_is_open() {
            1
        } else {
            count
        };
        let mut counts = HistoryCounts::new(self, ex);
        let mut applied = false;
        for _ in 0..count {
            let previous = self.windows[self.active_window].context_marks;
            self.set_pcmark();
            let notice = if redo {
                self.with_context_marks(|buffer| buffer.redo())
            } else {
                self.with_context_marks(|buffer| buffer.undo())
            };
            let Some(notice) = notice else {
                self.windows[self.active_window].context_marks = previous;
                if !applied {
                    self.report_history_boundary(!redo, ex);
                }
                break;
            };
            counts.add(&notice);
            applied = true;
            self.history_cursor(&notice);
        }
        if applied {
            self.show_history_counts(counts);
        }
        // Native checks the previous-context mark before mb_adjust_cursor.
        self.check_pcmark();
        let pos = self.windows[self.active_window].cursor;
        self.set_cursor(pos);
    }
    pub(super) fn move_history(&mut self, later: bool, count: u32) {
        self.execute_history(later, usize::try_from(count).expect("history count"), false);
    }
    pub fn execute_ex_history(&mut self, later: bool, count: usize) {
        self.execute_history(later, count, true);
    }
    fn execute_history(&mut self, later: bool, count: usize, ex: bool) {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].close_undo_group();
        if let Some(target) = self.buffers[id].undo_sequence_destination(later, count) {
            if !self.defer_readonly_history(target) {
                self.apply_history_target(target, ex);
            }
        } else {
            self.report_history_boundary(!later && count != 0, ex);
        }
    }
    pub fn execute_ex_file_history(&mut self, later: bool, count: usize) {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].close_undo_group();
        if let Some(target) = self.buffers[id].undo_file_destination(later, count) {
            if !self.defer_readonly_history(target) {
                self.apply_history_target(target, true);
            }
        } else {
            self.report_history_boundary(!later && count != 0, true);
        }
    }
    pub fn execute_ex_time_history(&mut self, step: isize) {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].close_undo_group();
        if let Some(target) = self.buffers[id].find_undo_time_destination(step) {
            if !self.defer_readonly_history(target) {
                self.apply_history_target(target, true);
            }
        } else {
            self.report_history_boundary(step < 0, true);
        }
    }
    pub(super) fn apply_history_target(&mut self, target: rv_core::HistoryTarget, ex: bool) {
        let counts = self.move_to_history_target(target.sequence, ex);
        let id = self.windows[self.active_window].buffer;
        assert!(self.buffers[id].finish_undo_target(target));
        self.show_history_counts(counts);
    }
    pub(super) fn interrupt_history_target(
        &mut self,
        target: rv_core::HistoryTarget,
        ex: bool,
        absolute: bool,
    ) {
        let mut counts = HistoryCounts::new(self, ex);
        if self.buffer().undo_step_is_backwards(target.sequence) == Some(true) {
            counts.add(&self.step_history_target(target.sequence));
            self.check_pcmark();
            let pos = self.windows[self.active_window].cursor;
            self.set_cursor(pos);
        }
        if absolute {
            counts.prefer_absolute_header(self);
        }
        self.show_history_counts(counts);
    }
    fn step_history_target(&mut self, target: usize) -> HistoryChange {
        self.set_pcmark();
        let change = self
            .with_context_marks(|buffer| buffer.step_to_undo_sequence(target))
            .expect("existing history target");
        self.history_cursor(&change);
        change
    }
    fn move_to_history_target(&mut self, target: usize, ex: bool) -> HistoryCounts {
        let id = self.windows[self.active_window].buffer;
        let mut counts = HistoryCounts::new(self, ex);
        while self.buffers[id].undo_position() != target {
            counts.add(&self.step_history_target(target));
        }
        self.check_pcmark();
        let pos = self.windows[self.active_window].cursor;
        self.set_cursor(pos);
        counts
    }
}
