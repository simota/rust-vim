mod index;
use crate::{Cell, Frame, Style};
use index::{Index, Point};
use rv_core::Line;
use rv_engine::{Editor, HighlightMap, SearchPreviewMatch};
use std::borrow::Cow;
use unicode_width::UnicodeWidthStr;

struct Painter<'a> {
    frame: &'a mut Frame,
    cols: u16,
    height: usize,
    skip: usize,
    logical_cursor: Option<(u16, usize)>,
    row: usize,
    col: u16,
    style: Style,
}
#[derive(Clone, Copy)]
struct SearchPaint<'a> {
    matches: Option<&'a HighlightMap>,
    current: Option<&'a SearchPreviewMatch>,
    offset: usize,
}
impl SearchPaint<'_> {
    fn style(self, bytes: std::ops::Range<usize>) -> Style {
        if self.current_intersects(bytes.clone()) {
            Style::IncSearch
        } else if self
            .matches
            .is_some_and(|map| map.intersects(self.offset + bytes.start..self.offset + bytes.end))
        {
            Style::Search
        } else {
            Style::Normal
        }
    }
    fn current_intersects(self, bytes: std::ops::Range<usize>) -> bool {
        self.current.is_some_and(|current| {
            let start = self.offset + bytes.start;
            let end = self.offset + bytes.end;
            !current.range.is_empty() && start < current.range.end && current.range.start < end
        })
    }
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
    fn put(&mut self, col: u16, mut cell: Cell) {
        if self.style != Style::Normal {
            cell.style = self.style;
        }
        if self.row >= self.skip && self.row - self.skip < self.height {
            self.frame
                .set_cell(col, (self.row - self.skip) as u16, cell);
        }
    }
    fn cursor(&mut self, base_style: Style) {
        self.logical_cursor = Some((self.col, self.row));
        if self.row >= self.skip && self.row - self.skip < self.height {
            self.frame
                .set_cursor(Some((self.col, (self.row - self.skip) as u16)));
            self.frame.set_cursor_base_style(base_style);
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
    render_buffer_with(editor, frame, None);
}
fn render_buffer_with(editor: &Editor, frame: &mut Frame, mut index: Option<&mut Index>) {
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
        style: Style::Normal,
    };
    let mut line = topline;
    let highlights = editor.search_highlights();
    let preview = editor.search_preview();
    while painter.row < painter.skip + height {
        let Some(text) = editor.buffer().line_content(line) else {
            break;
        };
        let start = index.as_deref_mut().map_or_else(Point::default, |index| {
            index.start(
                editor.buffer(),
                line,
                painter.skip.saturating_sub(painter.row),
            )
        });
        let selection = editor
            .visual_selection()
            .and_then(|(anchor, cursor, kind)| {
                let cursor = preview
                    .and_then(|preview| editor.buffer().byte_to_pos(preview.range.start))
                    .unwrap_or(cursor);
                let (first, last) = if (anchor.line, anchor.byte) <= (cursor.line, cursor.byte) {
                    (anchor, cursor)
                } else {
                    (cursor, anchor)
                };
                if line < first.line || line > last.line {
                    return None;
                }
                let full = kind == rv_engine::VisualKind::Line;
                Some((
                    if full || line > first.line {
                        0
                    } else {
                        first.byte
                    },
                    if full || line < last.line {
                        usize::MAX
                    } else {
                        last.byte
                    },
                    full,
                ))
            });
        draw_line_from(
            &mut painter,
            text,
            (cursor.0 == line).then_some(cursor.1),
            false,
            start,
            selection,
            (highlights.is_some() || preview.is_some()).then(|| SearchPaint {
                matches: highlights,
                current: preview.filter(|_| editor.visual_selection().is_none()),
                offset: editor
                    .buffer()
                    .pos_to_byte(rv_core::Pos { line, byte: 0 })
                    .expect("painted line"),
            }),
        );
        painter.style = Style::Normal;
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

fn draw_line(
    painter: &mut Painter,
    text: Line<'_>,
    cursor_byte: Option<usize>,
    stop_at_cursor: bool,
) {
    draw_line_from(
        painter,
        text,
        cursor_byte,
        stop_at_cursor,
        Point::default(),
        None,
        None,
    );
}
fn draw_line_from(
    painter: &mut Painter,
    text: Line<'_>,
    cursor_byte: Option<usize>,
    stop_at_cursor: bool,
    start: Point,
    selection: Option<(usize, usize, bool)>,
    highlights: Option<SearchPaint<'_>>,
) {
    let cursor_byte = cursor_byte.map(|byte| text.floor_boundary(byte));
    painter.row += start.row;
    painter.col = start.col;
    let mut logical_col = start.logical_col;
    for (byte, grapheme) in text
        .graphemes_from(start.byte)
        .expect("checkpoint boundary")
    {
        let base_style = highlights.map_or(Style::Normal, |paint| {
            paint.style(byte..byte + grapheme.len())
        });
        painter.style = if selection
            .is_some_and(|(first, last, _)| first < byte + grapheme.len() && byte <= last)
        {
            Style::Visual
        } else if highlights
            .is_some_and(|paint| paint.current_intersects(byte..byte + grapheme.len()))
        {
            Style::IncSearch
        } else if highlights.is_some_and(|paint| {
            paint.matches.is_some_and(|map| {
                map.intersects(paint.offset + byte..paint.offset + byte + grapheme.len())
            })
        }) {
            Style::Search
        } else {
            Style::Normal
        };
        if grapheme == "\t" {
            let spaces = 8 - logical_col % 8;
            for offset in 0..spaces {
                painter.prepare(1);
                if cursor_byte == Some(byte) && offset == 0 {
                    painter.cursor(base_style);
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
            let display = display(grapheme, text.raw_byte_at(byte));
            let width = display.width().max(1) as u16;
            painter.prepare(width);
            if cursor_byte == Some(byte) {
                painter.cursor(base_style);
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
    if cursor_byte == Some(text.len_bytes()) {
        painter.prepare(1);
        painter.cursor(highlights.map_or(Style::Normal, |paint| {
            paint.style(text.len_bytes()..text.len_bytes() + 1)
        }));
    }
    if painter.row >= painter.skip + painter.height {
        return;
    }
    if let Some((first, last, full)) = selection
        && first <= text.len_bytes()
        && text.len_bytes() <= last
    {
        painter.style = Style::Visual;
        if full {
            while painter.col < painter.cols {
                painter.paint(" ", 1);
            }
        } else {
            painter.prepare(1);
            painter.paint(" ", 1);
        }
    } else if highlights.is_some_and(|paint| {
        paint.current_intersects(text.len_bytes()..text.len_bytes() + 1)
            || paint
                .matches
                .is_some_and(|map| map.contains(paint.offset + text.len_bytes()))
    }) {
        painter.style = if highlights
            .is_some_and(|paint| paint.current_intersects(text.len_bytes()..text.len_bytes() + 1))
        {
            Style::IncSearch
        } else {
            Style::Search
        };
        painter.prepare(1);
        painter.paint(" ", 1);
    }
}

fn display(grapheme: Cow<'_, str>, raw: Option<u8>) -> Cow<'_, str> {
    let first = grapheme.chars().next().expect("grapheme");
    if let Some(byte) = raw {
        Cow::Owned(format!("<{byte:02x}>{}", &grapheme[first.len_utf8()..]))
    } else if first.is_ascii_control() {
        if first == '\u{7f}' {
            Cow::Borrowed("^?")
        } else {
            Cow::Owned(format!("^{}", char::from(first as u8 + 64)))
        }
    } else if first.is_control() {
        Cow::Owned(format!("<{:02x}>", first as u32))
    } else if grapheme.width() == 0 {
        Cow::Owned(format!(" {grapheme}"))
    } else {
        grapheme
    }
}

fn measure(text: Line<'_>, cols: u16, cursor: Option<usize>) -> (usize, usize) {
    let mut frame = Frame::new(0, 0);
    let mut painter = Painter {
        frame: &mut frame,
        cols,
        height: usize::MAX,
        skip: 0,
        row: 0,
        col: 0,
        style: Style::Normal,
        logical_cursor: None,
    };
    draw_line(&mut painter, text, cursor, cursor.is_some());
    (
        painter.row + 1,
        painter.logical_cursor.map_or(0, |(_, row)| row),
    )
}

pub fn ensure_cursor_visible(editor: &mut Editor) {
    ensure_with(editor, |editor, line, cursor| {
        measure(
            editor.buffer().line_content(line).expect("layout line"),
            editor.dimensions().0,
            cursor,
        )
    });
}
fn ensure_with(
    editor: &mut Editor,
    mut measure: impl FnMut(&Editor, usize, Option<usize>) -> (usize, usize),
) {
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
    let mut row = measure(editor, line, Some(byte)).1;
    for current in top..line {
        row += measure(editor, current, None).0;
    }
    if row < skip {
        skip = row;
    }
    if row >= skip + height {
        while top < line && row >= height {
            row -= measure(editor, top, None).0;
            top += 1;
            skip = 0;
        }
        if row >= height {
            skip = row - height + 1;
        }
    }
    editor.set_viewport(top, skip);
}

/// 同一セッションの表示位置索引。Frameの複製には含めない。
#[derive(Default)]
pub struct Renderer {
    index: Index,
}
impl Renderer {
    pub fn prepare(&mut self, editor: &mut Editor) {
        self.index.sync(editor.buffer(), editor.dimensions().0);
        ensure_with(editor, |editor, line, cursor| {
            self.index.measure(editor.buffer(), line, cursor)
        });
    }
    pub fn render(&mut self, editor: &Editor, frame: &mut Frame) {
        self.index.sync(editor.buffer(), editor.dimensions().0);
        let (cols, rows) = editor.dimensions();
        *frame = Frame::new(cols, rows);
        render_buffer_with(editor, frame, Some(&mut self.index));
        super::render_status(editor, frame);
    }
}
