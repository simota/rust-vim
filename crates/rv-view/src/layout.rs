use crate::{Cell, Frame, Style};
use rv_engine::Editor;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

struct Painter<'a> {
    frame: &'a mut Frame,
    cols: u16,
    height: u16,
    row: u16,
    col: u16,
}
impl Painter<'_> {
    fn prepare(&mut self, width: u16) {
        if self.col == self.cols {
            self.row += 1;
            self.col = 0;
        }
        if width > self.cols - self.col && width <= self.cols {
            self.frame.set_cell(self.col, self.row, Cell::new(">", 1));
            self.row += 1;
            self.col = 0;
        }
    }
    fn cursor(&mut self) {
        if self.row < self.height {
            self.frame.set_cursor(Some((self.col, self.row)));
        }
    }
    fn paint(&mut self, text: &str, width: u16) {
        if self.row >= self.height {
            return;
        }
        if width > self.cols {
            self.frame.set_cell(self.col, self.row, Cell::new(">", 1));
            self.col += 1;
        } else {
            self.frame
                .set_cell(self.col, self.row, Cell::new(text, width));
            for offset in 1..width {
                self.frame
                    .set_cell(self.col + offset, self.row, Cell::new("", 0));
            }
            self.col += width;
        }
    }
}

pub(super) fn render_buffer(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = frame.dimensions();
    let height = rows.saturating_sub(1);
    if cols == 0 || height == 0 {
        return;
    }
    let cursor = editor.cursor();
    let topline = editor
        .window(editor.active_window_id())
        .expect("active window")
        .topline();
    let mut painter = Painter {
        frame,
        cols,
        height,
        row: 0,
        col: 0,
    };
    let mut line = topline;
    while painter.row < height {
        let Some(text) = editor.buffer().line(line) else {
            break;
        };
        let text = text.strip_suffix('\n').unwrap_or(&text);
        painter.col = 0;
        let mut logical_col = 0usize;
        for (byte, grapheme) in text.grapheme_indices(true) {
            if grapheme == "\t" {
                let spaces = 8 - logical_col % 8;
                for offset in 0..spaces {
                    painter.prepare(1);
                    if cursor == (line, byte) && offset == 0 {
                        painter.cursor();
                    }
                    painter.paint(" ", 1);
                    if painter.row >= height {
                        return;
                    }
                }
                logical_col += spaces;
            } else {
                let first = grapheme.chars().next().expect("grapheme");
                let display = if first.is_ascii_control() {
                    if first == '\u{7f}' {
                        "^?".to_owned()
                    } else {
                        format!("^{}", char::from(first as u8 + 64))
                    }
                } else if grapheme.width() == 0 {
                    format!(" {grapheme}")
                } else {
                    grapheme.to_owned()
                };
                let width = display.width().max(1) as u16;
                painter.prepare(width);
                if cursor == (line, byte) {
                    painter.cursor();
                }
                painter.paint(&display, width);
                if painter.row >= height {
                    return;
                }
                logical_col += usize::from(width);
            }
        }
        if cursor == (line, text.len()) {
            painter.prepare(1);
            painter.cursor();
        }
        painter.row += 1;
        line += 1;
    }
    while painter.row < height {
        let mut cell = Cell::new("~", 1);
        cell.style = Style::EndOfBuffer;
        painter.frame.set_cell(0, painter.row, cell);
        painter.row += 1;
    }
}
