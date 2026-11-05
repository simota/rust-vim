use crate::{Cell, Frame, Style};
use rv_engine::Editor;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

struct Painter<'a> {
    frame: &'a mut Frame,
    cols: u16,
    height: usize,
    skip: usize,
    logical_cursor: Option<(u16, usize)>,
    row: usize,
    col: u16,
}
impl Painter<'_> {
    fn prepare(&mut self, width: u16) {
        if self.col == self.cols {
            self.row += 1;
            self.col = 0;
        }
        if width > self.cols - self.col && width <= self.cols {
            self.put(self.col, Cell::new(">", 1));
            self.row += 1;
            self.col = 0;
        }
    }
    fn put(&mut self, col: u16, cell: Cell) {
        if self.row >= self.skip && self.row - self.skip < self.height {
            self.frame
                .set_cell(col, (self.row - self.skip) as u16, cell);
        }
    }
    fn cursor(&mut self) {
        self.logical_cursor = Some((self.col, self.row));
        if self.row >= self.skip && self.row - self.skip < self.height {
            self.frame
                .set_cursor(Some((self.col, (self.row - self.skip) as u16)));
        }
    }
    fn paint(&mut self, text: &str, width: u16) {
        if self.row >= self.skip + self.height {
            return;
        }
        if width > self.cols {
            self.put(self.col, Cell::new(">", 1));
            self.col += 1;
        } else {
            self.put(self.col, Cell::new(text, width));
            for offset in 1..width {
                self.put(self.col + offset, Cell::new("", 0));
            }
            self.col += width;
        }
    }
}

pub(super) fn render_buffer(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = frame.dimensions();
    let height = usize::from(rows.saturating_sub(1));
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
        skip: editor
            .window(editor.active_window_id())
            .expect("active window")
            .top_screen_row(),
        logical_cursor: None,
        row: 0,
        col: 0,
    };
    let mut line = topline;
    while painter.row < painter.skip + height {
        let Some(text) = editor.buffer().line(line) else {
            break;
        };
        let text = text.strip_suffix('\n').unwrap_or(&text);
        painter.col = 0;
        draw_line(
            &mut painter,
            text,
            (cursor.0 == line).then_some(cursor.1),
            false,
        );
        painter.row += 1;
        line += 1;
    }
    while painter.row < painter.skip + height {
        let mut cell = Cell::new("~", 1);
        cell.style = Style::EndOfBuffer;
        painter.put(0, cell);
        painter.row += 1;
    }
}

fn draw_line(painter: &mut Painter, text: &str, cursor_byte: Option<usize>, stop_at_cursor: bool) {
    painter.col = 0;
    let mut logical_col = 0usize;
    for (byte, grapheme) in text.grapheme_indices(true) {
        if grapheme == "\t" {
            let spaces = 8 - logical_col % 8;
            for offset in 0..spaces {
                painter.prepare(1);
                if cursor_byte == Some(byte) && offset == 0 {
                    painter.cursor();
                    if stop_at_cursor {
                        return;
                    }
                }
                painter.paint(" ", 1);
                if painter.row >= painter.skip + painter.height {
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
            if cursor_byte == Some(byte) {
                painter.cursor();
                if stop_at_cursor {
                    return;
                }
            }
            painter.paint(&display, width);
            if painter.row >= painter.skip + painter.height {
                return;
            }
            logical_col += usize::from(width);
        }
    }
    if cursor_byte == Some(text.len()) {
        painter.prepare(1);
        painter.cursor();
    }
}

fn measure(text: &str, cols: u16, cursor: Option<usize>) -> (usize, usize) {
    let mut frame = Frame::new(0, 0);
    let mut painter = Painter {
        frame: &mut frame,
        cols,
        height: usize::MAX,
        skip: 0,
        row: 0,
        col: 0,
        logical_cursor: None,
    };
    draw_line(
        &mut painter,
        text.strip_suffix('\n').unwrap_or(text),
        cursor,
        cursor.is_some(),
    );
    (
        painter.row + 1,
        painter.logical_cursor.map_or(0, |(_, row)| row),
    )
}

pub fn ensure_cursor_visible(editor: &mut Editor) {
    let (cols, rows) = editor.dimensions();
    let height = usize::from(rows.saturating_sub(1));
    if cols == 0 || height == 0 {
        return;
    }
    let (line, byte) = editor.cursor();
    let window = editor
        .window(editor.active_window_id())
        .expect("active window");
    let (mut top, mut skip) = (window.topline(), window.top_screen_row());
    if line < top || line - top >= height {
        top = line;
        skip = 0;
    }
    let mut row = measure(
        &editor.buffer().line(line).expect("cursor line"),
        cols,
        Some(byte),
    )
    .1;
    for current in top..line {
        row += measure(
            &editor.buffer().line(current).expect("viewport line"),
            cols,
            None,
        )
        .0;
    }
    if row < skip {
        skip = row;
    }
    if row >= skip + height {
        while top < line && row >= height {
            row -= measure(
                &editor.buffer().line(top).expect("viewport line"),
                cols,
                None,
            )
            .0;
            top += 1;
            skip = 0;
        }
        if row >= height {
            skip = row - height + 1;
        }
    }
    editor.set_viewport(top, skip);
}
