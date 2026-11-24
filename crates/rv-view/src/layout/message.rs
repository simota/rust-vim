use crate::{Cell, Frame};
use rv_engine::{BufferId, Editor, Mode, TextMetrics};

struct Message {
    cells: Vec<Cell>,
    dimensions: (u16, u16),
    viewport: (usize, usize),
    buffer: BufferId,
    metrics: TextMetrics,
    generation: (u64, u64),
}
#[derive(Default)]
pub(super) struct MessageCache(Option<Message>);
impl MessageCache {
    pub(super) fn paint(&mut self, editor: &Editor, frame: &mut Frame, redraw_command_line: bool) {
        let dimensions = frame.dimensions();
        let (cols, rows) = dimensions;
        let buffer = editor
            .window(editor.active_window_id())
            .expect("active window")
            .buffer_id();
        let metrics = editor.presentation_text_metrics();
        let viewport = editor.presentation_viewport();
        let generation = (
            editor.screen_redraw_generation(),
            editor.command_line_redraw_generation(),
        );
        if cols == 0
            || rows == 0
            || editor.history_output().is_some()
            || editor.readonly_messages_active()
        {
            self.0 = None;
        } else if editor.text_cursor_message_visible()
            || editor.history_message_keeps_text_cursor()
            || editor.normal_interrupt_hint_visible()
        {
            let message_columns = if editor.normal_interrupt_hint_visible()
                && editor.ruler_enabled()
                && editor.status_line_rows() == 0
            {
                editor.ruler_column().min(cols)
            } else {
                cols
            };
            self.0 = Some(Message {
                cells: (0..message_columns)
                    .map(|col| frame.cell(col, rows - 1).unwrap().clone())
                    .collect(),
                dimensions,
                viewport,
                buffer,
                metrics,
                generation,
            });
        } else if redraw_command_line {
            self.0 = None;
        } else if let Some(message) = self.0.take()
            && message.dimensions == dimensions
            && message.viewport == viewport
            && message.buffer == buffer
            && message.metrics == metrics
            && message.generation == generation
            && editor.mode() == Mode::Normal
            && editor.command_line().is_none()
            && (0..message.cells.len() as u16).all(|col| {
                frame
                    .cell(col, rows - 1)
                    .is_some_and(|cell| cell.text == " ")
            })
        {
            // Nativeはcmdline再描画まで表示済みの履歴messageを消さない。
            for (col, cell) in message.cells.iter().enumerate() {
                frame.set_cell(col as u16, rows - 1, cell.clone());
            }
            self.0 = Some(message);
        }
    }
}
