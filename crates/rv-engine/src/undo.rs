use crate::Editor;
use rv_core::{HistoryChange, Pos};
impl Editor {
    fn history_cursor(&mut self, change: &HistoryChange) {
        let saved = change.saved_cursor;
        let mut row = change.cursor_line.min(self.buffer().line_count() - 1);
        if saved.line.checked_add(1) == Some(row) && row > 0 {
            row -= 1;
        }
        let line = self
            .buffer()
            .line_content(row)
            .expect("history cursor line");
        let byte = if saved.line == row {
            saved.byte
        } else {
            line.char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || line.previous_boundary(line.len_bytes()).unwrap_or(0),
                    |(byte, _)| byte,
                )
        };
        let mut pos = self.buffer().floor_pos(Pos { line: row, byte });
        if pos.byte >= line.len_bytes() {
            pos.byte = line.previous_boundary(line.len_bytes()).unwrap_or(0);
        }
        self.set_cursor(pos);
    }
    pub(super) fn undo_changes(&mut self, redo: bool, count: u32) {
        let id = self.windows[self.active_window].buffer;
        let count = if !redo && self.buffers[id].undo_group_is_open() {
            1
        } else {
            count
        };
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
                self.message = Some("履歴の端です".into());
                break;
            };
            self.history_cursor(&notice);
        }
    }
    pub(super) fn move_history(&mut self, later: bool, count: u32) {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].close_undo_group();
        let current = self.buffers[id].undo_sequence();
        let count = usize::try_from(count).expect("history count");
        let target = if later {
            current
                .saturating_add(count)
                .min(self.buffers[id].latest_undo_sequence())
        } else {
            current.saturating_sub(count)
        };
        while self.buffers[id].undo_sequence() != target {
            self.set_pcmark();
            let change = self
                .with_context_marks(|buffer| buffer.step_to_undo_sequence(target))
                .expect("existing history target");
            self.history_cursor(&change);
        }
    }
}
