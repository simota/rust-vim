//! 端末に依存しない画面モデル。
use rv_engine::Editor;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Normal,
    EndOfBuffer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub text: String,
    pub width: u16,
    pub style: Style,
}

impl Cell {
    pub fn new(text: impl Into<String>, width: u16) -> Self {
        Self {
            text: text.into(),
            width,
            style: Style::Normal,
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new(" ", 1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    cols: u16,
    rows: u16,
    cells: Vec<Cell>,
    cursor: Option<(u16, u16)>,
}

impl Frame {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols,
            rows,
            cells: vec![Cell::default(); usize::from(cols) * usize::from(rows)],
            cursor: None,
        }
    }

    pub fn dimensions(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    pub fn cell(&self, col: u16, row: u16) -> Option<&Cell> {
        if col >= self.cols || row >= self.rows {
            return None;
        }
        self.cells
            .get(usize::from(row) * usize::from(self.cols) + usize::from(col))
    }

    pub fn set_cell(&mut self, col: u16, row: u16, cell: Cell) {
        if col < self.cols && row < self.rows {
            self.cells[usize::from(row) * usize::from(self.cols) + usize::from(col)] = cell;
        }
    }

    pub fn cursor(&self) -> Option<(u16, u16)> {
        self.cursor
    }

    pub fn set_cursor(&mut self, cursor: Option<(u16, u16)>) {
        self.cursor = cursor.filter(|&(col, row)| col < self.cols && row < self.rows);
    }
}

pub fn render(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = editor.dimensions();
    *frame = Frame::new(cols, rows);
    for row in editor.buffer().line_count().min(usize::from(rows)) as u16..rows.saturating_sub(1) {
        let mut cell = Cell::new("~", 1);
        cell.style = Style::EndOfBuffer;
        frame.set_cell(0, row, cell);
    }
    for row in 0..rows.saturating_sub(1) {
        let Some(text) = editor.buffer().line(usize::from(row)) else {
            break;
        };
        let mut col = 0;
        for grapheme in text.trim_end_matches('\n').graphemes(true) {
            let width = grapheme.width() as u16;
            if width == 0 || col + width > cols {
                break;
            }
            frame.set_cell(col, row, Cell::new(grapheme, width));
            for offset in 1..width {
                frame.set_cell(col + offset, row, Cell::new("", 0));
            }
            col += width;
        }
    }
    let (line, byte) = editor.cursor();
    if let Some(text) = editor.buffer().line(line) {
        let col = text[..byte].width();
        frame.set_cursor(u16::try_from(col).ok().zip(u16::try_from(line).ok()));
    }
    if let Some(command) = editor.command_line().filter(|_| cols > 0 && rows > 0) {
        let row = rows - 1;
        frame.set_cell(0, row, Cell::new(":", 1));
        let mut col = 1;
        for grapheme in command.graphemes(true) {
            let width = grapheme.width() as u16;
            if width == 0 || col + width > cols {
                break;
            }
            frame.set_cell(col, row, Cell::new(grapheme, width));
            for offset in 1..width {
                frame.set_cell(col + offset, row, Cell::new("", 0));
            }
            col += width;
        }
        frame.set_cursor(Some((col.min(cols - 1), row)));
    }
}
