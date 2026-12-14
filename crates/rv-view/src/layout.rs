mod acknowledgement;
mod file_tree;
mod guide;
mod index;
mod intro;
mod message;
mod range_question;
mod ruler;
mod screen_cache;
mod status_menu;
use crate::{Cell, Frame, Style};
use index::{Index, Point};
pub(super) use ruler::render_ruler;
use rv_core::Line;
use rv_engine::{Editor, HighlightMap, SearchPreviewMatch};
use std::{borrow::Cow, num::NonZeroUsize, ops::Range};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

struct Painter<'a> {
    frame: &'a mut Frame,
    metrics: rv_engine::TextMetrics,
    left: u16,
    line_start: usize,
    height: usize,
    skip: usize,
    visible_from: usize,
    column_clip: Option<(usize, usize)>,
    logical_cursor: Option<(u16, usize)>,
    virtual_cursor_column: Option<usize>,
    native_row: usize,
    tab_end: bool,
    row: usize,
    col: u16,
    style: Style,
    wraps: Option<&'a mut [bool]>,
    syntax_glyph: Option<Range<usize>>,
    syntax_line: Option<Range<usize>>,
    track_syntax: bool,
}
#[derive(Clone, Copy)]
struct LinePaint<'a> {
    matches: Option<&'a HighlightMap>,
    current: Option<&'a SearchPreviewMatch>,
    offset: usize,
    line: usize,
    base_style: Style,
    syntax: Option<&'a rv_core::Highlights>,
    diagnostics: Option<&'a [rv_engine::DiagnosticSpan]>,
}
impl LinePaint<'_> {
    fn style(self, bytes: std::ops::Range<usize>, text: bool) -> Style {
        if self.current_intersects(bytes.clone()) {
            Style::IncSearch
        } else if self
            .matches
            .is_some_and(|map| map.intersects(self.offset + bytes.start..self.offset + bytes.end))
        {
            Style::Search
        } else if let Some(severity) = self
            .diagnostics
            .filter(|_| text)
            .and_then(|spans| rv_engine::diagnostic_at(spans, self.line, bytes.clone()))
        {
            Style::Diagnostic(severity)
        } else if self.base_style != Style::Normal || !text {
            self.base_style
        } else {
            self.syntax
                .and_then(|spans| {
                    spans.intersecting(self.offset + bytes.start..self.offset + bytes.end)
                })
                .map_or(Style::Normal, Style::Syntax)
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
    fn columns(&self) -> u16 {
        self.metrics.columns_on_row(self.row - self.line_start)
    }
    fn gutter(&self, row: usize) -> u16 {
        if row != 0 && self.metrics.continuation_columns != 0 {
            0
        } else {
            self.left
        }
    }
    fn prepare(&mut self, width: u16) {
        if self.col == self.columns() {
            self.wrap();
        }
        if width > self.columns() - self.col
            && width <= self.metrics.columns_on_row(self.row - self.line_start + 1)
        {
            self.put_wrap_marker(self.col);
            self.wrap();
        }
    }
    fn wrap(&mut self) {
        if self.row >= self.visible_from {
            let row = self.row - self.skip;
            if let Some(wrapped) = self.frame.wrapped_rows.get_mut(row) {
                *wrapped = true;
            }
            if let Some(wrapped) = self.wraps.as_mut().and_then(|wraps| wraps.get_mut(row)) {
                *wrapped = true;
            }
        }
        self.row += 1;
        self.col = 0;
    }
    fn paint_tab(&mut self, width: usize) {
        let end = usize::from(self.col).saturating_add(width) - 1;
        let cols = usize::from(self.columns());
        let (end_row, end_col) = if end < cols {
            (self.row, end as u16 + 1)
        } else {
            let next = usize::from(self.metrics.columns_on_row(1));
            (
                self.row.saturating_add(1 + (end - cols) / next),
                ((end - cols) % next + 1) as u16,
            )
        };
        let start_row = self.row;
        let start_col = self.col;
        let visible = self.height.min(usize::from(self.frame.dimensions().1));
        let first = start_row.max(self.visible_from);
        let limit = end_row
            .saturating_add(1)
            .min(self.skip.saturating_add(visible));
        for row in first..limit {
            self.row = row;
            let from = if row == start_row { start_col } else { 0 };
            let to = if row == end_row {
                end_col
            } else {
                self.columns()
            };
            for col in from..to {
                self.put(col, " ", 1, None);
            }
            if row < end_row {
                self.wrap();
            }
        }
        self.row = end_row;
        self.col = end_col;
    }

    /// Paint one cell with the painter's style, as `Cell::new(text, width)`
    /// with `native` as its native code point.
    fn put(&mut self, col: u16, text: &str, width: u16, native: Option<u32>) {
        if self.row >= self.visible_from && self.row - self.skip < self.height {
            let x = col + self.gutter(self.row - self.line_start);
            // The first visible row retains its number gutter even when it
            // starts at a wrap that otherwise uses the entire screen width.
            if self.row != self.visible_from || x >= self.left {
                let y = (self.row - self.skip) as u16;
                self.frame
                    .set_cell_parts(x, y, text, width, native, self.style);
                if let Some(bytes) = &self.syntax_glyph {
                    if let Some(line) = self.syntax_line.as_mut() {
                        line.end = bytes.end;
                    } else {
                        self.syntax_line = Some(bytes.clone());
                    }
                }
            }
        }
    }
    /// The `>` that stands for a wide character moved to the next row, in
    /// Vim's NonText color (the same as the `~` filler) so it is not mistaken
    /// for text. A line highlight such as 'cursorline' keeps running through it.
    fn put_wrap_marker(&mut self, col: u16) {
        let style = self.style;
        if style == Style::Normal {
            self.style = Style::EndOfBuffer;
        }
        self.put(col, ">", 1, None);
        self.style = style;
    }
    fn cursor(&mut self, col: u16, row: usize, line_row: usize, base_style: Style) {
        self.logical_cursor = Some((col, row));
        // The previous line can occupy more painted rows than native cursor rows.
        let first_visible_line_row = self.visible_from.saturating_sub(self.line_start);
        if line_row >= first_visible_line_row && row >= self.skip && row - self.skip < self.height {
            let x = col + self.gutter(line_row);
            self.frame.set_cursor(Some((x, (row - self.skip) as u16)));
            self.frame.set_cursor_base_style(base_style);
        }
    }
    fn paint(&mut self, text: &str, width: u16) {
        self.paint_value(text, width, None);
    }
    fn paint_value(&mut self, text: &str, width: u16, native: Option<u32>) {
        if self.row >= self.skip + self.height {
            return;
        }
        if width > self.columns() {
            self.put_wrap_marker(self.col);
            self.col += 1;
        } else {
            // A measuring painter keeps no cells; skip building them.
            if !self.frame.is_empty() || self.syntax_glyph.is_some() {
                self.put(self.col, text, width, native);
                for offset in 1..width {
                    self.put(self.col + offset, "", 0, None);
                }
            }
            self.col += width;
        }
    }
}

fn tab_end(editor: &Editor) -> bool {
    editor.command_line().is_none() && mode_tab_end(editor)
}

fn mode_tab_end(editor: &Editor) -> bool {
    match editor.mode() {
        rv_engine::Mode::Normal => true,
        rv_engine::Mode::Insert => false,
        rv_engine::Mode::Visual { anchor, .. } => {
            editor.presentation_cursor() > (anchor.line, anchor.byte)
        }
    }
}

fn uses_classic_layout(editor: &Editor) -> bool {
    editor.file_tree_width() == 0
        && editor.tab_line_rows() == 0
        && matches!(editor.layout(), rv_engine::Layout::Leaf(_))
}

pub(super) fn render_buffer(editor: &Editor, frame: &mut Frame) {
    if uses_classic_layout(editor) {
        render_buffer_with(editor, frame, None);
        return;
    }
    for area in editor.window_areas() {
        let window = editor.window(area.window).expect("layout window");
        let (columns, _) = frame.dimensions();
        let mut pane = Frame::new(area.cols, area.rows);
        pane.track_syntax_viewports(frame.collect_syntax_viewports);
        render_buffer_at(
            editor,
            &mut pane,
            None,
            (window.topline(), window.top_screen_row()),
            None,
            None,
            Some(area),
        );
        frame.syntax_viewports.append(&mut pane.syntax_viewports);
        for row in 0..area.rows {
            for col in 0..area.cols {
                if let Some(cell) = pane.cell(col, row) {
                    frame.set_cell(area.col + col, area.row + row, cell.clone());
                }
            }
            if area.col + area.cols < columns {
                frame.set_cell(area.col + area.cols, area.row + row, separator_cell());
            }
        }
        if let Some(row) = area.status_row {
            render_pane_status(editor, frame, area, row);
            if editor.ruler_enabled() {
                render_pane_ruler(
                    editor,
                    frame,
                    area,
                    row,
                    pane.ruler_viewport.clone(),
                    pane.ruler_virtual_column,
                );
            }
        }
        if area.window == editor.active_window_id() {
            frame.set_cursor(
                pane.cursor()
                    .map(|(col, row)| (area.col + col, area.row + row)),
            );
            frame.set_cursor_base_style(pane.cursor_base_style);
            frame.ruler_viewport = pane.ruler_viewport;
            frame.ruler_virtual_column = pane.ruler_virtual_column;
        }
    }
    file_tree::paint(editor, frame);
    if editor.tab_line_rows() != 0 {
        render_tab_line(editor, frame);
    }
}

fn render_tab_line(editor: &Editor, frame: &mut Frame) {
    let (columns, _) = frame.dimensions();
    if columns == 0 {
        return;
    }
    let multiple = editor.tab_count() > 1;
    let limit = columns - u16::from(multiple);
    let mut column = 0u16;
    for index in 0..editor.tab_count() {
        let (name, windows, modified) = editor.tab_label(index).expect("tab label");
        let mut label = String::from(" ");
        if windows > 1 {
            label.push_str(&windows.to_string());
        }
        if modified {
            label.push('+');
        }
        if windows > 1 || modified {
            label.push(' ');
        }
        let formatted = rv_engine::format_native_message(name.as_encoded_bytes(), false);
        label.push_str(formatted.display());
        label.push(' ');
        let style = if index == editor.active_tab_index() {
            Style::TabLineSel
        } else {
            Style::TabLine
        };
        // The window count stands out like Vim's Title within the label.
        let count_end = if windows > 1 {
            1 + windows.to_string().len()
        } else {
            0
        };
        for (byte, glyph) in label.grapheme_indices(true) {
            let width = editor.ambiwidth().width(glyph) as u16;
            if width == 0 || column.saturating_add(width) > limit {
                break;
            }
            let mut cell = Cell::new(glyph, width);
            cell.style = if (1..count_end).contains(&byte) {
                Style::Title
            } else {
                style
            };
            super::put_history_cell(frame, column, 0, cell);
            column += width;
        }
    }
    for fill in column..columns {
        frame.set_cell(
            fill,
            0,
            Cell {
                style: Style::TabLineFill,
                ..Cell::default()
            },
        );
    }
    if multiple {
        let mut close = Cell::new("X", 1);
        close.style = Style::TabLine;
        frame.set_cell(limit, 0, close);
    }
}

fn render_pane_status(editor: &Editor, frame: &mut Frame, area: rv_engine::WindowArea, row: u16) {
    let (name, modified, readonly) = editor.window_status(area.window).expect("layout status");
    let style = if area.window == editor.active_window_id() {
        Style::StatusLine
    } else {
        Style::StatusLineNC
    };
    let mut column = area.col;
    let right = area.col + area.cols;
    // With 'ruler' the name stops before the ruler; Vim truncates it on the
    // left with '<' so that the end of the path stays readable.
    let name_end = if editor.ruler_enabled() {
        area.col + pane_ruler_column(area.cols).saturating_sub(1)
    } else {
        right
    };

    let ambiwidth = editor.ambiwidth();
    if editor.guide_enabled() && style == Style::StatusLine {
        let message = rv_engine::format_native_message(name.as_encoded_bytes(), false);
        guide::paint(editor, frame, row, column..name_end, message.display());
        column = name_end;
    } else {
        let mut bytes = name.into_encoded_bytes();
        if modified || readonly {
            bytes.push(b' ');
        }
        if modified {
            bytes.extend(b"[+]");
        }
        if readonly {
            bytes.extend(b"[RO]");
        }
        let message = rv_engine::format_native_message(&bytes, false);
        let mut text = message.display();
        if ambiwidth.width(text) > usize::from(name_end - area.col) && name_end > area.col {
            let mut cell = Cell::new("<", 1);
            cell.style = style;
            frame.set_cell(column, row, cell);
            column += 1;
            while ambiwidth.width(text) > usize::from(name_end - column) {
                let Some(glyph) = text.graphemes(true).next() else {
                    break;
                };
                text = &text[glyph.len()..];
            }
        }
        for glyph in text.graphemes(true) {
            let width = ambiwidth.width(glyph) as u16;
            if width == 0 || column.saturating_add(width) > name_end {
                break;
            }
            let mut cell = Cell::new(glyph, width);
            cell.style = style;
            super::put_history_cell(frame, column, row, cell);
            column += width;
        }
    }
    for column in column..right {
        frame.set_cell(
            column,
            row,
            Cell {
                style,
                ..Cell::default()
            },
        );
    }
    if right < frame.dimensions().0 {
        let cell = if editor.window_status_connects_right(area.window) {
            Cell {
                style,
                ..Cell::default()
            }
        } else {
            separator_cell()
        };
        frame.set_cell(right, row, cell);
    }
}

fn separator_cell() -> Cell {
    let mut cell = Cell::new("|", 1);
    cell.style = Style::VertSplit;
    cell
}

/// Column of the ruler inside a window's status line, as Vim computes
/// `this_ru_col`: 18 columns from the right edge, but never left of the middle.
fn pane_ruler_column(width: u16) -> u16 {
    width.saturating_sub(18).max(width.div_ceil(2))
}

fn render_pane_ruler(
    editor: &Editor,
    frame: &mut Frame,
    area: rv_engine::WindowArea,
    row: u16,
    viewport: Option<std::ops::Range<usize>>,
    drawn_column: Option<usize>,
) {
    let Some(viewport) = viewport else {
        return;
    };
    let Some(window) = editor.window(area.window) else {
        return;
    };
    let active = area.window == editor.active_window_id();
    // The virtual column as painted in this pane, which counts the padding
    // before a wide character wrapped at the pane's own edge.
    let columns = if active {
        let drawn = drawn_column.filter(|_| editor.command_line().is_none());
        editor.ruler_cursor_columns(drawn, mode_tab_end(editor))
    } else {
        editor.window_ruler_columns(area.window, drawn_column, area.cols)
    };
    let Some((column, display)) = columns else {
        return;
    };
    let buffer = if active {
        editor.presentation_buffer()
    } else {
        let Some(buffer) = editor.buffer_by_id(window.buffer_id()) else {
            return;
        };
        buffer
    };
    let line = if buffer.is_empty_buffer() {
        0
    } else if active {
        editor.presentation_cursor().0 + 1
    } else {
        window.cursor().line + 1
    };
    let start = pane_ruler_column(area.cols);
    let width = usize::from(area.cols - start);
    let text = ruler::ruler_text(line, column, display, viewport, buffer.line_count(), width);
    let style = if active {
        Style::StatusLine
    } else {
        Style::StatusLineNC
    };
    for (offset, ch) in text.chars().take(width).enumerate() {
        let mut cell = Cell::new(ch.to_string(), 1);
        cell.style = style;
        frame.set_cell(area.col + start + offset as u16, row, cell);
    }
}
pub(super) fn render_startup_body(editor: &Editor, frame: &mut Frame, wraps: &mut [bool]) {
    render_startup_body_at(editor, frame, wraps, editor.presentation_viewport());
}
pub(super) fn render_startup_body_at(
    editor: &Editor,
    frame: &mut Frame,
    wraps: &mut [bool],
    viewport: (usize, usize),
) {
    frame.startup_viewport = Some(viewport);
    render_buffer_at(editor, frame, None, viewport, None, Some(wraps), None);
}

pub(super) fn startup_edit_fits_viewport(editor: &Editor, viewport: (usize, usize)) -> bool {
    let Some(snapshot) = editor.startup_edit_snapshot() else {
        return false;
    };
    let loaded = rv_core::Buffer::from_snapshot(snapshot.clone());
    let height = usize::from(
        editor
            .dimensions()
            .1
            .saturating_sub(1 + editor.status_line_rows()),
    );
    let mut remaining = height.saturating_add(viewport.1);
    if loaded.line_count().saturating_sub(viewport.0) > remaining {
        return false;
    }
    for line in viewport.0..loaded.line_count() {
        let text = loaded.line_content(line).expect("loaded line");
        let occupied = measure_line(text, editor.presentation_text_metrics(), None, false)
            .0
            .max(1);
        let Some(rest) = remaining.checked_sub(occupied) else {
            return false;
        };
        remaining = rest;
    }
    true
}
pub(super) fn startup_rows_revealed(editor: &Editor) -> u16 {
    let (top, skip) = editor.presentation_viewport();
    let Some((_, byte)) = editor
        .startup_cursor_before_substitution()
        .filter(|&(line, _)| line == top)
    else {
        return 0;
    };
    let Some(text) = editor.presentation_buffer().line_content(top) else {
        return 0;
    };
    let height = editor
        .dimensions()
        .1
        .saturating_sub(1 + editor.status_line_rows());
    let (_, row) = measure(
        text,
        editor.presentation_text_metrics(),
        Some(byte),
        tab_end(editor),
    );
    let revealed = (row + 1)
        .saturating_sub(usize::from(height))
        .saturating_sub(skip);
    u16::try_from(revealed)
        .ok()
        .filter(|&n| n < height)
        .unwrap_or(0)
}
fn render_buffer_with(editor: &Editor, frame: &mut Frame, index: Option<&mut Index>) {
    render_buffer_at(
        editor,
        frame,
        index,
        editor.presentation_viewport(),
        None,
        None,
        None,
    );
}
fn render_buffer_at(
    editor: &Editor,
    frame: &mut Frame,
    mut index: Option<&mut Index>,
    viewport: (usize, usize),
    skip_columns: Option<usize>,
    wraps: Option<&mut [bool]>,
    pane: Option<rv_engine::WindowArea>,
) {
    let (cols, rows) = frame.dimensions();
    if cols == 0 {
        return;
    }
    let status_rows = if pane.is_some() {
        0
    } else {
        editor.status_line_rows()
    };
    let height = usize::from(pane.map_or(rows.saturating_sub(1 + status_rows), |area| area.rows));
    if status_rows != 0 {
        render_status_line(editor, frame, height as u16);
    }
    if height == 0 {
        return;
    }
    let active = pane.is_none_or(|area| area.window == editor.active_window_id());
    let window = pane.map(|area| editor.window(area.window).expect("layout window"));
    let buffer = if active {
        editor.presentation_buffer()
    } else {
        editor
            .buffer_by_id(window.expect("inactive window").buffer_id())
            .expect("window buffer")
    };
    let (metrics, left) = if let Some(area) = pane {
        editor
            .window_text_metrics(area.window, cols)
            .expect("layout metrics")
    } else {
        (
            editor.presentation_text_metrics(),
            editor.presentation_number_gutter_width(),
        )
    };
    let cursor = if active {
        editor.presentation_cursor()
    } else {
        let cursor = window.expect("inactive window").cursor();
        (cursor.line, cursor.byte)
    };
    let window_id = pane.map_or(editor.active_window_id(), |area| area.window);
    let cursorline = editor.window_cursorline_enabled(window_id);
    let syntax = editor.syntax_highlights(
        editor.window(window_id).expect("layout window").buffer_id(),
        buffer,
    );
    let diagnostics = editor.diagnostic_spans(
        editor.window(window_id).expect("layout window").buffer_id(),
        buffer,
    );
    // Every window with a status line shows its own ruler, as in Vim.
    // The selected entry of the quickfix window stands out like Vim's QuickFixLine.
    let quickfix_line = editor
        .is_quickfix_buffer(editor.window(window_id).expect("layout window").buffer_id())
        .then(|| editor.quickfix_index().checked_sub(1))
        .flatten();
    let has_ruler =
        editor.ruler_enabled() && (active || pane.is_some_and(|area| area.status_row.is_some()));
    if left >= cols {
        render_number_label(
            frame,
            left,
            0,
            viewport.0,
            false,
            cursorline && cursor.0 == viewport.0,
        );
        frame.set_cursor(Some((cols - 1, height as u16 - 1)));
        frame.ruler_viewport = has_ruler.then_some(viewport.0..viewport.0 + 1);
        if status_rows != 0 {
            render_ruler(editor, frame, true);
        }
        return;
    }
    let cols = cols - left;
    let (topline, top_screen_row) = viewport;
    let startup_highlights = wraps.as_ref().and_then(|_| {
        editor.startup_substitute_highlights(topline..topline.saturating_add(height))
    });
    let physical_skip = if skip_columns.is_some() {
        0
    } else {
        top_screen_row
    };
    let mut painter = Painter {
        frame,
        metrics,
        left,
        line_start: 0,
        height,
        skip: physical_skip,
        visible_from: physical_skip,
        column_clip: skip_columns.map(|columns| (columns, top_screen_row)),
        logical_cursor: None,
        virtual_cursor_column: None,
        native_row: 0,
        tab_end: !active || tab_end(editor),
        row: 0,
        col: 0,
        style: Style::Normal,
        wraps,
        syntax_glyph: None,
        syntax_line: None,
        track_syntax: false,
    };
    let mut line = topline;
    let mut visible_end = topline;
    let syntax_buffer = editor.window(window_id).expect("layout window").buffer_id();
    let track_syntax = painter.frame.collect_syntax_viewports
        && editor
            .buffer_by_id(syntax_buffer)
            .is_some_and(|actual| std::ptr::eq(actual, buffer));
    let highlights = startup_highlights
        .as_ref()
        .or_else(|| active.then(|| editor.search_highlights()).flatten());
    let preview = active.then(|| editor.search_preview()).flatten();
    while painter.row < painter.skip + height {
        let Some(text) = buffer.line_content(line) else {
            break;
        };
        let first_row = painter.row;
        // Vim's skipcol also clips later lines while the viewport starts
        // within a wrapped line.
        let clipped = if line == topline { 0 } else { physical_skip };
        painter.skip += clipped;
        painter.visible_from = painter.skip.max(first_row + clipped);
        let start = index.as_deref_mut().map_or_else(Point::default, |index| {
            if let Some(columns) = skip_columns {
                index.start_before_column(buffer, line, columns)
            } else {
                index.start(buffer, line, painter.visible_from.saturating_sub(first_row))
            }
        });
        if left > 0 {
            let row = (painter.visible_from - painter.skip) as u16;
            render_number_label(
                painter.frame,
                left,
                row,
                line,
                top_screen_row != 0,
                cursorline && cursor.0 == line,
            );
        }
        let selection = active
            .then(|| editor.visual_selection())
            .flatten()
            .and_then(|(anchor, cursor, kind)| {
                let cursor = preview
                    .and_then(|preview| {
                        editor
                            .presentation_buffer()
                            .byte_to_pos(preview.range.start)
                    })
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
        let native_origin = painter.native_row;
        painter.syntax_line = None;
        let base_style = if quickfix_line == Some(line) {
            Style::QuickFixLine
        } else if cursorline && cursor.0 == line {
            Style::CursorLine
        } else {
            Style::Normal
        };
        painter.track_syntax = track_syntax;
        draw_line_from(
            &mut painter,
            text,
            (cursor.0 == line).then_some(cursor.1),
            false,
            start,
            selection,
            (highlights.is_some()
                || preview.is_some()
                || base_style != Style::Normal
                || syntax.is_some()
                || diagnostics.is_some())
            .then(|| LinePaint {
                matches: highlights,
                current: preview.filter(|_| editor.visual_selection().is_none()),
                base_style,
                syntax,
                diagnostics,
                line,
                offset: buffer
                    .pos_to_byte(rv_core::Pos { line, byte: 0 })
                    .expect("painted line"),
            }),
        );
        painter.syntax_glyph = None;
        if skip_columns.is_some() {
            painter.native_row = painter.row + 1;
        }
        if clipped != 0 {
            painter.row = painter.row.max(painter.visible_from) - clipped;
            painter.native_row = painter
                .native_row
                .saturating_sub(clipped)
                .max(native_origin + 1);
        }
        painter.skip -= clipped;
        painter.visible_from = painter.skip;
        if line != topline && painter.row >= painter.skip + height {
            let first_row = first_row.saturating_sub(painter.skip);
            if painter.wraps.is_some() {
                painter.frame.overflow_rows = first_row as u16..height as u16;
            }
            let overflow_column = if editor.cpoptions_contains(b'n') {
                0
            } else {
                painter.left
            };
            for row in first_row..height {
                for col in 0..cols + left {
                    painter.frame.set_cell(col, row as u16, Cell::new(" ", 1));
                }
                painter
                    .frame
                    .set_cell(overflow_column, row as u16, Cell::new("@", 1));
            }
        } else {
            visible_end = line + 1;
            if let Some(bytes) = painter.syntax_line.take() {
                let offset = buffer
                    .pos_to_byte(rv_core::Pos { line, byte: 0 })
                    .expect("painted line");
                painter
                    .frame
                    .syntax_viewports
                    .push((syntax_buffer, offset + bytes.start..offset + bytes.end));
            }
        }
        painter.style = Style::Normal;
        painter.row += 1;
        line += 1;
    }
    while painter.row < painter.skip + height {
        if active && editor.unreported_move_is_visible() && cursor.0 == line {
            let text = editor
                .buffer()
                .line_content(line)
                .expect("unreported move cursor");
            if let (_, Some((column, offset))) =
                measure_line(text, metrics, Some(cursor.1), tab_end(editor))
            {
                painter.cursor(column, painter.row + offset, offset, Style::EndOfBuffer);
            }
        }
        let mut cell = Cell::new("~", 1);
        cell.style = Style::EndOfBuffer;
        if painter.row >= painter.skip {
            painter
                .frame
                .set_cell(0, (painter.row - painter.skip) as u16, cell);
        }
        painter.row += 1;
        line += 1;
    }
    if has_ruler {
        painter.frame.ruler_viewport = Some(topline..visible_end);
        painter.frame.ruler_virtual_column = painter.virtual_cursor_column;
    }
    if status_rows != 0 {
        render_ruler(editor, frame, true);
    }
}

fn render_number_label(
    frame: &mut Frame,
    left: u16,
    row: u16,
    line: usize,
    hidden_top: bool,
    current: bool,
) {
    let number = (line + 1).to_string();
    let padding = usize::from(left).saturating_sub(number.len() + 1);
    let pad = if hidden_top { '-' } else { ' ' };
    let cells = std::iter::repeat_n(pad, padding)
        .chain(number.chars())
        .chain(std::iter::once(' '));
    let style = if current {
        Style::CursorLineNumber
    } else {
        Style::LineNumber
    };
    for (col, ch) in cells.take(usize::from(frame.dimensions().0)).enumerate() {
        let mut cell = Cell::new(ch.to_string(), 1);
        cell.style = style;
        frame.set_cell(col as u16, row, cell);
    }
}

/// Paint the normal status row, including its ruler, over any retained menu.
pub fn render_status_row(editor: &Editor, frame: &mut Frame) {
    let (_, rows) = frame.dimensions();
    if editor.status_line_rows() != 0 && rows >= 2 {
        render_status_line(editor, frame, rows - 2);
        render_ruler(editor, frame, true);
    }
}

fn render_status_line(editor: &Editor, frame: &mut Frame, row: u16) {
    let mut name = editor.status_line_file_name().into_encoded_bytes();
    let columns = frame.dimensions().0;
    let name_columns = if editor.ruler_enabled() {
        editor.ruler_column().min(columns)
    } else {
        columns
    };
    for col in 0..columns {
        frame.set_cell(
            col,
            row,
            Cell {
                style: Style::StatusLine,
                ..Cell::default()
            },
        );
    }
    if editor.guide_enabled() {
        let message = rv_engine::format_native_message(&name, false);
        guide::paint(editor, frame, row, 0..name_columns, message.display());
        return;
    }
    let modified = editor.is_modified();
    let readonly = editor.readonly();
    if modified || readonly {
        name.push(b' ');
    }
    if modified {
        name.extend(b"[+]");
    }
    if readonly {
        name.extend(b"[RO]");
    }
    let message = rv_engine::format_native_message(&name, false);
    let mut text = message.display();
    let ambiwidth = editor.ambiwidth();
    let mut width = ambiwidth.width(text);
    let mut column = 0;
    for glyph in text.graphemes(true) {
        if width < usize::from(name_columns.saturating_sub(1)) {
            break;
        }
        width = width.saturating_sub(ambiwidth.width(glyph));
        text = &text[glyph.len()..];
        column = 1;
    }
    if column != 0 {
        let mut cell = Cell::new("<", 1);
        cell.style = Style::StatusLine;
        frame.set_cell(0, row, cell);
    }
    for glyph in text.graphemes(true) {
        let width = ambiwidth.width(glyph) as u16;
        if column + width > name_columns || column >= name_columns {
            break;
        }
        let mut cell = Cell::new(glyph, width);
        cell.style = Style::StatusLine;
        super::put_history_cell(frame, column, row, cell);
        column += width;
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
    highlights: Option<LinePaint<'_>>,
) {
    let cursor_byte = cursor_byte.map(|byte| text.display_boundary(byte));
    let clip = painter.column_clip;
    painter.line_start = painter.row;
    if clip.is_some() {
        painter.col = 0;
    } else {
        painter.row += start.row;
        painter.col = start.col;
    }
    let skipped_rows = clip.map_or(0, |(_, rows)| rows);
    let mut logical_col = start.logical_col;
    let native_origin = painter.native_row;
    let mut native_col = start.native_col;
    for (byte, grapheme) in text
        .graphemes_from(start.byte)
        .expect("checkpoint boundary")
    {
        painter.syntax_glyph = painter.track_syntax.then(|| byte..byte + grapheme.len());
        let base_style = highlights.map_or(Style::Normal, |paint| {
            paint.style(byte..byte + grapheme.len(), true)
        });
        painter.style = if selection
            .is_some_and(|(first, last, _)| first < byte + grapheme.len() && byte <= last)
        {
            Style::Visual
        } else {
            base_style
        };
        let metrics = painter.metrics;
        // A lone printable ASCII byte without raw bytes is one cell with no
        // head padding, expansion or shaping; skip the general lookups.
        let ascii = !text.has_raw_bytes() && matches!(grapheme.as_bytes(), [b' '..=b'~']);
        let cells = if ascii {
            rv_engine::TextCells { width: 1, head: 0 }
        } else {
            metrics.cells(text, byte, &grapheme, native_col)
        };
        if cursor_byte == Some(byte) {
            let offset = if grapheme == "\t" && painter.tab_end {
                cells.width - 1
            } else {
                cells.head
            };
            let target = if cells.width == 0 {
                native_col.saturating_sub(1)
            } else {
                native_col + offset
            };
            painter.virtual_cursor_column = Some(target);
            let (row, col) = metrics.screen_position(target);
            if row >= skipped_rows {
                painter.cursor(col, native_origin + row - skipped_rows, row, base_style);
            }
            if stop_at_cursor {
                return;
            }
        }
        if cells.width == 0 {
            continue;
        }

        let native_start = native_col;
        native_col += if !ascii
            && !metrics.fits_on_screen_row(native_col + cells.head, cells.width)
            && !expansion(text, byte, &grapheme)
        {
            1
        } else {
            cells.total()
        };
        if let Some((columns, _)) = clip
            && native_start < columns
        {
            logical_col = native_col;
            if native_col > columns {
                painter.paint_tab(native_col - columns);
            }
            continue;
        }
        if painter.row < painter.skip + painter.height {
            if grapheme == "\t" {
                let spaces = metrics.tab_padding(logical_col);
                painter.paint_tab(spaces);
                logical_col += spaces;
            } else {
                let expanded = !ascii && expansion(text, byte, &grapheme);
                let (display, width) = if ascii {
                    (grapheme, 1)
                } else {
                    let display = display(text, byte, grapheme);
                    let width = metrics.ambiwidth.width(&display).max(1) as u16;
                    (display, width)
                };
                if expanded
                    && (text.raw_utf8_at(byte).is_some() || width > painter.columns() - painter.col)
                {
                    for character in display.graphemes(true) {
                        painter.prepare(1);
                        painter.paint(character, 1);
                    }
                    logical_col += usize::from(width);
                } else {
                    let head = usize::from(
                        width <= metrics.columns_on_row(painter.row - painter.line_start + 1)
                            && width > painter.columns() - painter.col
                            && painter.col != painter.columns(),
                    );
                    painter.prepare(width);
                    let native = text
                        .raw_utf8_at(byte)
                        .map(|(value, _)| value)
                        .filter(|&value| value > 0x10ffff);
                    painter.paint_value(&display, width, native);
                    logical_col += usize::from(width) + head;
                }
            }
        }
        if painter.row >= painter.skip + painter.height
            && cursor_byte.is_none_or(|cursor| cursor <= byte)
        {
            return;
        }
    }
    painter.syntax_glyph = None;
    painter.native_row = native_origin
        + painter
            .metrics
            .screen_position(native_col.saturating_sub(1))
            .0
        + 1;
    if cursor_byte == Some(text.len_bytes()) {
        painter.virtual_cursor_column = Some(native_col);
        let (row, col) = painter.metrics.screen_position(native_col);
        painter.cursor(
            col,
            native_origin + row.saturating_sub(skipped_rows),
            row,
            highlights.map_or(Style::Normal, |paint| {
                paint.style(text.len_bytes()..text.len_bytes() + 1, false)
            }),
        );
        painter.native_row = painter.native_row.max(native_origin + row + 1);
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
            while painter.col < painter.columns() {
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
    if let Some(style) = highlights
        .map(|paint| paint.base_style)
        .filter(|style| matches!(style, Style::CursorLine | Style::QuickFixLine))
    {
        painter.style = style;
        for column in painter.col..painter.columns() {
            painter.put(column, " ", 1, None);
        }
    }
}

fn expansion(line: Line<'_>, byte: usize, grapheme: &str) -> bool {
    if let Some((value, _)) = line.raw_utf8_at(byte) {
        value < 32 || (127..=159).contains(&value) || rv_engine::native_unprintable(value)
    } else {
        line.raw_byte_at(byte).is_some()
            || grapheme
                .chars()
                .next()
                .is_some_and(|c| c.is_control() || rv_engine::native_unprintable(c as u32))
    }
}

fn display<'a>(line: Line<'_>, byte: usize, grapheme: Cow<'a, str>) -> Cow<'a, str> {
    // Only the lead byte is needed for the shaping precheck; keep it before
    // plain_display consumes the source grapheme.
    let mut lead = [0; 4];
    let source = grapheme
        .chars()
        .next()
        .map_or("", |c| &*c.encode_utf8(&mut lead));
    let display = plain_display(line, byte, grapheme);
    rv_engine::arabic_display_grapheme(line, byte, source, &display).map_or(display, Cow::Owned)
}

fn plain_display<'a>(line: Line<'_>, byte: usize, grapheme: Cow<'a, str>) -> Cow<'a, str> {
    if let Some((value, _)) = line.raw_utf8_at(byte) {
        return if value < 32 || (127..=159).contains(&value) {
            Cow::Owned(format!("<{value:02x}>"))
        } else if rv_engine::native_unprintable(value) {
            Cow::Owned(format!("<{value:04x}>"))
        } else {
            line.decoded_grapheme(byte, grapheme)
        };
    }
    let raw = line.raw_byte_at(byte);
    let first = grapheme.chars().next().expect("grapheme");
    if let Some(byte) = raw {
        Cow::Owned(format!("<{byte:02x}>{}", &grapheme[first.len_utf8()..]))
    } else if first.is_ascii_control() {
        if first == '\u{7f}' {
            Cow::Borrowed("^?")
        } else {
            Cow::Owned(format!("^{}", char::from(first as u8 + 64)))
        }
    } else if rv_engine::native_unprintable(first as u32) {
        Cow::Owned(format!("<{:04x}>", first as u32))
    } else if first.is_control() {
        Cow::Owned(format!("<{:02x}>", first as u32))
    } else {
        let grapheme = line.decoded_grapheme(byte, grapheme);
        // Printable ASCII is never zero width; skip the width lookup for it.
        if !matches!(grapheme.as_bytes(), [b' '..=b'~']) && grapheme.width() == 0 {
            Cow::Owned(format!(" {grapheme}"))
        } else {
            grapheme
        }
    }
}

fn measure(
    text: Line<'_>,
    metrics: impl Into<rv_engine::TextMetrics>,
    cursor: Option<usize>,
    tab_end: bool,
) -> (usize, usize) {
    let (native_row, cursor) = measure_line(text, metrics, cursor, tab_end);
    (
        cursor.map_or(native_row, |(_, row)| row + 1),
        cursor.map_or(0, |(_, row)| row),
    )
}
fn measure_line(
    text: Line<'_>,
    metrics: impl Into<rv_engine::TextMetrics>,
    cursor: Option<usize>,
    tab_end: bool,
) -> (usize, Option<(u16, usize)>) {
    let metrics = metrics.into();
    let cols = metrics.columns;
    if cols == 0 {
        // A nonempty line occupies the entire available height when no text fits.
        let rows = if text.len_bytes() == 0 {
            1
        } else {
            usize::from(u16::MAX)
        };
        return (rows, None);
    }
    let mut frame = Frame::new(0, 0);
    let mut painter = Painter {
        frame: &mut frame,
        metrics,
        left: 0,
        line_start: 0,
        height: usize::MAX,
        skip: 0,
        visible_from: 0,
        column_clip: None,
        row: 0,
        col: 0,
        style: Style::Normal,
        logical_cursor: None,
        virtual_cursor_column: None,
        native_row: 0,
        tab_end,
        wraps: None,
        syntax_glyph: None,
        syntax_line: None,
        track_syntax: false,
    };
    draw_line(&mut painter, text, cursor, cursor.is_some());
    (painter.native_row, painter.logical_cursor)
}

pub fn ensure_cursor_visible(editor: &mut Editor) {
    if uses_classic_layout(editor) {
        ensure_with(editor, false, false, measure_editor_line);
        return;
    }
    ensure_pane_cursor_visible(editor, false);
}

fn ensure_pane_cursor_visible(editor: &mut Editor, screen_valid: bool) {
    let active = editor.active_window_id();
    let area = editor
        .window_areas()
        .into_iter()
        .find(|area| area.window == active)
        .expect("active layout pane");
    let (metrics, _) = editor
        .window_text_metrics(active, area.cols)
        .expect("active pane metrics");
    let buffer = editor.presentation_buffer();
    let dimensions = (area.cols, area.rows + 1);
    let cursor = editor.presentation_cursor();
    let measure_line = |line, cursor| {
        measure(
            buffer
                .line_content(line)
                .or_else(|| editor.buffer().line_content(line))
                .expect("active pane line"),
            metrics,
            cursor,
            tab_end(editor),
        )
    };
    let viewport = if screen_valid {
        interactive_viewport(
            dimensions,
            cursor,
            editor.presentation_viewport(),
            buffer.line_count() - 1,
            false,
            measure_line,
        )
    } else {
        editor.presentation_viewport()
    };
    let (top, skip) = ensure_geometry(dimensions, cursor, viewport, false, measure_line);
    editor.set_viewport(top, skip);
}

/// Scrolls the active window to show the cursor the way a redraw of a valid
/// screen does (Vim's `update_topline`: scroll a little or recenter), without
/// drawing. The editor calls it before scrolling commands and `H` `M` `L`.
pub fn update_topline(editor: &mut Editor) {
    if uses_classic_layout(editor) {
        ensure_with_report(editor, true, false, false, measure_editor_line);
    } else {
        ensure_pane_cursor_visible(editor, true);
    }
}

pub(super) fn ensure_loaded_startup_cursor(editor: &mut Editor) {
    ensure_with(editor, false, true, measure_editor_line);
}

/// Move to the pending match and return the signed row scroll for overlapping viewports.
pub fn prepare_continued_startup_confirmation(editor: &mut Editor) -> i32 {
    let old = editor.presentation_viewport();
    ensure_loaded_startup_cursor(editor);
    let new = editor.presentation_viewport();
    let height = usize::from(
        editor
            .dimensions()
            .1
            .saturating_sub(1 + editor.status_line_rows()),
    );
    let (upper, lower, direction) = if old <= new {
        (old, new, 1)
    } else {
        (new, old, -1)
    };
    if lower.0 - upper.0 >= height {
        return 0;
    }
    let rows = (upper.0..lower.0)
        .map(|line| measure_editor_line(editor, line, None).0)
        .sum::<usize>();
    let distance = rows.saturating_add(lower.1).saturating_sub(upper.1);
    if distance < height {
        direction * distance as i32
    } else {
        0
    }
}

fn measure_editor_line(editor: &Editor, line: usize, cursor: Option<usize>) -> (usize, usize) {
    measure(
        editor
            .presentation_buffer()
            .line_content(line)
            .or_else(|| editor.buffer().line_content(line))
            .expect("layout line"),
        editor.presentation_text_metrics(),
        cursor,
        tab_end(editor),
    )
}
fn ensure_with(
    editor: &mut Editor,
    screen_valid: bool,
    loaded_startup: bool,
    measure: impl FnMut(&Editor, usize, Option<usize>) -> (usize, usize),
) {
    ensure_with_report(editor, screen_valid, loaded_startup, screen_valid, measure);
}

fn ensure_with_report(
    editor: &mut Editor,
    screen_valid: bool,
    loaded_startup: bool,
    take_report: bool,
    mut measure: impl FnMut(&Editor, usize, Option<usize>) -> (usize, usize),
) {
    let deferred = take_report
        .then(|| editor.take_deferred_read_report())
        .flatten();
    if editor.history_output().is_some()
        || editor.readonly_messages_active()
        || editor.filter_preparation_is_pending()
    {
        return;
    }
    let window = editor
        .window(editor.active_window_id())
        .expect("active window");
    let viewport = (window.topline(), window.top_screen_row());
    let restore = if editor.command_line().is_none() {
        editor.take_history_restore()
    } else {
        None
    };
    let restoring = restore.is_some();
    if restoring {
        editor.clear_completed_command_line_echo();
    }
    let viewport = restore
        .as_ref()
        .map_or(viewport, |restore| restore.viewport);
    let read_screen = restore.and_then(|restore| restore.pre_read_screen);
    let (columns, rows) = editor.dimensions();
    let dimensions = (columns, rows.saturating_sub(editor.status_line_rows()));
    let no_text_columns = editor.presentation_text_metrics().columns == 0;
    let height = usize::from(dimensions.1.saturating_sub(1)).max(1);
    let mut measure = |editor: &Editor, line: usize, cursor: Option<usize>| {
        let (used, row) = measure(editor, line, cursor);
        if no_text_columns && used > 1 {
            // The first nonempty line consumes the body, even if it draws no text.
            (height, if cursor.is_some() { height - 1 } else { 0 })
        } else {
            (used, row)
        }
    };
    let viewport = if ((screen_valid || loaded_startup) && !restoring) || read_screen.is_some() {
        let halfway = read_screen.is_some_and(|(snapshot, metrics)| {
            read_restore_needs_halfway(snapshot, metrics, dimensions.1, viewport, editor.cursor().0)
        });
        interactive_viewport(
            dimensions,
            editor.presentation_cursor(),
            viewport,
            editor.presentation_buffer().line_count() - 1,
            halfway,
            |line, cursor| measure(editor, line, cursor),
        )
    } else {
        viewport
    };
    let (top, skip) = ensure_geometry(
        dimensions,
        editor.presentation_cursor(),
        viewport,
        restoring,
        |line, cursor| measure(editor, line, cursor),
    );
    editor.set_viewport(top, skip);
    if let Some(report) = deferred
        && report.viewport == (top, skip)
        && report.inserted.start >= top
    {
        let limit = usize::from(dimensions.1.saturating_sub(1)).saturating_sub(2);
        // An unchanged line below the insertion can be reused by the terminal
        // only when enough physical rows remain for window scrolling.
        let keep_report = report.command_scroll > 0
            || report.inserted.is_empty()
            || editor.number_gutter_width() != 0
            || (top..report.inserted.end)
                .scan(0usize, |row, line| {
                    *row += measure(editor, line, None).0;
                    Some(row.saturating_sub(skip))
                })
                .any(|row| row >= limit);
        if keep_report {
            editor.show_deferred_read_report(report);
        }
    }
}
fn resize_viewport(
    editor: &Editor,
    old: (u16, u16),
    dimensions: (u16, u16),
    viewport: (usize, usize),
) -> (usize, usize) {
    let cursor = editor
        .history_output()
        .and_then(|output| output.cursor_before_print())
        .unwrap_or_else(|| editor.cursor());
    let last = editor.buffer().line_count() - 1;
    let old_height = usize::from(old.1.saturating_sub(1)).max(1);
    let height = usize::from(dimensions.1.saturating_sub(1)).max(1);
    let old_measure = |line, at| {
        measure(
            editor
                .buffer()
                .line_content(line)
                .expect("history cursor line"),
            rv_engine::TextMetrics {
                columns: old.0,
                ..editor.presentation_text_metrics()
            },
            at,
            tab_end(editor),
        )
    };
    let viewport = interactive_viewport(old, cursor, viewport, last, false, old_measure);
    let (top, skip) = ensure_geometry(old, cursor, viewport, false, old_measure);
    let row = (top..cursor.0)
        .fold(old_measure(cursor.0, Some(cursor.1)).1, |rows, line| {
            rows.saturating_add(old_measure(line, None).0)
        })
        .saturating_sub(skip);
    let fraction = (row * 16384 + 8192) / old_height;
    let target = (fraction * height).saturating_sub(1) / 16384;
    let new_measure = |line, at| {
        measure(
            editor
                .buffer()
                .line_content(line)
                .expect("history cursor line"),
            editor.presentation_text_metrics(),
            at,
            tab_end(editor),
        )
    };
    let cursor_row = new_measure(cursor.0, Some(cursor.1)).1;
    if cursor_row > target {
        return (cursor.0, cursor_row.saturating_sub(height - 1));
    }
    let mut room = (target - cursor_row).min(height.saturating_sub(new_measure(cursor.0, None).0));
    let mut top = cursor.0;
    while top > 0 {
        let size = new_measure(top - 1, None).0;
        if size > room {
            break;
        }
        room -= size;
        top -= 1;
    }
    (top, 0)
}
fn read_restore_needs_halfway(
    snapshot: rv_core::Snapshot,
    metrics: rv_engine::TextMetrics,
    rows: u16,
    (top, skip): (usize, usize),
    cursor: usize,
) -> bool {
    let buffer = rv_core::Buffer::from_snapshot(snapshot);
    let height = usize::from(rows.saturating_sub(1));
    let mut used = 0;
    let bottom = (top..buffer.line_count())
        .find(|&line| {
            used += measure(
                buffer.line_content(line).expect("old screen line"),
                metrics,
                None,
                true,
            )
            .0;
            used.saturating_sub(skip) > height
        })
        .unwrap_or(buffer.line_count());
    // Vim still has the approximate bottom line from before the insertion.
    // It uses that distance to choose between scrolling and centering.
    cursor.saturating_sub(bottom) > height
}
fn interactive_viewport(
    dimensions: (u16, u16),
    cursor: (usize, usize),
    viewport: (usize, usize),
    last_line: usize,
    force_halfway: bool,
    mut measure: impl FnMut(usize, Option<usize>) -> (usize, usize),
) -> (usize, usize) {
    let (cols, rows) = dimensions;
    let height = usize::from(rows.saturating_sub(1));
    let line = cursor.0;
    let (top, skip) = viewport;
    if cols == 0 || height == 0 || line == top {
        return viewport;
    }
    let halfway = if force_halfway {
        true
    } else if line < top {
        if top - line < (height / 2).saturating_sub(1).max(2) {
            return (line, 0);
        }
        true
    } else {
        let mut before = 0usize;
        let mut old_bottom = top;
        if line - top > height * 2 {
            before = height * 2 + skip;
        } else {
            for current in top..line {
                before = before.saturating_add(measure(current, None).0);
                if before.saturating_sub(skip) <= height {
                    old_bottom = current + 1;
                }
                if before >= height * 2 + skip {
                    break;
                }
            }
        }
        if before
            .saturating_add(measure(line, None).0)
            .saturating_sub(skip)
            <= height
        {
            return viewport;
        }
        let mut used = measure(line, None).0;
        let mut halfway = before
            .saturating_add(used)
            .saturating_sub(skip)
            .saturating_sub(height)
            >= height;
        let mut upper = line;
        let mut lower = line;
        // scroll_cursor_bot counts both sides while finding the overflow.
        while !halfway && upper > old_bottom {
            upper -= 1;
            used = used.saturating_add(measure(upper, None).0);
            if used > height {
                halfway = true;
                break;
            }
            if lower < last_line {
                lower += 1;
                used = used.saturating_add(measure(lower, None).0);
                halfway = used > height;
            }
        }
        halfway
    };
    let mut top = line;
    let mut used = measure(line, None).0;
    if halfway {
        let mut bottom = line;
        let mut above = 0usize;
        let mut below = 0usize;
        // Native scroll_cursor_halfway(FALSE) fills real rows. Beyond EOF,
        // virtual tilde rows balance the walk without consuming window space.
        while top > 0 {
            if below <= above {
                if bottom < last_line {
                    bottom += 1;
                    let size = measure(bottom, None).0;
                    used = used.saturating_add(size);
                    if used > height {
                        break;
                    }
                    below += size;
                } else {
                    below += 1;
                }
            }
            if below > above {
                let size = measure(top - 1, None).0;
                used = used.saturating_add(size);
                if used > height {
                    break;
                }
                above += size;
                top -= 1;
            }
        }
    } else {
        while top > 0 {
            let size = measure(top - 1, None).0;
            if used.saturating_add(size) > height {
                break;
            }
            used += size;
            top -= 1;
        }
    }
    (top, 0)
}
fn ensure_geometry(
    dimensions: (u16, u16),
    cursor: (usize, usize),
    viewport: (usize, usize),
    restore_history: bool,
    mut measure: impl FnMut(usize, Option<usize>) -> (usize, usize),
) -> (usize, usize) {
    let (cols, rows) = dimensions;
    let height = usize::from(rows.saturating_sub(1));
    if cols == 0 || height == 0 {
        return viewport;
    }
    let (line, byte) = cursor;
    let (mut top, mut skip) = viewport;
    if line < top {
        top = line;
        skip = 0;
    } else if line - top >= height {
        top = if restore_history {
            line.saturating_sub(height - 1)
        } else {
            line
        };
        skip = 0;
    }
    let cursor_row = measure(line, Some(byte)).1;
    let mut row = if restore_history {
        let line_height = measure(line, None).0;
        cursor_row.max(line_height.min(height).saturating_sub(1))
    } else {
        cursor_row
    };
    for current in top..line {
        row += measure(current, None).0;
    }
    if row < skip {
        skip = row;
    }
    if row >= skip + height {
        while top < line && row >= height {
            row -= measure(top, None).0;
            top += 1;
            skip = 0;
        }
        if row >= height {
            skip = row - height + 1;
        }
    }
    (top, skip)
}
/// 確認中の候補を画面外へ出さず、一つの論理行だけスクロールする。
/// 既定のTextMetrics（ambiwidth=single）を使う。オプションを反映するには`_with_metrics`を使う。
pub fn scroll_substitute_confirmation(
    snapshot: &rv_core::Snapshot,
    cursor: rv_core::Pos,
    viewport: (usize, usize),
    dimensions: (u16, u16),
    up: bool,
) -> (usize, usize) {
    scroll_substitute_confirmation_with_metrics(
        snapshot,
        cursor,
        viewport,
        dimensions,
        up,
        rv_engine::TextMetrics {
            columns: dimensions.0,
            ambiwidth: rv_engine::Ambiwidth::Single,
            ..Default::default()
        },
    )
}

pub fn scroll_substitute_confirmation_with_metrics(
    snapshot: &rv_core::Snapshot,
    cursor: rv_core::Pos,
    viewport: (usize, usize),
    dimensions: (u16, u16),
    up: bool,
    metrics: rv_engine::TextMetrics,
) -> (usize, usize) {
    let buffer = rv_core::Buffer::from_snapshot(snapshot.clone());
    let (cols, rows) = dimensions;
    let viewport = ensure_geometry(
        dimensions,
        (cursor.line, cursor.byte),
        viewport,
        false,
        |line, at| measure(buffer.line_content(line).unwrap(), metrics, at, true),
    );
    let (top, _skip) = viewport;
    if cols == 0 || rows <= 1 {
        return viewport;
    }
    if up {
        return if top < cursor.line {
            (top + 1, 0)
        } else {
            viewport
        };
    }
    if top == 0 {
        return viewport;
    }
    let mut height = 0;
    for line in top - 1..=cursor.line {
        height += measure(buffer.line_content(line).unwrap(), metrics, None, true).0;
        if height > usize::from(rows - 1) {
            return viewport;
        }
    }
    (top - 1, 0)
}

#[derive(Clone, Copy)]
struct RenderedViewport {
    buffer: rv_engine::BufferId,
    viewport: (usize, usize),
    tabstop: NonZeroUsize,
    wrap_columns: u16,
}

#[derive(Clone, Copy)]
struct ResizedViewport {
    buffer: rv_engine::BufferId,
    viewport: (usize, usize),
    columns: usize,
}

/// 同一セッションの表示位置索引。Frameの複製には含めない。
#[derive(Default)]
pub struct Renderer {
    index: Index,
    screen_cache: screen_cache::ScreenCache,
    status_menu: status_menu::StatusMenu,
    message_cache: message::MessageCache,
    acknowledgement: acknowledgement::Screen,
    completion_page: acknowledgement::Screen,
    message_background: acknowledgement::Background,
    rendered_lines: Option<(rv_engine::BufferId, usize)>,
    command_echo_viewport: Option<RenderedViewport>,
    cleared_filter_message: Option<(rv_engine::BufferId, u64)>,
    prepared_dimensions: Option<(u16, u16)>,
    prepared_status_rows: u16,
    prepared_wrap_columns: u16,
    resized_viewport: Option<ResizedViewport>,
    startup_command_line: bool,
    history_viewport_identity: std::rc::Weak<()>,
    intro_dismissed: bool,
    /// Line measurements of one viewport preparation, keyed by line, cursor
    /// and tab_end; cleared before each use and kept only for its capacity.
    measured: Vec<(MeasureKey, (usize, usize))>,
}
/// A line, an optional cursor byte in it, and tab_end.
type MeasureKey = (usize, Option<usize>, bool);
impl Renderer {
    /// The first command typed at an initial hit-return starts on a blank screen.
    pub fn begin_startup_command_line(&mut self) {
        self.startup_command_line = true;
    }
    /// 端末画面が有効なときのスクロール規則で表示位置を確定する。
    pub fn prepare_interactive(&mut self, editor: &mut Editor) {
        self.prepare_for_screen(editor, true);
    }
    pub fn prepare(&mut self, editor: &mut Editor) {
        self.prepare_for_screen(editor, false);
    }
    fn prepare_for_screen(&mut self, editor: &mut Editor, screen_valid: bool) {
        if !uses_classic_layout(editor) {
            ensure_pane_cursor_visible(editor, screen_valid);
            self.prepared_dimensions = None;
            self.resized_viewport = None;
            self.command_echo_viewport = None;
            return;
        }
        let dimensions = editor.dimensions();
        let status_rows = editor.status_line_rows();
        let old_status_rows = std::mem::replace(&mut self.prepared_status_rows, status_rows);
        let status_changed = old_status_rows != status_rows;
        let continued = editor.presentation_text_metrics().columns_on_row(1);
        let previous_continued = std::mem::replace(&mut self.prepared_wrap_columns, continued);
        let wrap_columns_changed = previous_continued != continued;
        if let Some(old) = self.prepared_dimensions.replace(dimensions)
            && screen_valid
            && (old != dimensions || status_changed || wrap_columns_changed)
        {
            let window = editor
                .window(editor.active_window_id())
                .expect("active window");
            let current_viewport = (window.topline(), window.top_screen_row());
            let id = window.buffer_id();
            if wrap_columns_changed
                && old.1 == dimensions.1
                && !status_changed
                && editor.history_output().is_none()
                && current_viewport.1 != 0
                && previous_continued > 0
                && continued > 0
            {
                let columns = self
                    .resized_viewport
                    .filter(|clip| clip.buffer == id && clip.viewport == current_viewport)
                    .map_or_else(
                        || {
                            current_viewport
                                .1
                                .saturating_mul(usize::from(previous_continued))
                        },
                        |clip| clip.columns,
                    );
                let viewport = (current_viewport.0, columns / usize::from(continued));
                editor.set_viewport(viewport.0, viewport.1);
                self.resized_viewport = Some(ResizedViewport {
                    buffer: id,
                    viewport,
                    columns,
                });
            } else if old != dimensions {
                self.resized_viewport = None;
            }
            let old_body = (old.0, old.1.saturating_sub(old_status_rows));
            let body = (dimensions.0, dimensions.1.saturating_sub(status_rows));
            if old != dimensions
                && let Some(output) = editor.history_output().filter(|output| output.more())
            {
                let identity = output.display_identity();
                let viewport = if self.history_viewport_identity.ptr_eq(&identity) {
                    current_viewport
                } else {
                    editor.presentation_viewport()
                };
                self.history_viewport_identity = identity;
                let (top, skip) = resize_viewport(editor, old_body, body, viewport);
                editor.set_viewport(top, skip);
            } else if status_changed
                && (current_viewport != (0, 0)
                    || editor.buffer().line_count() > usize::from(body.1.saturating_sub(1)))
            {
                let (top, skip) = resize_viewport(editor, old_body, body, current_viewport);
                editor.set_viewport(top, skip);
            }
        }
        let retain_viewport = self.screen_cache.prepare(editor);
        self.index.sync(
            editor.presentation_buffer(),
            editor.presentation_text_metrics(),
        );
        let buffer = editor
            .window(editor.active_window_id())
            .expect("active window")
            .buffer_id();
        let tabstop = editor.presentation_text_metrics().tabstop;
        if !retain_viewport {
            let (top, skip) = editor.presentation_viewport();
            let body_rows = dimensions.1.saturating_sub(1 + status_rows);
            if skip != 0
                && self.command_echo_viewport.is_some_and(|previous| {
                    previous.buffer == buffer && previous.tabstop != tabstop
                })
                && (top != editor.presentation_cursor().0
                    || self
                        .index
                        .measure(editor.presentation_buffer(), top, None, false)
                        .0
                        <= usize::from(body_rows))
            {
                editor.set_viewport(top, 0);
            }
            // The viewport passes measure the same lines repeatedly; text,
            // metrics and mode stay fixed for the duration of this call.
            self.measured.clear();
            ensure_with(editor, screen_valid, false, |editor, line, cursor| {
                let key = (line, cursor, tab_end(editor));
                if let Some(&(_, size)) = self.measured.iter().find(|(known, _)| *known == key) {
                    return size;
                }
                let size = if editor.presentation_buffer().line_content(line).is_some() {
                    self.index
                        .measure(editor.presentation_buffer(), line, cursor, key.2)
                } else {
                    measure(
                        editor
                            .buffer()
                            .line_content(line)
                            .expect("unreported move line"),
                        editor.presentation_text_metrics(),
                        cursor,
                        key.2,
                    )
                };
                self.measured.push((key, size));
                size
            });
        }
        let viewport = editor.presentation_viewport();
        self.resized_viewport = self.resized_viewport.filter(|clip| {
            clip.buffer == buffer && clip.viewport == viewport && editor.history_output().is_none()
        });
        if screen_valid && status_changed {
            self.command_echo_viewport = Some(RenderedViewport {
                buffer,
                viewport,
                tabstop,
                wrap_columns: continued,
            });
        } else if screen_valid
            && editor.history_output().is_none()
            && !editor.readonly_messages_active()
            && self.command_echo_viewport.is_some_and(|previous| {
                // Repeated preparation can project the same cell clip
                // before the screen containing that viewport is drawn.
                let retained_clip =
                    previous.wrap_columns != continued && self.resized_viewport.is_some();
                previous.buffer == buffer
                    && previous.viewport != viewport
                    && !retained_clip
                    && (previous.tabstop == tabstop
                        || viewport.1 != 0 && viewport.1 != previous.viewport.1)
            })
        {
            editor.clear_completed_command_line_echo();
        }
    }
    pub fn render(&mut self, editor: &Editor, frame: &mut Frame) {
        self.render_with_message_background(editor, frame, None);
    }

    /// Use a terminal-owned screen as the background for new Ex output.
    pub fn render_with_message_background(
        &mut self,
        editor: &Editor,
        frame: &mut Frame,
        background: Option<&Frame>,
    ) {
        self.intro_dismissed |= !editor.intro_visible();
        if !uses_classic_layout(editor) {
            crate::render(editor, frame);
            return;
        }
        self.index.sync(
            editor.presentation_buffer(),
            editor.presentation_text_metrics(),
        );
        let (cols, rows) = editor.dimensions();
        frame.reset_for_body(cols, rows);
        if self.startup_command_line
            && editor.command_line().is_some()
            && editor.search_preview().is_none()
        {
            super::render_status_before_output(editor, frame);
            super::render_history_output(editor, frame);
            self.render_completion_output(editor, frame, None);
            return;
        }
        self.startup_command_line = false;
        render_buffer_at(
            editor,
            frame,
            Some(&mut self.index),
            editor.presentation_viewport(),
            self.resized_viewport.map(|clip| clip.columns),
            None,
            None,
        );
        self.screen_cache.paint(editor, frame);
        if !self.intro_dismissed {
            intro::paint(editor, frame);
        }
        if editor.command_line().is_some() {
            self.message_background.remember(frame);
        }
        let buffer = editor
            .window(editor.active_window_id())
            .expect("active window")
            .buffer_id();
        let generation = (buffer, editor.buffer().version());
        let lines = editor.presentation_buffer().line_count();
        if editor.filter_message_clears_on_line_change()
            && self
                .rendered_lines
                .is_some_and(|(previous, count)| previous == buffer && count != lines)
        {
            // Native's line insertion/deletion redraw clears an unkept Ex footer.
            self.cleared_filter_message = Some(generation);
        }
        if !editor.filter_message_is_ephemeral() || self.cleared_filter_message != Some(generation)
        {
            super::render_status_before_output(editor, frame);
        }
        self.message_cache
            .paint(editor, frame, self.screen_cache.redraws_command_line());
        self.rendered_lines = Some((buffer, lines));
        let metrics = editor.presentation_text_metrics();
        self.command_echo_viewport = Some(RenderedViewport {
            buffer,
            viewport: editor.presentation_viewport(),
            tabstop: metrics.tabstop,
            wrap_columns: metrics.columns_on_row(1),
        });
        self.message_background.paint(editor, frame, background);
        let listing_heading = self.status_menu.before_command(editor, frame);
        super::render_history_output(editor, frame);
        self.render_completion_output(editor, frame, listing_heading.as_deref());
        self.status_menu.after_command(editor, frame);
        if let Some(c) = editor
            .insert_literal_preview()
            .or_else(|| editor.mapping_wait_preview())
            && let Some((col, row)) = frame.cursor()
        {
            // This is edit_putchar/putcmdline's temporary cell, not buffer text.
            frame.set_cell(col, row, Cell::new(c.to_string(), 1));
        }
        crate::completion_menu::paint(editor, frame);
        range_question::paint(editor, frame);
        self.acknowledgement.paint(
            editor.history_output().filter(|output| {
                output.more() || !output.prompt().is_empty() || !output.screen_changes().is_empty()
            }),
            frame,
            editor.ambiwidth(),
        );
        if editor.command_line().is_none() {
            self.message_background.remember(frame);
        }
        crate::command_palette::paint(editor, frame);
    }

    fn render_completion_output(
        &mut self,
        editor: &Editor,
        frame: &mut Frame,
        heading: Option<&[Cell]>,
    ) {
        let output = editor.command_completion_output();
        if let Some(output) = output {
            super::render_history_output_value(editor, frame, output, heading);
        }
        self.completion_page.paint(
            output.filter(|output| {
                output.is_completion_listing()
                    && (output.more() || !output.screen_changes().is_empty())
            }),
            frame,
            editor.ambiwidth(),
        );
        super::render_completion_input(editor, frame);
    }
}
