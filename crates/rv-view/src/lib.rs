//! 端末に依存しない画面モデル。
mod command_palette;
mod completion_menu;
mod git_diff;
pub use git_diff::GitDiff;
mod layout;
mod wildmenu;
pub use layout::{
    Renderer, ensure_cursor_visible, prepare_continued_startup_confirmation, render_status_row,
    scroll_substitute_confirmation, scroll_substitute_confirmation_with_metrics, update_topline,
};

pub use rv_core::{DiagnosticSeverity, HighlightKind};
pub use rv_engine::{Attributes, SyntaxColors, SyntaxStyle};
use rv_engine::{CommandLineEcho, Editor};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Normal,
    TreeBody,
    TreeMuted,
    TreeFolder,
    TreeSelected,
    TreeCurrent,
    TreeAdded,
    TreeChanged,
    TreeRemoved,
    DiffFile,
    DiffHunk,
    DiffGutter,
    DiffAdded,
    DiffRemoved,
    DiffAddedText,
    DiffRemovedText,
    EndOfBuffer,
    Visual,
    CursorLine,
    LineNumber,
    CursorLineNumber,
    Syntax(HighlightKind),
    Diagnostic(rv_core::DiagnosticSeverity),
    Search,
    IncSearch,
    WildMenu,
    /// Status line of the current window (Vim's StatusLine).
    StatusLine,
    /// Status line of a non-current window (Vim's StatusLineNC).
    StatusLineNC,
    /// Column separating vertically split windows (Vim's VertSplit).
    VertSplit,
    /// Labels of non-current tab pages (Vim's TabLine).
    TabLine,
    /// Label of the current tab page (Vim's TabLineSel).
    TabLineSel,
    /// Unused part of the tab pages line (Vim's TabLineFill).
    TabLineFill,
    /// Window count in a tab label (Vim's Title).
    Title,
    /// Error messages (Vim's ErrorMsg).
    ErrorMessage,
    /// Warning messages (Vim's WarningMsg).
    WarningMessage,
    /// Current entry of the quickfix window (Vim's QuickFixLine).
    QuickFixLine,
    MessageTitle,
    MessagePrompt,
    ModeMessage,
    SpecialKey,
    /// Insert completion menu item (Vim's Pmenu).
    PopupMenu,
    /// Selected Insert completion menu item (Vim's PmenuSel).
    PopupMenuSelected,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Cell {
    pub text: String,
    pub native_codepoint: Option<u32>,
    pub width: u16,
    pub style: Style,
}

impl Cell {
    pub fn new(text: impl Into<String>, width: u16) -> Self {
        Self {
            text: text.into(),
            native_codepoint: None,
            width,
            style: Style::Normal,
        }
    }
    pub fn terminal_cursor_is_uncertain(&self) -> bool {
        let code = self
            .native_codepoint
            .unwrap_or_else(|| self.text.chars().next().map_or(32, u32::from));
        rv_engine::native_cursor_uncertain(code)
    }
    /// 端末へ送るNative UTF8。非スカラーの先頭値も置換せず保持する。
    pub fn terminal_bytes(&self) -> Vec<u8> {
        let Some(mut value) = self.native_codepoint else {
            return self.text.as_bytes().to_vec();
        };
        let width = match value {
            0..=0x7f => 1,
            0x80..=0x7ff => 2,
            0x800..=0xffff => 3,
            0x10000..=0x1fffff => 4,
            0x200000..=0x3ffffff => 5,
            _ => 6,
        };
        let mut bytes = vec![0; width];
        for at in (1..width).rev() {
            bytes[at] = 0x80 | (value as u8 & 63);
            value >>= 6;
        }
        bytes[0] = if width == 1 {
            value as u8
        } else {
            ((0xffu16 << (8 - width)) as u8) | value as u8
        };
        bytes.extend_from_slice(
            &self.text.as_bytes()[self.text.chars().next().map_or(0, char::len_utf8)..],
        );
        bytes
    }
}

// `clone_from` reuses the text allocation; frames copy every cell per redraw.
impl Clone for Cell {
    fn clone(&self) -> Self {
        let Self {
            text,
            native_codepoint,
            width,
            style,
        } = self;
        Self {
            text: text.clone(),
            native_codepoint: *native_codepoint,
            width: *width,
            style: *style,
        }
    }
    fn clone_from(&mut self, source: &Self) {
        let Self {
            text,
            native_codepoint,
            width,
            style,
        } = self;
        text.clone_from(&source.text);
        *native_codepoint = source.native_codepoint;
        *width = source.width;
        *style = source.style;
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new(" ", 1)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    cols: u16,
    rows: u16,
    cells: Vec<Cell>,
    cursor: Option<(u16, u16)>,
    cursor_base_style: Style,
    cursor_pending_wrap: bool,
    preserve_on_resize: bool,
    terminal_scrolls: Vec<i32>,
    startup_viewport: Option<(usize, usize)>,
    overflow_rows: std::ops::Range<u16>,
    wrapped_rows: Vec<bool>,
    ruler_viewport: Option<std::ops::Range<usize>>,
    ruler_virtual_column: Option<usize>,
    collect_syntax_viewports: bool,
    syntax_viewports: Vec<(rv_engine::BufferId, std::ops::Range<usize>)>,
}

// `clone_from` reuses the cell allocations of a previously stored frame.
impl Clone for Frame {
    fn clone(&self) -> Self {
        let Self {
            cols,
            rows,
            cells,
            cursor,
            cursor_base_style,
            cursor_pending_wrap,
            preserve_on_resize,
            terminal_scrolls,
            startup_viewport,
            overflow_rows,
            wrapped_rows,
            ruler_viewport,
            ruler_virtual_column,
            collect_syntax_viewports,
            syntax_viewports,
        } = self;
        Self {
            cols: *cols,
            rows: *rows,
            cells: cells.clone(),
            cursor: *cursor,
            cursor_base_style: *cursor_base_style,
            cursor_pending_wrap: *cursor_pending_wrap,
            preserve_on_resize: *preserve_on_resize,
            terminal_scrolls: terminal_scrolls.clone(),
            startup_viewport: *startup_viewport,
            overflow_rows: overflow_rows.clone(),
            wrapped_rows: wrapped_rows.clone(),
            ruler_viewport: ruler_viewport.clone(),
            ruler_virtual_column: *ruler_virtual_column,
            collect_syntax_viewports: *collect_syntax_viewports,
            syntax_viewports: syntax_viewports.clone(),
        }
    }
    fn clone_from(&mut self, source: &Self) {
        let Self {
            cols,
            rows,
            cells,
            cursor,
            cursor_base_style,
            cursor_pending_wrap,
            preserve_on_resize,
            terminal_scrolls,
            startup_viewport,
            overflow_rows,
            wrapped_rows,
            ruler_viewport,
            ruler_virtual_column,
            collect_syntax_viewports,
            syntax_viewports,
        } = self;
        *cols = source.cols;
        *rows = source.rows;
        cells.clone_from(&source.cells);
        *cursor = source.cursor;
        *cursor_base_style = source.cursor_base_style;
        *cursor_pending_wrap = source.cursor_pending_wrap;
        *preserve_on_resize = source.preserve_on_resize;
        terminal_scrolls.clone_from(&source.terminal_scrolls);
        *startup_viewport = source.startup_viewport;
        overflow_rows.clone_from(&source.overflow_rows);
        wrapped_rows.clone_from(&source.wrapped_rows);
        ruler_viewport.clone_from(&source.ruler_viewport);
        *ruler_virtual_column = source.ruler_virtual_column;
        *collect_syntax_viewports = source.collect_syntax_viewports;
        syntax_viewports.clone_from(&source.syntax_viewports);
    }
}

impl Frame {
    /// Store a copy of this frame in `slot`, reusing the cells already there.
    pub fn store_in(&self, slot: &mut Option<Frame>) {
        match slot {
            Some(stored) => stored.clone_from(self),
            None => *slot = Some(self.clone()),
        }
    }
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols,
            rows,
            cells: vec![Cell::default(); usize::from(cols) * usize::from(rows)],
            cursor: None,
            cursor_base_style: Style::Normal,
            cursor_pending_wrap: false,
            preserve_on_resize: false,
            terminal_scrolls: Vec::new(),
            startup_viewport: None,
            overflow_rows: 0..0,
            wrapped_rows: vec![false; usize::from(rows)],
            ruler_viewport: None,
            ruler_virtual_column: None,
            collect_syntax_viewports: false,
            syntax_viewports: Vec::new(),
        }
    }

    pub fn track_syntax_viewports(&mut self, enabled: bool) {
        self.collect_syntax_viewports = enabled;
    }

    pub fn syntax_viewports(&self) -> &[(rv_engine::BufferId, std::ops::Range<usize>)] {
        &self.syntax_viewports
    }

    /// Reset to the state of `Frame::new(cols, rows)`, keeping syntax viewport
    /// tracking. Reuses the existing cell text allocations, since a frame is
    /// redrawn from blank on every render.
    fn reset_for_body(&mut self, cols: u16, rows: u16) {
        let Self {
            cols: frame_cols,
            rows: frame_rows,
            cells,
            cursor,
            cursor_base_style,
            cursor_pending_wrap,
            preserve_on_resize,
            terminal_scrolls,
            startup_viewport,
            overflow_rows,
            wrapped_rows,
            ruler_viewport,
            ruler_virtual_column,
            collect_syntax_viewports: _,
            syntax_viewports,
        } = self;
        *frame_cols = cols;
        *frame_rows = rows;
        let blank = Cell::default();
        let count = usize::from(cols) * usize::from(rows);
        cells.truncate(count);
        for cell in cells.iter_mut() {
            cell.clone_from(&blank);
        }
        cells.resize(count, blank);
        *cursor = None;
        *cursor_base_style = Style::Normal;
        *cursor_pending_wrap = false;
        *preserve_on_resize = false;
        terminal_scrolls.clear();
        *startup_viewport = None;
        *overflow_rows = 0..0;
        wrapped_rows.clear();
        wrapped_rows.resize(usize::from(rows), false);
        *ruler_viewport = None;
        *ruler_virtual_column = None;
        syntax_viewports.clear();
    }

    pub fn terminal_scrolls(&self) -> &[i32] {
        &self.terminal_scrolls
    }
    pub fn clear_terminal_scrolls(&mut self) {
        self.terminal_scrolls.clear();
    }
    pub fn scroll_rows(&mut self, amount: i32) {
        self.scroll_top_rows(amount, self.rows);
        self.terminal_scrolls.push(amount);
    }
    pub fn scroll_top_rows(&mut self, amount: i32, height: u16) {
        self.scroll_region(0..height, amount);
    }
    /// Shift the cached cells and wrap markers within a screen region.
    pub fn scroll_region(&mut self, region: std::ops::Range<u16>, amount: i32) {
        let end = region.end.min(self.rows);
        let start = usize::from(region.start.min(end));
        let end = usize::from(end);
        let cols = usize::from(self.cols);
        let body = &mut self.cells[start * cols..end * cols];
        let wraps = &mut self.wrapped_rows[start..end];
        let rows = (amount.unsigned_abs() as usize).min(end - start);
        let cells = rows * cols;
        if amount > 0 {
            body.rotate_left(cells);
            let end = body.len();
            body[end - cells..].fill(Cell::default());
            wraps.rotate_left(rows);
            let end = wraps.len();
            wraps[end - rows..].fill(false);
        } else if amount < 0 {
            body.rotate_right(cells);
            body[..cells].fill(Cell::default());
            wraps.rotate_right(rows);
            wraps[..rows].fill(false);
        }
    }
    pub fn preserve_on_resize(&self) -> bool {
        self.preserve_on_resize
    }
    pub fn set_preserve_on_resize(&mut self, preserve: bool) {
        self.preserve_on_resize = preserve;
    }
    /// Whether the buffer line on this screen row continues on the next row.
    pub fn wraps_after(&self, row: u16) -> bool {
        self.wrapped_rows
            .get(usize::from(row))
            .copied()
            .unwrap_or(false)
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

    /// A frame without cells, such as the one used to measure lines.
    pub(crate) fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn set_cell(&mut self, col: u16, row: u16, cell: Cell) {
        if col < self.cols && row < self.rows {
            self.cells[usize::from(row) * usize::from(self.cols) + usize::from(col)] = cell;
        }
    }

    /// Same as `set_cell` with a cell built from these parts, but reuses the
    /// existing cell's text allocation.
    pub(crate) fn set_cell_parts(
        &mut self,
        col: u16,
        row: u16,
        text: &str,
        width: u16,
        native_codepoint: Option<u32>,
        style: Style,
    ) {
        if col < self.cols && row < self.rows {
            let cell =
                &mut self.cells[usize::from(row) * usize::from(self.cols) + usize::from(col)];
            cell.text.clear();
            cell.text.push_str(text);
            cell.native_codepoint = native_codepoint;
            cell.width = width;
            cell.style = style;
        }
    }

    pub fn cursor(&self) -> Option<(u16, u16)> {
        self.cursor
    }

    pub fn set_cursor(&mut self, cursor: Option<(u16, u16)>) {
        self.cursor = cursor.filter(|&(col, row)| col < self.cols && row < self.rows);
        self.cursor_pending_wrap = false;
    }
    pub fn cursor_pending_wrap(&self) -> bool {
        self.cursor_pending_wrap
    }
    pub fn set_pending_wrap_cursor(&mut self, row: u16) {
        self.set_cursor(self.cols.checked_sub(1).map(|col| (col, row)));
        self.cursor_pending_wrap = self.cursor.is_some();
    }
    pub fn set_cursor_base_style(&mut self, style: Style) {
        self.cursor_base_style = style;
    }
    /// Visualのハードウェアカーソル位置には、反転前のスタイルを描く。
    pub fn display_style(&self, col: u16, row: u16) -> Option<Style> {
        let style = self.cell(col, row)?.style;
        Some(
            if self.cursor == Some((col, row)) && style == Style::Visual {
                self.cursor_base_style
            } else {
                style
            },
        )
    }
}

pub fn render(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = editor.dimensions();
    frame.reset_for_body(cols, rows);
    layout::render_buffer(editor, frame);
    render_status_before_output(editor, frame);
    render_history_output(editor, frame);
    if let Some(output) = editor.command_completion_output() {
        render_history_output_value(editor, frame, output, None);
    }
    render_completion_input(editor, frame);
    command_palette::paint(editor, frame);
}
fn render_status_before_output(editor: &Editor, frame: &mut Frame) {
    if let Some(warning) = editor.file_change_warning() {
        render_file_change_prompt(editor, frame, warning);
        return;
    }
    if editor.retained_file_report_output().is_some()
        && (editor.command_line().is_some() || editor.retained_file_report_input_tail().is_some())
    {
        return;
    }
    if !editor
        .command_completion_output()
        .is_some_and(|output| output.has_completion_input() || output.is_completion_listing())
    {
        render_status(editor, frame);
        if editor.status_line_rows() == 0
            && editor.command_line().is_none()
            && !editor.substitution_is_waiting()
            && !editor.readonly_messages_active()
        {
            layout::render_ruler(editor, frame, false);
        }
    }
}

fn render_completion_input(editor: &Editor, frame: &mut Frame) {
    let (_, rows) = frame.dimensions();
    if let Some(output) = editor.command_completion_output() {
        if output.more() {
            return;
        }
        if editor.command_line().is_some() {
            if output.is_completion_listing() && editor.command_completion_menu().is_some() {
                let (cols, _) = frame.dimensions();
                for row in 0..rows.saturating_sub(2) {
                    for col in 0..cols {
                        let cell = frame.cell(col, row + 1).cloned().unwrap_or_default();
                        frame.set_cell(col, row, cell);
                    }
                }
            }
            render_status(editor, frame);
        } else if rows > 0 {
            frame.set_cursor(Some((0, rows - 1)));
        }
    }
    wildmenu::render(editor, frame);
}
/// The logical body and its row boundaries before the first cooked question.
pub fn startup_body(editor: &Editor) -> (Frame, Vec<bool>, u16) {
    let (cols, rows) = editor.dimensions();
    let mut body = Frame::new(cols, rows);
    let mut wraps = vec![false; usize::from(rows)];
    layout::render_startup_body(editor, &mut body, &mut wraps);
    let restore = layout::startup_rows_revealed(editor);
    (body, wraps, restore)
}

/// Vim can draw once from the old topline before discovering that an edited line
/// now fills the window and the confirmation cursor needs a second redraw.
pub fn prepare_startup_confirmation(editor: &mut Editor) -> Option<(Frame, Vec<bool>)> {
    let old = editor.presentation_viewport();
    if old.0 == editor.presentation_cursor().0 {
        ensure_cursor_visible(editor);
        return None;
    }
    let loaded_fits = layout::startup_edit_fits_viewport(editor, old);
    if !loaded_fits && editor.startup_edit_snapshot().is_some() {
        layout::ensure_loaded_startup_cursor(editor);
        return None;
    }
    ensure_cursor_visible(editor);
    if old.0 >= editor.presentation_viewport().0 || !loaded_fits {
        return None;
    }
    let (cols, rows) = editor.dimensions();
    let mut body = Frame::new(cols, rows);
    let mut wraps = vec![false; usize::from(rows)];
    layout::render_startup_body_at(editor, &mut body, &mut wraps, old);
    Some((body, wraps))
}
pub struct StartupRedraw {
    pub body: Frame,
    pub clear_from: Option<(u16, u16)>,
    writes: Vec<bool>,
}

impl StartupRedraw {
    pub fn writes_cell(&self, col: u16, row: u16) -> bool {
        let index = usize::from(row) * usize::from(self.body.dimensions().0) + usize::from(col);
        self.writes.get(index).copied().unwrap_or_default()
    }
}

/// Keep Native's logical screen cache separate from the cooked terminal contents.
pub fn render_startup_buffer_update(
    editor: &Editor,
    frame: &mut Frame,
    previous_body: Option<&Frame>,
) -> StartupRedraw {
    let (cols, rows) = frame.dimensions();
    let mut body = Frame::new(cols, rows);
    if let Some(previous) = previous_body {
        let mut wraps = vec![false; usize::from(rows)];
        layout::render_startup_body(editor, &mut body, &mut wraps);
        let mut writes = vec![false; usize::from(rows) * usize::from(cols)];
        let end = startup_body_changes(&body, previous, &wraps, |col, row, cell| {
            frame.set_cell(col, row, cell);
            writes[usize::from(row) * usize::from(cols) + usize::from(col)] = true;
        });
        // Before termcap, msg_clr_eos clears at the last physical output cursor.
        if let Some((column, first)) = end {
            for row in first..rows {
                for col in if row == first { column } else { 0 }..cols {
                    frame.set_cell(col, row, Cell::default());
                }
            }
        }
        return StartupRedraw {
            body,
            clear_from: end,
            writes,
        };
    }
    let mut wraps = vec![false; usize::from(rows)];
    layout::render_startup_body(editor, &mut body, &mut wraps);
    let gutter = editor.presentation_number_gutter_width();
    let mut output_cursor = None;
    for row in 0..rows.saturating_sub(1) {
        if body
            .cell(0, row)
            .is_some_and(|cell| cell.style == Style::EndOfBuffer)
        {
            for col in 0..cols {
                frame.set_cell(col, row, body.cell(col, row).unwrap().clone());
            }
            output_cursor = Some((cols, row));
            continue;
        }
        for col in 0..cols {
            let cell = body.cell(col, row).unwrap();
            if col >= gutter && *cell == Cell::default() {
                continue;
            }
            if cell.width > 0 {
                if let Some((previous_col, previous_row)) = output_cursor
                    && previous_col < cols
                {
                    let from = if previous_row == row { previous_col } else { 0 };
                    let movement = usize::from(row - previous_row) * 2;
                    // Native's blank initial screen cache is unaware of cooked output.
                    // windgoto writes cached blanks only when its cost is below 7.
                    if movement + usize::from(col.saturating_sub(from)) < 7 {
                        for gap in from..col {
                            frame.set_cell(gap, row, Cell::default());
                        }
                    }
                }
                output_cursor = Some((col + cell.width, row));
            }
            frame.set_cell(col, row, cell.clone());
        }
    }
    frame.set_cursor(body.cursor());
    StartupRedraw {
        body,
        clear_from: None,
        writes: Vec::new(),
    }
}

fn startup_body_changes(
    body: &Frame,
    previous: &Frame,
    wraps: &[bool],
    mut changed: impl FnMut(u16, u16, Cell),
) -> Option<(u16, u16)> {
    let (cols, rows) = body.dimensions();
    let mut end = None;
    let old_rows = previous.dimensions().1;
    let mut wrapped_from_previous = false;
    let blank = Cell::default();
    let viewport_moved = body.startup_viewport != previous.startup_viewport;
    for row in 0..rows.saturating_sub(1) {
        if viewport_moved && body.overflow_rows.contains(&row) {
            // A moved viewport redraws the incomplete-line markers even if
            // they occupy the same cells in the old logical screen.
            for col in 0..cols {
                let mut cell = startup_cached_cell(body, col, row);
                cell.style = Style::EndOfBuffer;
                changed(col, row, cell);
            }
            end = Some((cols, row));
            continue;
        }
        let old_row = i32::from(row) + i32::from(old_rows) - i32::from(rows);
        let last_text = (0..cols)
            .rfind(|&col| startup_cached_cell(body, col, row) != blank)
            .map_or(0, |col| col + 1);
        let mut row_changed = false;
        let mut written_until = None;
        let mut erased_tail = false;
        for col in 0..cols {
            let cell = startup_cached_cell(body, col, row);
            let old = if old_row >= 0 {
                startup_cached_cell(previous, col, old_row as u16)
            } else {
                Cell::default()
            };
            let forced = col == 0 && wrapped_from_previous;
            if old != cell || forced {
                if cell.width > 0 {
                    row_changed = true;
                    if col >= last_text && !forced {
                        // Clearing the tail moves to the first dirty blank and uses EL.
                        if !erased_tail {
                            end = Some((col, row));
                            erased_tail = true;
                        }
                    } else {
                        if let Some((start, style)) = written_until
                            && col.saturating_sub(start) < 7
                            && (start..col).all(|x| {
                                let gap = startup_cached_cell(body, x, row);
                                gap.width == 1
                                    && gap.style == style
                                    && gap.native_codepoint.is_none()
                                    && gap.text.is_ascii()
                            })
                        {
                            // A short cursor move writes through the cached cells.
                            for x in start..col {
                                changed(x, row, startup_cached_cell(body, x, row));
                            }
                        }
                        let stop = col + cell.width;
                        written_until = Some((stop, cell.style));
                        end = Some((stop, row));
                    }
                }
                changed(col, row, cell);
            }
        }
        wrapped_from_previous = row_changed
            && wraps[usize::from(row)]
            && row + 1 < rows - 1
            && body.cell(cols - 1, row).is_some_and(|last| last.width == 1)
            && body.cell(0, row + 1).is_some_and(|next| next.width != 2);
        if wrapped_from_previous {
            // Writing the right edge twice establishes a terminal wrap. Vim then
            // invalidates the next row's first cell in the logical cache.
            changed(cols - 1, row, startup_cached_cell(body, cols - 1, row));
            end = Some((cols, row));
        }
    }
    end
}

fn startup_cached_cell(frame: &Frame, col: u16, row: u16) -> Cell {
    let Some(mut cell) = frame.cell(col, row).cloned() else {
        return Cell::default();
    };
    if frame
        .cell(0, row)
        .is_some_and(|cell| cell.style == Style::EndOfBuffer)
    {
        cell.style = Style::EndOfBuffer;
    }
    cell
}

fn render_history_output(editor: &Editor, frame: &mut Frame) {
    if let Some(output) = editor.history_output() {
        render_history_output_value(editor, frame, output, None);
    } else if let Some(output) = editor.retained_file_report_output() {
        let cursor = frame.cursor();
        render_history_output_value(editor, frame, output, None);
        let tail = editor.retained_file_report_input_tail();
        if editor.command_line().is_some() || tail.is_some() {
            let (cols, rows) = frame.dimensions();
            let available = editor.retained_file_report_search_rows().unwrap_or(1);
            for row in rows.saturating_sub(available as u16)..rows {
                for col in 0..cols {
                    frame.set_cell(col, row, Cell::default());
                }
            }
            if let Some((reserved, column)) = tail {
                let empty = CommandLineEcho::default();
                let echo = editor.completed_command_line_echo().unwrap_or(&empty);
                render_command_line_echo(echo, frame, reserved, 0);
                frame.set_cursor(rows.checked_sub(1).map(|row| (column, row)));
            } else {
                render_status(editor, frame);
            }
        } else if !editor.retains_file_report_prompt() {
            if editor.status_line_rows() == 0 {
                layout::render_ruler(editor, frame, false);
            }
            frame.set_cursor(cursor);
        }
    }
}
fn render_history_output_value(
    editor: &Editor,
    frame: &mut Frame,
    output: &rv_engine::HistoryOutput,
    heading: Option<&[Cell]>,
) {
    let (cols, rows) = frame.dimensions();
    if cols == 0 || rows == 0 {
        return;
    }
    if output.starts_on_blank_screen() || output.ends_on_blank_screen() {
        *frame = Frame::new(cols, rows);
        let prompt = output.wrapped_prompt(cols);
        let count = output.shown() + prompt.len();
        let start = count.saturating_sub(usize::from(rows));
        let top = if output.ends_on_blank_screen() {
            usize::from(rows).saturating_sub(count)
        } else {
            0
        };
        for (row, line) in output.lines()[..output.shown()]
            .iter()
            .chain(prompt.iter())
            .skip(start)
            .enumerate()
        {
            render_highlighted_history_line(
                frame,
                (top + row) as u16,
                line,
                editor.ambiwidth(),
                &output.highlights_on_line(start + row),
            );
        }
        if prompt.len() > 1 && prompt.last().is_some_and(String::is_empty) {
            frame.set_pending_wrap_cursor((top + count - start).saturating_sub(2) as u16);
        } else {
            let column = prompt
                .last()
                .map_or(0, |line| editor.ambiwidth().width(line));
            frame.set_cursor(Some((
                column.min(usize::from(cols - 1)) as u16,
                (top + count - start - 1) as u16,
            )));
        }
        frame.set_cursor_base_style(Style::Normal);
        return;
    }
    let prompt_lines = if output.more() {
        vec![output.prompt().to_owned()]
    } else {
        output.wrapped_prompt(cols)
    };
    let prompt_height = prompt_lines.len().min(usize::from(rows)).max(1);
    let padding = output
        .minimum_scroll()
        .min(usize::from(rows - 1))
        .saturating_sub(output.shown())
        .min(usize::from(rows) - prompt_height);
    let prompt_row = usize::from(rows) - prompt_height - padding;
    if output.opening_file_report() {
        *frame = Frame::new(cols, rows);
    }
    let shift = (output.shown() + padding + prompt_height - 1).min(usize::from(rows));
    for row in 0..usize::from(rows) {
        for col in 0..cols {
            let cell = if row + shift < usize::from(rows) {
                frame
                    .cell(col, (row + shift) as u16)
                    .cloned()
                    .unwrap_or_default()
            } else {
                Cell::default()
            };
            frame.set_cell(col, row as u16, cell);
        }
    }
    let capacity = prompt_row;
    let start = output.shown().saturating_sub(capacity);
    let first_row = capacity - (output.shown() - start);
    for (index, line) in output.lines()[start..output.shown()].iter().enumerate() {
        if start == 0
            && index == 0
            && let Some(heading) = heading
        {
            for (column, cell) in heading.iter().enumerate() {
                frame.set_cell(column as u16, first_row as u16, cell.clone());
            }
            continue;
        }
        render_highlighted_history_line(
            frame,
            (first_row + index) as u16,
            line,
            editor.ambiwidth(),
            &output.highlights_on_line(start + index),
        );
    }
    if start == 0
        && let Some(echo) = output.message_echo()
        && let Some(line) = output.raw_lines().first()
    {
        restore_c1_echo(frame, first_row as u16, line, echo, 0, editor.ambiwidth());
    }
    let skipped = prompt_lines.len().saturating_sub(prompt_height);
    for (index, line) in prompt_lines.iter().skip(skipped).enumerate() {
        render_history_line(frame, (prompt_row + index) as u16, line, editor.ambiwidth());
    }
    if padding > 0 && output.file_report_prompt_cursor_at_bottom() {
        frame.set_cursor(Some((0, rows - 1)));
    } else if prompt_lines.len() > 1 && prompt_lines.last().is_some_and(String::is_empty) {
        frame.set_pending_wrap_cursor((prompt_row + prompt_height).saturating_sub(2) as u16);
    } else {
        let width = prompt_lines
            .last()
            .map_or(0, |line| editor.ambiwidth().width(line));
        let row = (prompt_row + prompt_height - 1) as u16;
        if output.is_completion_listing() && output.more() && width >= usize::from(cols) {
            frame.set_pending_wrap_cursor(row);
        } else {
            frame.set_cursor(Some((width.min(usize::from(cols - 1)) as u16, row)));
        }
    }
    frame.set_cursor_base_style(Style::Normal);
}
fn render_history_line(frame: &mut Frame, row: u16, line: &str, ambiwidth: rv_engine::Ambiwidth) {
    render_highlighted_history_line(frame, row, line, ambiwidth, &[]);
}

fn render_highlighted_history_line(
    frame: &mut Frame,
    row: u16,
    line: &str,
    ambiwidth: rv_engine::Ambiwidth,
    highlights: &[rv_engine::MessageHighlight],
) {
    let (cols, _) = frame.dimensions();
    for col in 0..cols {
        frame.set_cell(col, row, Cell::default());
    }
    let mut col = 0;
    for cell in history_line_cells(line, cols, ambiwidth, highlights) {
        let width = cell.width;
        put_history_cell(frame, col, row, cell);
        col += width;
    }
}

/// The highlight Vim gives a whole message line, judged from its text.
///
/// Vim colors a message by the call that produced it: `emsg()` uses ErrorMsg,
/// warnings WarningMsg, and the hit-enter and more prompts MoreMsg/Question.
/// rust-vim's messages keep Vim's numbered texts, so the number identifies the
/// kind: `E123:` (optionally after a quoted file name, as in
/// `"name" E212: ...`) is an error and `W10:` a warning.
pub fn message_line_style(line: &str) -> Style {
    fn numbered(text: &str, letter: char) -> bool {
        let Some(rest) = text.strip_prefix(letter) else {
            return false;
        };
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && rest[digits..].starts_with(':')
    }
    let unquoted = line
        .strip_prefix('"')
        .and_then(|rest| rest.find("\" ").map(|end| &rest[end + 2..]))
        .unwrap_or(line);
    if numbered(line, 'E') || numbered(unquoted, 'E') || line == "Interrupted" {
        Style::ErrorMessage
    } else if numbered(line, 'W')
        || numbered(unquoted, 'W')
        || line.starts_with("search hit BOTTOM, continuing at TOP")
        || line.starts_with("search hit TOP, continuing at BOTTOM")
    {
        Style::WarningMessage
    } else if line.starts_with("Press ENTER or type command to continue")
        || line.starts_with("Interrupt: Press ENTER or type command to continue")
        || line.starts_with("-- More --")
        || (line.starts_with("replace with ") && line.ends_with(" (y/n/a/q/l/^E/^Y)?"))
    {
        Style::MessagePrompt
    } else {
        Style::Normal
    }
}

pub fn history_line_cells<'a>(
    line: &'a str,
    cols: u16,
    ambiwidth: rv_engine::Ambiwidth,
    highlights: &'a [rv_engine::MessageHighlight],
) -> impl Iterator<Item = Cell> + 'a {
    let line_style = message_line_style(line);
    let mut col = 0;
    line.grapheme_indices(true).map_while(move |(byte, glyph)| {
        let width = ambiwidth.width(glyph) as u16;
        if col + width > cols {
            return None;
        }
        col += width;
        Some(history_cell(glyph, width, byte, highlights, line_style))
    })
}

fn history_cell(
    glyph: &str,
    width: u16,
    byte: usize,
    highlights: &[rv_engine::MessageHighlight],
    line_style: Style,
) -> Cell {
    let mut cell = Cell::new(glyph, width);
    cell.style = line_style;
    if let Some(highlight) = highlights
        .iter()
        .find(|highlight| highlight.display.contains(&byte))
    {
        cell.style = match highlight.style {
            rv_engine::MessageStyle::Title => Style::MessageTitle,
            rv_engine::MessageStyle::SpecialKey => Style::SpecialKey,
            rv_engine::MessageStyle::Syntax(kind) => Style::Syntax(kind),
        };
    }
    cell
}

fn put_history_cell(frame: &mut Frame, col: u16, row: u16, cell: Cell) {
    let (width, style) = (cell.width, cell.style);
    frame.set_cell(col, row, cell);
    for offset in 1..width {
        let mut continuation = Cell::new("", 0);
        continuation.style = style;
        frame.set_cell(col + offset, row, continuation);
    }
}

fn restore_c1_echo(
    frame: &mut Frame,
    row: u16,
    text: &str,
    echo: &[rv_engine::CommandLineEchoCell],
    mut column: usize,
    ambiwidth: rv_engine::Ambiwidth,
) {
    let (cols, _) = frame.dimensions();
    for glyph in text.graphemes(true) {
        if matches!(glyph.chars().next(), Some('\u{80}'..='\u{9f}')) {
            let end = (column + 2).min(usize::from(cols));
            // Raw C1 advances the terminal cursor without replacing old cells.
            for cell in echo
                .iter()
                .filter(|cell| cell.column >= column && cell.column + cell.width <= end)
            {
                frame.set_cell(
                    cell.column as u16,
                    row,
                    Cell::new(&cell.text, cell.width as u16),
                );
                for offset in 1..cell.width {
                    frame.set_cell((cell.column + offset) as u16, row, Cell::new("", 0));
                }
            }
            column += 2;
        } else if !glyph.chars().any(char::is_control) {
            column += ambiwidth.width(glyph);
        }
        if column >= usize::from(cols) {
            break;
        }
    }
}

fn render_file_change_prompt(editor: &Editor, frame: &mut Frame, warning: &str) {
    const CHOICE: &str = "[O]K, (L)oad File:";
    let (cols, rows) = frame.dimensions();
    if rows == 0 || cols == 0 {
        return;
    }
    let mut lines = editor.startup_message_rows(&warning.into());
    if let Some(code) = warning
        .get(..3)
        .filter(|code| matches!(*code, "W11" | "W12"))
    {
        lines.extend(
            editor.startup_message_rows(&format!("See \":help {code}\" for more info.").into()),
        );
    }
    lines.push(CHOICE.into());
    let shown = lines.len().min(usize::from(rows));
    for (index, line) in lines[lines.len() - shown..].iter().enumerate() {
        render_history_line(
            frame,
            rows - shown as u16 + index as u16,
            line,
            editor.ambiwidth(),
        );
    }
    frame.set_cursor(Some(((CHOICE.len() as u16).min(cols - 1), rows - 1)));
    frame.set_cursor_base_style(Style::Normal);
}

fn render_readonly_messages(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = frame.dimensions();
    let mut lines = Vec::new();
    lines.extend(
        editor
            .readonly_line_messages()
            .iter()
            .map(rv_engine::MessageLine::display),
    );
    if let Some(command) = editor.readonly_warning_command() {
        lines.push(command);
    }
    if let Some(diagnostic) = editor.readonly_read_diagnostic() {
        lines.push(diagnostic);
    }
    if !editor.readonly_read_report_complete() {
        lines.push(rv_engine::READONLY_WARNING);
    }
    if let Some(ack) = editor.message_acknowledgement() {
        if let Some(messages) = editor.readonly_history_message_lines() {
            lines.extend(messages.iter().map(rv_engine::MessageLine::display));
        } else {
            lines.push(editor.message().unwrap_or(""));
        }
        lines.push(
            if ack == rv_engine::MessageAcknowledgement::ReadonlyInterrupt {
                "Interrupt: Press ENTER or type command to continue"
            } else {
                "Press ENTER or type command to continue"
            },
        );
    } else if let Some(messages) = editor.pending_readonly_history_messages() {
        lines.extend(messages);
    }
    let shift = rows.min(lines.len() as u16 - 1);
    for row in 0..rows {
        for col in 0..cols {
            let cell = if row + shift < rows {
                frame.cell(col, row + shift).cloned().unwrap_or_default()
            } else {
                Cell::default()
            };
            frame.set_cell(col, row, cell);
        }
    }
    let shown = usize::from(rows).min(lines.len());
    for (index, line) in lines[lines.len() - shown..].iter().enumerate() {
        render_history_line(
            frame,
            rows - shown as u16 + index as u16,
            line,
            editor.ambiwidth(),
        );
    }
    if cols > 0 && rows > 0 {
        frame.set_cursor(Some((
            (lines.last().unwrap().len() as u16).min(cols - 1),
            rows - 1,
        )));
    }
}

fn insert_mode_label(editor: &Editor) -> &'static str {
    if editor.replace_mode_active() {
        if editor.paste_enabled() {
            "-- REPLACE (paste) --"
        } else {
            "-- REPLACE --"
        }
    } else if editor.paste_enabled() {
        "-- INSERT (paste) --"
    } else {
        "-- INSERT --"
    }
}

/// Text of the mode announcement, including macro recording if active.
pub fn mode_message(editor: &Editor) -> Option<std::borrow::Cow<'static, str>> {
    mode_message_spans(editor).map(|spans| match spans.as_slice() {
        [(text, _)] => text.clone(),
        spans => spans
            .iter()
            .map(|(text, _)| text.as_ref())
            .collect::<String>()
            .into(),
    })
}

/// The mode announcement split into its highlighted parts: the mode itself in
/// ModeMsg, Insert completion progress in Vim's colors, and macro recording.
pub fn mode_message_spans(editor: &Editor) -> Option<Vec<(std::borrow::Cow<'static, str>, Style)>> {
    if !editor.show_mode() {
        return None;
    }
    if !editor.insert_escape_preview()
        && let Some((title, state)) = editor.insert_completion_status()
    {
        use rv_engine::InsertCompletionState;
        let (extra, style) = match state {
            InsertCompletionState::Match(index, count) => (
                format!("match {index} of {count}").into(),
                Style::MessagePrompt,
            ),
            InsertCompletionState::OnlyMatch => ("The only match".into(), Style::Normal),
            InsertCompletionState::BackAtOriginal => {
                ("Back at original".into(), Style::WarningMessage)
            }
            InsertCompletionState::NotFound => ("Pattern not found".into(), Style::ErrorMessage),
        };
        let mut spans = vec![
            (title.into(), Style::ModeMessage),
            (" ".into(), Style::Normal),
            (extra, style),
        ];
        if let Some(recording) = editor.recording_message() {
            spans.push((recording.to_owned().into(), Style::ModeMessage));
        }
        return Some(spans);
    }
    let (label, separator) = match editor.mode() {
        rv_engine::Mode::Insert if !editor.insert_escape_preview() => {
            (insert_mode_label(editor), "")
        }
        rv_engine::Mode::Visual { kind, .. } => {
            let label = if kind == rv_engine::VisualKind::Line {
                "-- VISUAL LINE --"
            } else {
                "-- VISUAL --"
            };
            (label, " ")
        }
        _ => return None,
    };
    Some(match editor.recording_message() {
        Some(recording) => vec![(
            format!("{label}{separator}{recording}").into(),
            Style::ModeMessage,
        )],
        None => vec![(label.into(), Style::ModeMessage)],
    })
}

fn render_status(editor: &Editor, frame: &mut Frame) {
    if editor.readonly_messages_active() {
        render_readonly_messages(editor, frame);
        return;
    }
    let (cols, rows) = frame.dimensions();
    if editor.insert_escape_preview()
        && editor.cursor().1 > 0
        && cols > 0
        && let Some((mut x, mut y)) = frame.cursor()
    {
        if x > 0 {
            x -= 1;
        } else if y > 0 {
            y -= 1;
            x = cols - 1;
        }
        if x > 0 && frame.cell(x, y).is_some_and(|cell| cell.width == 0) {
            x -= 1;
        }
        frame.set_cursor(Some((x, y)));
    }
    let command_echo = editor.command_line_text().map(|text| {
        let mut echo = rv_engine::CommandLineEcho::snapshot_text_with_ambiwidth(
            editor.command_line_prompt(),
            text,
            cols,
            editor.ambiwidth(),
        );
        echo.cursor = Some(editor.command_line_cursor_column());
        echo
    });
    if let Some(echo) = editor.command_line_echo().or(command_echo.as_ref()) {
        render_command_line_echo_at(
            echo,
            frame,
            editor.command_line_display_rows(),
            editor.completion_body_scroll(),
            editor.retained_file_report_search_rows().unwrap_or(1),
        );
        if echo.cursor_after_body_redraw() {
            position_after_body_redraw(frame, editor.presentation_number_gutter_width());
        }
        return;
    }
    if let Some(echo) = editor.substitution_prompt_echo() {
        let prompt_rows = echo.rows(cols);
        render_command_line_echo(echo, frame, prompt_rows, 0);
        // Vim asks "replace with ...?" in its Question highlight.
        for row in rows.saturating_sub(prompt_rows as u16)..rows {
            for col in 0..cols {
                if let Some(cell) = frame.cell(col, row)
                    && cell.style == Style::Normal
                    && !(cell.width == 1 && cell.text == " ")
                {
                    let mut cell = cell.clone();
                    cell.style = Style::MessagePrompt;
                    frame.set_cell(col, row, cell);
                }
            }
        }
        return;
    }
    if let Some(echo) = editor.file_message_echo() {
        render_command_line_echo(echo, frame, echo.rows(cols), 0);
        return;
    }
    let insert_label = insert_mode_label(editor);
    let show_mode = editor.show_mode();
    let prefix_insert_warning = show_mode && editor.readonly_insert_warning_visible();
    let status = editor.presentation_message().map(|message| {
        let mut text = String::new();
        for c in message.chars() {
            match c {
                // Native's raw C1 termcode labels occupy two blank cells.
                '\u{80}'..='\u{9f}' => text.push_str("  "),
                c if !c.is_control() => text.push(c),
                _ => {}
            }
        }
        if prefix_insert_warning {
            text.insert(0, ' ');
            text.insert_str(0, insert_label);
        }
        match editor.message_acknowledgement() {
            Some(rv_engine::MessageAcknowledgement::Continue) => text.push_str("（Enterで続行）"),
            Some(rv_engine::MessageAcknowledgement::Quit) => text.push_str("（Enterで終了）"),
            None
            | Some(
                rv_engine::MessageAcknowledgement::ReadonlyInterrupt
                | rv_engine::MessageAcknowledgement::ReadonlySubstitute
                | rv_engine::MessageAcknowledgement::ReadonlyHistory,
            ) => {}
        }
        text
    });
    let mode_spans = mode_message_spans(editor);
    let mode = mode_message(editor);
    let recording = if mode.is_none() {
        editor.recording_message()
    } else {
        None
    };
    let content = editor
        .command_line()
        .map(|text| (editor.command_line_prompt(), text, true))
        .or_else(|| {
            status
                .as_deref()
                .map(|text| ("", text, !editor.message_keeps_text_cursor()))
        })
        .or_else(|| mode.as_deref().map(|text| ("", text, false)))
        .or_else(|| recording.as_deref().map(|text| ("", text, false)));
    // Highlighted byte ranges of the shown text: Vim's ModeMsg (bold) for the
    // mode and recording indicators, and the severity of a message (ErrorMsg,
    // WarningMsg, prompts) for the message itself.
    let spans: Vec<(std::ops::Range<usize>, Style)> = if editor.command_line().is_some() {
        Vec::new()
    } else if let Some(text) = status.as_deref() {
        let label = if prefix_insert_warning {
            insert_label.len()
        } else {
            0
        };
        let message = text.len().min(label + usize::from(label > 0));
        vec![
            (0..label, Style::ModeMessage),
            (message..text.len(), message_line_style(&text[message..])),
        ]
    } else if let Some(spans) = &mode_spans {
        let mut start = 0;
        spans
            .iter()
            .map(|(text, style)| {
                start += text.len();
                (start - text.len()..start, *style)
            })
            .collect()
    } else if let Some(text) = recording.as_deref() {
        vec![(0..text.len(), Style::ModeMessage)]
    } else {
        Vec::new()
    };
    if let Some((prompt, command, cursor_at_status)) = content.filter(|_| cols > 0 && rows > 0) {
        let row = rows - 1;
        let mut col = 0;
        if !prompt.is_empty() {
            frame.set_cell(0, row, Cell::new(prompt, 1));
            col = 1;
        }
        for (byte, grapheme) in command.grapheme_indices(true) {
            let width = editor.ambiwidth().width(grapheme) as u16;
            if width == 0 || col + width > cols {
                break;
            }
            let style = spans
                .iter()
                .find(|(range, _)| range.contains(&byte))
                .map_or(Style::Normal, |&(_, style)| style);
            let mut cell = Cell::new(grapheme, width);
            cell.style = style;
            frame.set_cell(col, row, cell);
            for offset in 1..width {
                let mut continuation = Cell::new("", 0);
                continuation.style = style;
                frame.set_cell(col + offset, row, continuation);
            }
            col += width;
        }
        if editor.command_line().is_none()
            && let Some(message) = editor.message()
            && let Some(echo) = editor.text_cursor_message_echo()
        {
            let prefix = if prefix_insert_warning {
                insert_label.len() + 1
            } else {
                0
            };
            restore_c1_echo(frame, row, message, echo, prefix, editor.ambiwidth());
        }
        if cursor_at_status {
            frame.set_cursor(Some((col.min(cols - 1), row)));
        }
    } else if let Some(echo) = editor.completed_command_line_echo() {
        render_command_line_echo(echo, frame, 1, 0);
    }
    if (editor.filter_preparation_is_pending() || editor.substitution_prompt_is_silent())
        && cols > 0
        && rows > 0
    {
        frame.set_cursor(Some((0, rows - 1)));
    }
}

fn position_after_body_redraw(frame: &mut Frame, number_gutter: u16) {
    let (cols, rows) = frame.dimensions();
    for row in (0..rows.saturating_sub(1)).rev() {
        if frame.display_style(0, row) == Some(Style::EndOfBuffer) {
            frame.set_pending_wrap_cursor(row);
            return;
        }
        let last = (0..cols).rev().find_map(|col| {
            let cell = frame.cell(col, row).unwrap();
            (cell.width > 0
                && (cell.width != 1
                    || cell.text != " "
                    || cell.style != Style::Normal
                    || cell.native_codepoint.is_some()))
            .then_some(col + cell.width)
        });
        if let Some(end) = last {
            // Screen clearing paints only occupied cells and the number gutter.
            let end = end.max(number_gutter).min(cols);
            if end == cols {
                frame.set_pending_wrap_cursor(row);
            } else {
                frame.set_cursor(Some((end, row)));
            }
            return;
        }
    }
    frame.set_cursor(Some((0, 0)));
}

fn render_command_line_echo(
    echo: &CommandLineEcho,
    frame: &mut Frame,
    reserved: usize,
    extra_scroll: usize,
) {
    render_command_line_echo_at(echo, frame, reserved, extra_scroll, 1);
}

fn render_command_line_echo_at(
    echo: &CommandLineEcho,
    frame: &mut Frame,
    reserved: usize,
    extra_scroll: usize,
    available: usize,
) {
    let (cols, rows) = frame.dimensions();
    if cols == 0 || rows == 0 {
        return;
    }
    let reserved = reserved.min(usize::from(rows)).max(1);
    let available = available.min(usize::from(rows)).max(1);
    let shift = (reserved.saturating_sub(available) + extra_scroll).min(usize::from(rows));
    if shift > 0 {
        for row in 0..usize::from(rows) {
            for col in 0..cols {
                let cell = if row + shift < usize::from(rows) {
                    frame
                        .cell(col, (row + shift) as u16)
                        .cloned()
                        .unwrap_or_default()
                } else {
                    Cell::default()
                };
                frame.set_cell(col, row as u16, cell);
            }
        }
    }
    let start_row = usize::from(rows) - reserved.max(available);
    let capacity = reserved * usize::from(cols);
    let display_end = capacity - usize::from(!echo.completed_first_row());
    for cell in &echo.cells {
        if cell.column + cell.width > display_end {
            continue;
        }
        let row = start_row + cell.column / usize::from(cols);
        let col = (cell.column % usize::from(cols)) as u16;
        if row < usize::from(rows) && usize::from(col) + cell.width <= usize::from(cols) {
            let mut displayed = Cell::new(&cell.text, cell.width as u16);
            displayed.native_codepoint = cell.native_codepoint;
            frame.set_cell(col, row as u16, displayed);
            for offset in 1..cell.width {
                frame.set_cell(col + offset as u16, row as u16, Cell::new("", 0));
            }
        }
    }
    if let Some(column) = echo.cursor {
        let column = column.min(capacity - 1);
        let row = start_row + column / usize::from(cols);
        frame.set_cursor(Some(((column % usize::from(cols)) as u16, row as u16)));
    }
}

#[cfg(test)]
mod frame_clone_tests {
    use super::*;

    fn sample(cols: u16, rows: u16, seed: u16) -> Frame {
        let mut frame = Frame::new(cols, rows);
        for row in 0..rows {
            for col in 0..cols {
                let text = match (col + row + seed) % 4 {
                    0 => "あ".to_owned(),
                    1 => String::new(),
                    2 => "e\u{301}".repeat(usize::from(seed % 3 + 1)),
                    _ => format!("{col}"),
                };
                let mut cell = Cell::new(text, (col + seed) % 3);
                cell.native_codepoint = seed.is_multiple_of(2).then_some(u32::from(col));
                cell.style = if row % 2 == 0 {
                    Style::Visual
                } else {
                    Style::Search
                };
                frame.set_cell(col, row, cell);
            }
        }
        frame.set_cursor(Some((seed % cols.max(1), 0)));
        frame.set_cursor_base_style(Style::CursorLine);
        frame.set_preserve_on_resize(seed % 2 == 1);
        frame
    }

    #[test]
    fn clone_from_and_store_in_match_clone() {
        let frames = [
            sample(80, 24, 0),
            sample(80, 24, 1),
            sample(10, 3, 2),
            sample(120, 40, 3),
            Frame::new(0, 0),
        ];
        for source in &frames {
            assert_eq!(&source.clone(), source);
            for target in &frames {
                let mut reused = target.clone();
                reused.clone_from(source);
                assert_eq!(&reused, source);
                let mut slot = Some(target.clone());
                source.store_in(&mut slot);
                assert_eq!(slot.as_ref(), Some(source));
            }
            let mut empty = None;
            source.store_in(&mut empty);
            assert_eq!(empty.as_ref(), Some(source));
        }
    }

    #[test]
    fn reset_for_body_matches_a_new_frame() {
        for (cols, rows) in [(80, 24), (10, 3), (120, 40), (0, 0), (1, 1)] {
            for seed in 0..4 {
                for track in [false, true] {
                    let mut frame = sample([80, 10, 120, 0][usize::from(seed)], 24, seed);
                    frame.scroll_rows(i32::from(seed) - 1);
                    frame.set_pending_wrap_cursor(0);
                    frame.track_syntax_viewports(track);
                    frame.startup_viewport = Some((1, 2));
                    frame.overflow_rows = 3..5;
                    frame.wrapped_rows.fill(true);
                    frame.ruler_viewport = Some(4..9);
                    frame.ruler_virtual_column = Some(7);
                    frame
                        .syntax_viewports
                        .push((rv_engine::BufferId::default(), 0..usize::from(seed)));
                    frame.reset_for_body(cols, rows);
                    let mut expected = Frame::new(cols, rows);
                    expected.track_syntax_viewports(track);
                    assert_eq!(frame, expected, "{cols}x{rows} seed={seed} track={track}");
                    assert_eq!(frame.collect_syntax_viewports, track);
                }
            }
        }
    }
}
