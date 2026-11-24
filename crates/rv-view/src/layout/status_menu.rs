use crate::{Cell, Frame, wildmenu};
use rv_engine::{BufferId, Editor};

struct MenuRow {
    row: u16,
    cells: Vec<Cell>,
}

impl MenuRow {
    fn paint(&self, frame: &mut Frame, row: u16) {
        for (column, cell) in self.cells.iter().enumerate() {
            frame.set_cell(column as u16, row, cell.clone());
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Screen {
    dimensions: (u16, u16),
    redraw: u64,
    buffer: BufferId,
    version: u64,
}

#[derive(Default)]
pub(super) struct StatusMenu {
    screen: Option<Screen>,
    previous: Option<MenuRow>,
    displaced: Option<MenuRow>,
}

impl StatusMenu {
    pub(super) fn before_command(&mut self, editor: &Editor, frame: &mut Frame) {
        if editor.status_line_rows() == 0 {
            *self = Self::default();
            return;
        }
        let dimensions = frame.dimensions();
        let screen = Screen {
            dimensions,
            redraw: editor.screen_redraw_generation(),
            buffer: editor
                .window(editor.active_window_id())
                .expect("active window")
                .buffer_id(),
            version: editor.buffer().version(),
        };
        if self.screen != Some(screen) {
            *self = Self {
                screen: Some(screen),
                ..Self::default()
            };
        }
        let rows = dimensions.1;
        let menu_row = wildmenu::row(editor, rows);
        if let Some(previous) = self.previous.take()
            && Some(previous.row) != menu_row
        {
            self.displaced = Some(previous);
        }
        if editor.command_line().is_none()
            && let Some(menu) = self.displaced.as_mut()
        {
            menu.row = rows.saturating_sub(2);
            menu.paint(frame, menu.row);
        }
    }

    pub(super) fn after_command(&mut self, editor: &Editor, frame: &mut Frame) {
        if editor.command_line().is_none() {
            return;
        }
        let (cols, rows) = frame.dimensions();
        let menu_row = wildmenu::row(editor, rows);
        let command_start = usize::from(rows).saturating_sub(editor.command_line_display_rows());
        if let Some(menu) = &self.displaced {
            if Some(menu.row) == menu_row || usize::from(menu.row) >= command_start {
                self.displaced = None;
            } else if editor.command_completion_output().is_none() {
                menu.paint(frame, menu.row);
            }
        }
        if editor.completion_menu_uses_existing_status_line()
            && let Some(row) = menu_row.filter(|&row| row < rows.saturating_sub(2))
        {
            self.previous = Some(MenuRow {
                row,
                cells: (0..cols)
                    .map(|col| frame.cell(col, row).expect("menu cell").clone())
                    .collect(),
            });
        }
    }
}
