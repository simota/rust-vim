use crate::Editor;
use rv_core::ByteText;
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ShellAckCommand {
    Ex,
    Search,
    RetainedSearch,
    Error,
}

#[derive(Clone, PartialEq, Eq)]
pub struct CommandLineEchoCell {
    pub column: usize,
    pub text: String,
    pub native_codepoint: Option<u32>,
    pub width: usize,
}

#[derive(Clone, PartialEq, Eq)]
struct NativeCell {
    display: CommandLineEchoCell,
    special: bool,
    message: bool,
}
impl NativeCell {
    fn blank(&self) -> bool {
        self.display.text == " "
            && self.display.width == 1
            && self.display.native_codepoint.is_none()
            && !self.special
            && !self.message
    }
}
#[derive(Default, Clone)]
struct NativeScreen {
    message: bool,
    logical: std::collections::BTreeMap<usize, NativeCell>,
    cached_cursor: Option<(usize, usize)>,
    physical_cursor: usize,
}
fn paint_cell(cells: &mut Vec<CommandLineEchoCell>, cell: CommandLineEchoCell) {
    let start = cells.partition_point(|old| old.column + old.width <= cell.column);
    let end = cells.partition_point(|old| old.column < cell.column + cell.width);
    cells.splice(start..end, std::iter::once(cell));
}
impl NativeScreen {
    fn move_cursor(
        &mut self,
        physical: &mut Vec<CommandLineEchoCell>,
        column: usize,
        columns: u16,
    ) -> usize {
        let columns = usize::from(columns).max(1);
        let target = (column / columns, column % columns);
        if self.cached_cursor != Some(target) {
            if let Some((row, col)) = self.cached_cursor
                && row == target.0
                && let Some(distance @ 1..=6) = target.1.checked_sub(col)
                && self.physical_cursor != column - distance
                && self
                    .logical
                    .range(column - distance..column)
                    .next()
                    .is_none()
            {
                let end = self.physical_cursor + distance;
                for column in self.physical_cursor..end {
                    paint_cell(
                        physical,
                        CommandLineEchoCell {
                            column,
                            text: " ".into(),
                            native_codepoint: None,
                            width: 1,
                        },
                    );
                }
                self.physical_cursor = end;
            } else {
                self.physical_cursor = column;
            }
            self.cached_cursor = Some(target);
        }
        self.physical_cursor
    }
    fn paint(&mut self, physical: &mut Vec<CommandLineEchoCell>, cell: NativeCell, columns: u16) {
        let at = cell.display.column;
        if self
            .logical
            .get(&at)
            .map_or_else(|| cell.blank(), |old| old == &cell)
        {
            return;
        }
        let cols = usize::from(columns).max(1);
        if at % cols + cell.display.width >= cols
            && self
                .cached_cursor
                .is_some_and(|(row, column)| self.physical_cursor != row * cols + column)
            && self
                .logical
                .last_key_value()
                .is_none_or(|(&last, _)| last / cols <= at / cols)
        {
            self.cached_cursor = None;
        }
        self.move_cursor(physical, at, columns);
        let text = &cell.display.text;
        let first = cell
            .display
            .native_codepoint
            .unwrap_or_else(|| text.chars().next().map_or(32, u32::from));
        // The cache advances even when the terminal ignores a legacy encoding.
        if first < 0x200000 {
            if char::from_u32(first).is_some_and(rv_core::is_composing) {
                let index =
                    physical.partition_point(|old| old.column + old.width <= self.physical_cursor);
                if index > 0
                    && physical[index - 1].column + physical[index - 1].width
                        == self.physical_cursor
                {
                    physical[index - 1].text.push_str(text);
                } else {
                    paint_cell(
                        physical,
                        CommandLineEchoCell {
                            column: self.physical_cursor.saturating_sub(1),
                            text: format!(" {text}"),
                            native_codepoint: None,
                            width: 1,
                        },
                    );
                }
            } else {
                let mut painted = cell.display.clone();
                painted.column = self.physical_cursor;
                paint_cell(physical, painted);
                self.physical_cursor += cell.display.width;
            }
        }
        let columns = usize::from(columns).max(1);
        self.cached_cursor = if crate::cells::native_cursor_uncertain(first) {
            None
        } else {
            Some((at / columns, at % columns + cell.display.width))
        };
        let previous = self
            .logical
            .range(..at)
            .next_back()
            .filter(|(_, old)| old.display.column + old.display.width > at)
            .map(|(&key, _)| key);
        if let Some(key) = previous {
            self.logical.remove(&key);
        }
        let end = at + cell.display.width;
        let replaced: Vec<_> = self.logical.range(at..end).map(|(&key, _)| key).collect();
        for key in replaced {
            self.logical.remove(&key);
        }
        if cell.display.width == 2 {
            self.logical.insert(
                at + 1,
                NativeCell {
                    display: CommandLineEchoCell {
                        column: at + 1,
                        text: String::new(),
                        native_codepoint: None,
                        width: 0,
                    },
                    special: cell.special,
                    message: cell.message,
                },
            );
        }
        if !cell.blank() {
            self.logical.insert(at, cell);
        }
    }
    fn clear_from(&mut self, physical: &mut Vec<CommandLineEchoCell>, column: usize, columns: u16) {
        let columns_count = usize::from(columns).max(1);
        let last = self.logical.last_key_value().map_or(column, |(&at, _)| at);
        for row in column / columns_count..=last / columns_count {
            let begin = column.max(row * columns_count);
            let end = (row + 1) * columns_count;
            let wide = self
                .logical
                .range(..begin)
                .next_back()
                .filter(|(_, cell)| {
                    cell.display.width > 1 && cell.display.column + cell.display.width > begin
                })
                .map(|(&at, _)| at);
            if let Some(at) = wide {
                self.paint(
                    physical,
                    NativeCell {
                        display: CommandLineEchoCell {
                            column: at,
                            text: " ".into(),
                            native_codepoint: None,
                            width: 1,
                        },
                        special: false,
                        message: false,
                    },
                    columns,
                );
            }
            if let Some((&start, _)) = self
                .logical
                .range(begin..end)
                .find(|(_, cell)| !cell.blank())
            {
                // screen_fill uses term_windgoto unconditionally, skips leading
                // blanks, and invalidates the output-cursor cache after T_CE.
                self.physical_cursor = start;
                self.cached_cursor = None;
                physical.retain(|cell| cell.column + cell.width <= start || cell.column >= end);
            }
            self.logical.retain(|_, cell| {
                cell.display.column + cell.display.width.max(1) <= begin
                    || cell.display.column >= end
            });
        }
    }
}
/// 入力本文とは別の表示済みセル。silent中の編集では古い表示が残る。
#[derive(Default, Clone)]
pub struct CommandLineEcho {
    pub cells: Vec<CommandLineEchoCell>,
    pub cursor: Option<usize>,
    cursor_after_body_redraw: bool,
    position: usize,
    native: Option<NativeScreen>,
    special_output: bool,
    ambiwidth: crate::Ambiwidth,
    scrollback: Option<String>,
    input_overlay: bool,
    completed_first_row: bool,
    silent_normal_error_column: Option<usize>,
}
fn command_display_text(text: &ByteText) -> Cow<'_, str> {
    if !text.has_raw_bytes() {
        return Cow::Borrowed(text.as_str());
    }
    Cow::Owned(
        command_display_runs(text)
            .into_iter()
            .map(|run| run.text)
            .collect(),
    )
}
// Invalid bytes end a native message run; decoded UTF8 aliases do not.
#[derive(Default)]
struct CommandDisplayRun {
    text: String,
    invalid: bool,
    native: Option<u32>,
}
fn command_display_runs(text: &ByteText) -> Vec<CommandDisplayRun> {
    let mut runs = Vec::new();
    let mut plain = String::new();
    let mut at = 0;
    while at < text.len() {
        if let Some((value, length)) = text.raw_utf8_at(at) {
            if value == 0 || value > 0x10ffff {
                if !plain.is_empty() {
                    runs.push(CommandDisplayRun {
                        text: std::mem::take(&mut plain),
                        ..Default::default()
                    });
                }
                runs.push(CommandDisplayRun {
                    text: if value == 0 {
                        "\0".into()
                    } else {
                        "�".into()
                    },
                    native: Some(value),
                    ..Default::default()
                });
            } else if let Some(c) = char::from_u32(value) {
                plain.push(c);
            } else {
                plain.push_str(&format!("<{value:04x}>"));
            }
            at += length;
        } else if let Some(byte) = text.raw_byte_at(at) {
            if !plain.is_empty() {
                runs.push(CommandDisplayRun {
                    text: std::mem::take(&mut plain),
                    ..Default::default()
                });
            }
            runs.push(CommandDisplayRun {
                text: format!("<{byte:02x}>"),
                invalid: true,
                ..Default::default()
            });
            at += text.as_str()[at..].chars().next().unwrap().len_utf8();
        } else {
            let c = text.as_str()[at..].chars().next().unwrap();
            plain.push(c);
            at += c.len_utf8();
        }
    }
    if !plain.is_empty() {
        runs.push(CommandDisplayRun {
            text: plain,
            ..Default::default()
        });
    }
    runs
}
fn text_display_position(
    text: &ByteText,
    mut position: usize,
    columns: u16,
    ambiwidth: crate::Ambiwidth,
) -> usize {
    if !text.has_raw_bytes() {
        return display_position(text.as_str(), position, columns, ambiwidth);
    }
    for run in command_display_runs(text) {
        if run.native == Some(0) {
            position += 4;
        } else {
            position = display_position(&run.text, position, columns, ambiwidth);
        }
    }
    position
}
fn display_grapheme(text: &str) -> Cow<'_, str> {
    let first = text.chars().next().unwrap_or(' ');
    if first.is_ascii_control() {
        let byte = if first == '\n' { 0 } else { first as u8 };
        Cow::Owned(format!("^{}", char::from(byte ^ 0x40)))
    } else if ('\u{80}'..='\u{9f}').contains(&first) {
        Cow::Owned(format!("<{:02x}>", u32::from(first)))
    } else if crate::Ambiwidth::Single.width(text) == 0 {
        Cow::Owned(format!(" {text}"))
    } else {
        Cow::Borrowed(text)
    }
}
fn display_width(text: &str, ambiwidth: crate::Ambiwidth) -> usize {
    text.graphemes(true)
        .map(|glyph| ambiwidth.width(&display_grapheme(glyph)))
        .sum()
}
fn display_position(
    text: &str,
    mut position: usize,
    columns: u16,
    ambiwidth: crate::Ambiwidth,
) -> usize {
    let columns = usize::from(columns).max(1);
    for grapheme in text.graphemes(true) {
        let displayed = display_grapheme(grapheme);
        let width = ambiwidth.width(&displayed);
        if position % columns + width > columns && matches!(displayed, Cow::Borrowed(_)) {
            position += 1;
        }
        position += width;
    }
    position
}
impl CommandLineEcho {
    fn input_column(&self, column: usize, columns: u16) -> usize {
        if !self.input_overlay {
            return column;
        }
        let width = usize::from(columns).max(1);
        let row = (column / width).min(self.rows(columns) - 1);
        row * width + column % width
    }

    pub(super) fn cursor_row(&self, columns: u16) -> usize {
        self.cursor.unwrap_or(0) / usize::from(columns).max(1)
    }

    pub fn message_echo(
        text: &ByteText,
        background: &str,
        columns: u16,
        ambiwidth: crate::Ambiwidth,
    ) -> Self {
        let mut echo = Self::native_snapshot("", &background.into(), columns, ambiwidth);
        echo.repaint_message(text, columns);
        echo
    }
    pub fn repaint_message(&mut self, text: &ByteText, columns: u16) {
        self.paint_message(text, columns, 0, true);
    }
    pub(super) fn overwrite_message(&mut self, text: &ByteText, columns: u16) {
        self.paint_message(text, columns, 0, false);
    }
    fn paint_message(&mut self, text: &ByteText, columns: u16, column: usize, clear_tail: bool) {
        if self.native.is_none() {
            *self =
                Self::native_snapshot("", &self.physical_text().into(), columns, self.ambiwidth);
        }
        self.native.as_mut().expect("native message").message = true;
        self.position = column;
        let text = crate::native_message::native_screen_text(&text.to_bytes());
        if clear_tail {
            self.put_text(&text, columns);
        } else {
            self.paint_text(&text, columns);
        }
        self.move_cursor(self.position, columns);
    }
    pub(crate) fn clear_message(&mut self, columns: u16) {
        if let Some(native) = self.native.as_mut() {
            native.clear_from(&mut self.cells, 0, columns);
        } else {
            self.cells.clear();
        }
        self.position = 0;
    }
    pub fn physical_text(&self) -> String {
        self.physical_text_on(0, 0, usize::MAX)
    }
    pub(super) fn physical_rows(&self, columns: u16) -> impl Iterator<Item = String> + '_ {
        let width = usize::from(columns).max(1);
        (0..self.rows(columns)).map(move |row| {
            let start = row * width;
            self.physical_text_on(start, start, start + width)
        })
    }
    fn physical_text_on(&self, row_start: usize, start: usize, row_end: usize) -> String {
        let mut output = String::new();
        let mut column = row_start;
        let first = self.cells.partition_point(|cell| cell.column < start);
        for cell in self.cells[first..]
            .iter()
            .take_while(|cell| cell.column < row_end)
            .filter(|cell| cell.width != 0)
        {
            output.extend(std::iter::repeat_n(' ', cell.column.saturating_sub(column)));
            output.push_str(&cell.text);
            column = cell.column + cell.width;
        }
        output
    }
    fn listing_echo(&self) -> crate::MessageLine {
        crate::MessageLine::from(self.physical_text()).with_scrollback(self.scrollback.clone())
    }
    pub fn message_display(
        text: &ByteText,
        background: &str,
        columns: u16,
        ambiwidth: crate::Ambiwidth,
    ) -> String {
        let mut echo = Self::native_snapshot("", &background.into(), columns, ambiwidth);
        echo.repaint("", text, columns);
        echo.physical_text()
    }
    fn place(&mut self, cell: CommandLineEchoCell, special: bool, columns: u16) {
        if let Some(native) = self.native.as_mut() {
            native.paint(
                &mut self.cells,
                NativeCell {
                    display: cell,
                    special,
                    message: native.message,
                },
                columns,
            );
        } else {
            paint_cell(&mut self.cells, cell);
        }
    }
    fn put(&mut self, text: &str, columns: u16) {
        for grapheme in text.graphemes(true) {
            let displayed = display_grapheme(grapheme);
            let width = self.ambiwidth.width(&displayed);
            if width == 0 {
                break;
            }
            let first = grapheme.chars().next().unwrap_or(' ');
            let special = self.special_output
                || first.is_ascii_control()
                || ('\u{80}'..='\u{9f}').contains(&first);
            if self.native.is_some()
                && matches!(displayed, Cow::Owned(_))
                && displayed.graphemes(true).count() > 1
            {
                let original = self.special_output;
                self.special_output = special;
                for c in displayed.chars() {
                    self.put(c.encode_utf8(&mut [0; 4]), columns);
                }
                self.special_output = original;
                continue;
            }
            let columns_count = usize::from(columns).max(1);
            if self.position % columns_count + width > columns_count {
                if matches!(displayed, Cow::Owned(_)) {
                    for c in displayed.chars() {
                        self.put(c.encode_utf8(&mut [0; 4]), columns);
                    }
                    continue;
                }
                self.place(
                    CommandLineEchoCell {
                        column: self.position,
                        text: ">".into(),
                        native_codepoint: None,
                        width: 1,
                    },
                    false,
                    columns,
                );
                self.position += 1;
            }
            self.place(
                CommandLineEchoCell {
                    column: self.position,
                    text: displayed.into_owned(),
                    native_codepoint: None,
                    width,
                },
                special,
                columns,
            );
            self.position += width;
        }
    }
    fn move_cursor(&mut self, column: usize, columns: u16) {
        self.cursor = Some(self.native.as_mut().map_or(column, |native| {
            native.move_cursor(&mut self.cells, column, columns)
        }));
    }
    pub fn cursor_after_body_redraw(&self) -> bool {
        self.cursor_after_body_redraw && self.cursor.is_none()
    }
    pub fn completed_first_row(&self) -> bool {
        self.completed_first_row
    }
    pub fn rows(&self, columns: u16) -> usize {
        let last = self
            .cells
            .iter()
            .map(|cell| cell.column + cell.width)
            .max()
            .unwrap_or(0)
            .saturating_sub(1);
        self.cursor.unwrap_or(0).max(last) / usize::from(columns).max(1) + 1
    }
    pub fn snapshot(prompt: &str, text: &str, columns: u16) -> Self {
        Self::snapshot_with_ambiwidth(prompt, text, columns, crate::Ambiwidth::Single)
    }
    pub fn snapshot_with_ambiwidth(
        prompt: &str,
        text: &str,
        columns: u16,
        ambiwidth: crate::Ambiwidth,
    ) -> Self {
        let mut echo = Self {
            ambiwidth,
            ..Self::default()
        };
        echo.put(prompt, columns);
        echo.put(text, columns);
        echo.cursor = Some(echo.position);
        echo
    }
    pub fn snapshot_text_with_ambiwidth(
        prompt: &str,
        text: &ByteText,
        columns: u16,
        ambiwidth: crate::Ambiwidth,
    ) -> Self {
        if !text.has_raw_bytes() {
            return Self::snapshot_with_ambiwidth(prompt, text.as_str(), columns, ambiwidth);
        }
        Self::native_snapshot(prompt, text, columns, ambiwidth)
    }
    fn native_snapshot(
        prompt: &str,
        text: &ByteText,
        columns: u16,
        ambiwidth: crate::Ambiwidth,
    ) -> Self {
        let mut echo = Self {
            ambiwidth,
            native: Some(NativeScreen::default()),
            ..Self::default()
        };
        echo.repaint(prompt, text, columns);
        echo
    }
    fn repaint(&mut self, prompt: &str, text: &ByteText, columns: u16) {
        self.position = 0;
        self.put(prompt, columns);
        let cursor = text_display_position(text, self.position, columns, self.ambiwidth);
        self.put_text(text, columns);
        self.move_cursor(cursor, columns);
    }
    fn put_text(&mut self, text: &ByteText, columns: u16) {
        self.paint_text(text, columns);
        if let Some(native) = self.native.as_mut() {
            native.clear_from(&mut self.cells, self.position, columns);
        } else {
            self.cells.retain(|cell| cell.column < self.position);
        }
    }
    fn paint_text(&mut self, text: &ByteText, columns: u16) {
        let mut after_invalid = false;
        let mut leading_cell = false;
        for part in command_display_runs(text) {
            if (part.invalid || part.native == Some(0)) && leading_cell {
                self.position = self.position.saturating_sub(1);
                leading_cell = false;
            }
            self.special_output = part.invalid;
            let run = part.text;
            let leading = run
                .char_indices()
                .take_while(|(_, c)| rv_core::is_composing(*c))
                .last()
                .map_or(0, |(at, c)| at + c.len_utf8());
            if after_invalid && leading > 0 {
                self.place(
                    CommandLineEchoCell {
                        column: self.position,
                        text: run[..leading].to_owned(),
                        native_codepoint: None,
                        width: 1,
                    },
                    false,
                    columns,
                );
                self.position += 1;
                self.put(&run[leading..], columns);
                leading_cell = true;
            } else if let Some(value) = part.native.filter(|value| *value > 0x10ffff) {
                self.place(
                    CommandLineEchoCell {
                        column: self.position,
                        text: "�".into(),
                        native_codepoint: Some(value),
                        width: 1,
                    },
                    false,
                    columns,
                );
                self.position += 1;
            } else {
                self.put(&run, columns);
            }
            after_invalid = part.invalid;
        }
        if leading_cell {
            self.position = self.position.saturating_sub(1);
        }
        self.special_output = false;
    }
    fn completion_placeholder(&mut self, column: usize, columns: u16) {
        self.position = column;
        self.put("...", columns);
    }
    fn append_text(&mut self, command: &ByteText, start: usize, silent: bool, columns: u16) {
        if command
            .raw_utf8_at(start)
            .is_some_and(|(value, _)| value > 0x10ffff)
        {
            let suffix = command.slice(start..command.len());
            if silent {
                self.position =
                    text_display_position(&suffix, self.position, columns, self.ambiwidth)
                        % usize::from(columns).max(1);
            } else {
                self.put_text(&suffix, columns);
                self.move_cursor(self.position, columns);
            }
            return;
        }
        let display = command_display_text(command);
        let start = if command.has_raw_bytes() {
            command_display_text(&command.slice(0..start)).len()
        } else {
            start
        };
        self.append(&display, start, silent, columns);
    }
    fn append(&mut self, command: &str, start: usize, silent: bool, columns: u16) {
        if start == command.len() {
            return;
        }
        let redraw = command
            .grapheme_indices(true)
            .map(|(byte, _)| byte)
            .take_while(|&byte| byte <= start)
            .last()
            .unwrap_or(start);
        self.position = self
            .position
            .saturating_sub(display_width(&command[redraw..start], self.ambiwidth));
        if silent {
            self.position = (self.position + display_width(&command[redraw..], self.ambiwidth))
                % usize::from(columns).max(1);
        } else {
            self.put(&command[redraw..], columns);
            self.cursor = Some(self.position);
        }
    }
    fn register_prompt(&mut self, columns: u16) {
        let position = self.position;
        self.put("\"", columns);
        self.position = position;
        self.cursor = Some(position);
    }
    fn remove_register_prompt(&mut self) {
        self.cells.retain(|cell| cell.column != self.position);
    }
}
impl Editor {
    pub(super) fn overlay_completion_input_diagnostic(&mut self, message: &str) {
        let mut echo =
            CommandLineEcho::message_echo(&message.into(), "", self.cols, self.ambiwidth());
        echo.native.as_mut().expect("diagnostic echo").message = false;
        echo.input_overlay = true;
        let column = echo.input_column(self.command_line_cursor_column(), self.cols);
        echo.position = column;
        echo.move_cursor(column, self.cols);
        self.command_line_rows = echo.rows(self.cols);
        self.command_line_echo = Some(echo);
    }

    pub fn command_line_cursor_column(&self) -> usize {
        self.command_line.as_ref().map_or(0, |command| {
            let byte = self
                .command_line_cursor
                .unwrap_or(command.len())
                .min(command.len());
            text_display_position(
                &command.slice(0..byte),
                display_width(self.command_line_prompt(), self.ambiwidth()),
                self.cols,
                self.ambiwidth(),
            )
        })
    }
    fn current_command_line_rows(&self) -> usize {
        let Some(command) = self.command_line.as_ref() else {
            return 1;
        };
        self.command_line_echo.as_ref().map_or_else(
            || {
                display_position(
                    &command_display_text(command),
                    display_width(self.command_line_prompt(), self.ambiwidth()),
                    self.cols,
                    self.ambiwidth(),
                ) / usize::from(self.cols).max(1)
                    + 1
            },
            |echo| echo.rows(self.cols),
        )
    }
    pub(super) fn reset_command_line_layout(&mut self) {
        self.command_line_rows = self.current_command_line_rows();
        self.completion_body_scroll = 0;
    }

    pub fn command_line_display_rows(&self) -> usize {
        if self.command_line.is_none() {
            return 1;
        }
        self.command_line_rows
            .max(self.current_command_line_rows())
            .min(usize::from(self.rows).max(1))
    }

    pub fn completion_body_scroll(&self) -> usize {
        self.command_line
            .as_ref()
            .map_or(0, |_| self.completion_body_scroll)
    }

    pub(super) fn scroll_for_completion_placeholder(&mut self) {
        if !self.input_silent {
            self.reserve_command_line_through(self.command_line_cursor_column() + 3);
        }
    }

    pub(super) fn scroll_for_initial_completion_match(
        &mut self,
        span: std::ops::Range<usize>,
        replacement: &ByteText,
    ) -> Option<ByteText> {
        if self.input_silent {
            return None;
        }
        self.scroll_for_completion_placeholder();
        let mut displayed = self.command_line.as_ref().expect("command line").clone();
        let end = span.start + replacement.len();
        displayed.replace_range(span, replacement);
        let ambiwidth = self.ambiwidth();
        let prompt = display_width(self.command_line_prompt(), ambiwidth);
        let cursor = text_display_position(&displayed.slice(0..end), prompt, self.cols, ambiwidth);
        let end = text_display_position(&displayed, prompt, self.cols, ambiwidth);
        self.reserve_command_line_through(end.max(cursor + 3));
        Some(displayed)
    }

    fn reserve_command_line_through(&mut self, column: usize) {
        let columns = usize::from(self.cols).max(1);
        self.command_line_rows = self
            .command_line_rows
            .max(column / columns + 1)
            .min(usize::from(self.rows).max(1));
    }
    fn update_command_line_rows(&mut self) {
        if self.command_line.is_some() {
            self.command_line_rows = self.command_line_display_rows();
        }
    }
    pub(super) fn sync_command_line_cursor(&mut self) {
        if self.command_line.is_some() && self.command_line_cursor.is_some() {
            let column = self.command_line_cursor_column();
            if let Some(echo) = self.command_line_echo.as_mut() {
                let column = echo.input_column(column, self.cols);
                echo.position = column;
                if !self.input_silent {
                    echo.move_cursor(column, self.cols);
                }
            }
        }
        self.update_command_line_rows();
    }

    pub fn command_line_echo(&self) -> Option<&CommandLineEcho> {
        self.command_line.as_ref()?;
        self.command_line_echo.as_ref()
    }
    pub fn completed_command_line_echo(&self) -> Option<&CommandLineEcho> {
        self.command_line.is_none().then_some(())?;
        self.command_line_echo.as_ref()
    }
    pub fn take_option_listing_echo(&mut self) -> Option<crate::MessageLine> {
        if self.command_line.is_some() {
            return None;
        }
        self.wrapped_listing_echo
            .take()
            .map(|echo| *echo)
            .or_else(|| {
                self.completed_command_line_echo()
                    .map(CommandLineEcho::listing_echo)
            })
    }
    /// Vim's listings (`:marks`, `:jumps`, `:registers`, `:ls`) start their
    /// output with a line break, so the typed command line stays on the
    /// screen above them, as for `:set`.
    pub(super) fn push_listing_echo(&mut self, output: &mut Vec<crate::MessageLine>) {
        if output.is_empty()
            && !self.global_is_active()
            && self.input_context().is_some()
            && let Some(echo) = self.take_option_listing_echo()
        {
            output.push(echo);
        }
    }
    /// 本文スクロールによるcmdline再描画では、完了済みの入力表示を消す。
    pub fn clear_completed_command_line_echo(&mut self) {
        if self.command_line.is_none() && self.retained_file_report_input_tail().is_none() {
            self.command_line_echo = None;
        }
    }

    pub fn begin_command_after_shell_ack(&mut self, retained: bool) {
        self.shell_ack_command = Some(match (self.search_input.is_some(), retained) {
            (true, true) => ShellAckCommand::RetainedSearch,
            (true, false) => ShellAckCommand::Search,
            (false, _) => ShellAckCommand::Ex,
        });
    }

    pub(super) fn mark_shell_ack_command_failed(&mut self) {
        if let Some(command) = &mut self.shell_ack_command {
            *command = ShellAckCommand::Error;
        }
    }

    pub fn cancel_shell_ack_presentation(&mut self) {
        self.shell_ack_command = None;
    }

    pub fn finish_command_after_shell_ack(&mut self, retained: bool) -> bool {
        let command = self.shell_ack_command.take();
        if retained {
            self.finish_command_on_scrolled_screen();
            if self.can_page_completed_command_message()
                && let Some(message) = self.presentation_message()
            {
                self.show_message_lines_output(vec![message.to_owned().into()]);
            }
            return false;
        }
        self.clear_completed_command_line_echo();
        if command == Some(ShellAckCommand::Ex)
            && self.history_output.is_none()
            && !self.command_is_pending()
        {
            self.clear_message();
        }
        command == Some(ShellAckCommand::Error)
    }

    /// Ex output on an already-scrolled screen needs acknowledgement even if it fits the footer.
    pub fn finish_command_on_scrolled_screen(&mut self) {
        self.clear_completed_command_line_echo();
        if self.retained_file_report_output.is_some() || !self.can_page_completed_command_message()
        {
            return;
        }
        if let Some(message) = self.text_cursor_message.as_ref()
            && self.text_cursor_message_visible()
        {
            let lines = message.lines.clone().unwrap_or_else(|| {
                vec![crate::MessageLine::new(
                    message.bytes.clone(),
                    message.display.clone(),
                )]
            });
            self.show_message_output_lines(lines);
        }
    }

    fn can_page_completed_command_message(&self) -> bool {
        self.history_output.is_none()
            && self.pending_load.is_none()
            && self.pending_save.is_none()
            && self.pending_shell.is_none()
            && self.pending_readonly.is_none()
            && self.pending_ex.is_none()
            && !self.range_confirmation_is_pending()
            && !self.substitution_is_waiting()
    }

    pub(super) fn finish_wrapped_command_line(&mut self, scroll: usize) {
        if scroll == 0 {
            return;
        }
        self.wrapped_listing_echo = None;
        self.command_line_echo = None;
        self.mark_wrapped_file_requests(scroll);
        self.mark_wrapped_silent_shell_io(scroll);
        if self.can_page_completed_command_message()
            && let Some(message) = self.message.clone()
        {
            self.show_output(vec![message]);
        }
        if let Some(output) = self.history_output.as_mut() {
            output.command_line_scroll = scroll;
        }
    }
    pub(super) fn capture_wrapped_listing_echo(&mut self) -> Option<CommandLineEcho> {
        if self.input_silent {
            return None;
        }
        let command = self.command_line.as_ref().expect("command line");
        let snapshot;
        let echo = if let Some(echo) = self.command_line_echo.as_ref() {
            echo
        } else {
            snapshot = CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                command,
                self.cols,
                self.ambiwidth(),
            );
            &snapshot
        };
        let width = usize::from(self.cols).max(1);
        // Command-line drawing stops before painting the bottom-right cell.
        let display_end = (width * usize::from(self.rows)).saturating_sub(1);
        let last_drawn = echo
            .cells
            .iter()
            .rev()
            .find(|cell| cell.column + cell.width <= display_end)
            .map_or(0, |cell| cell.column);
        let last = last_drawn / width;
        let first = last * width;
        let fragment = self.command_line_fragment_start().map(|start| {
            echo.physical_text_on(
                first,
                start.clamp(first, last_drawn),
                display_end.min(first + width),
            )
        });
        let scrolled = self.command_line_display_rows() == usize::from(self.rows);
        let rows = (0..=(last.min(usize::from(self.rows))))
            .map(|row| {
                let first = row * width;
                echo.physical_text_on(first, first, first + width)
            })
            .collect();
        let first_row = CommandLineEcho {
            cells: echo
                .cells
                .iter()
                .filter(|cell| cell.column + cell.width <= width)
                .cloned()
                .collect(),
            ambiwidth: echo.ambiwidth,
            completed_first_row: true,
            ..CommandLineEcho::default()
        };
        self.wrapped_listing_echo = Some(Box::new(crate::MessageLine::from_wrapped_listing(
            rows, fragment, scrolled,
        )));
        Some(first_row)
    }

    pub(super) fn complete_command_line_echo(&mut self) {
        let wrapped = self.command_line_display_rows() > 1;
        if self.command_line_echo.is_none() {
            self.command_line_echo = Some(CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                self.command_line.as_ref().expect("command line"),
                self.cols,
                self.ambiwidth(),
            ));
        }
        let fragment = self.command_line_fragment_start();
        let silent_normal_error_column = (self.normal_ex_silence() == crate::ExSilence::Messages
            && self.search_input.is_none())
        .then(|| self.command_line_cursor_column() % usize::from(self.cols.max(1)));
        let echo = self.command_line_echo.as_mut().expect("command echo");
        if !self.input_silent && self.search_input.is_none() {
            std::rc::Rc::make_mut(&mut self.ex_scrollback)
                .lines
                .extend(echo.physical_rows(self.cols));
            let width = usize::from(self.cols).max(1);
            self.ex_scrollback_fragment = fragment.map(|col| {
                let start = col / width * width;
                echo.physical_text_on(start, col, start + width)
            });
        }
        if wrapped {
            self.command_line_echo = None;
            return;
        }
        echo.cursor = None;
        echo.scrollback = fragment.map(|column| echo.physical_text_on(0, column, usize::MAX));
        echo.silent_normal_error_column = silent_normal_error_column;
    }

    pub(super) fn wrapped_search_echo(&self, scroll: usize) -> Vec<String> {
        let snapshot;
        let echo = if let Some(echo) = self.command_line_echo.as_ref() {
            echo
        } else {
            snapshot = CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                self.command_line.as_ref().expect("search input"),
                self.cols,
                self.ambiwidth(),
            );
            &snapshot
        };
        echo.physical_rows(self.cols).take(scroll).collect()
    }

    pub(super) fn silent_print_moves_message_cursor(&mut self) {
        if let Some(echo) = self.command_line_echo.as_mut()
            && let Some(column) = echo.silent_normal_error_column.as_mut()
        {
            *column = 0;
        }
    }

    pub(super) fn show_silent_normal_error(&mut self) {
        if self.normal_ex_silence() != crate::ExSilence::Messages || self.history_output.is_some() {
            return;
        }
        let Some(echo) = self.completed_command_line_echo() else {
            return;
        };
        let Some(column) = echo.silent_normal_error_column else {
            return;
        };
        let wrapped = self
            .normal_frames
            .iter()
            .rev()
            .find_map(|frame| frame.wrapped_echo.as_ref());
        let mut echo = wrapped.map_or(echo, |(echo, _)| echo).clone();
        if echo.cells.is_empty() {
            return;
        }
        let Some(message) = self.message_bytes().filter(|bytes| !bytes.contains(&b'\n')) else {
            return;
        };
        let message = ByteText::from_bytes(message);
        echo.paint_message(&message, self.cols, column, true);
        if let Some((_, scroll)) = wrapped {
            let scroll = *scroll;
            self.show_message_output_lines(vec![crate::MessageLine::new(
                message.to_bytes(),
                echo.physical_text(),
            )]);
            if let Some(output) = self.history_output.as_mut() {
                let prompt_wraps = output.wrapped_prompt(self.cols).len().saturating_sub(1);
                output.command_line_scroll = scroll.saturating_sub(prompt_wraps);
            }
        } else if echo.rows(self.cols) == 1 {
            self.report_file_message_echo(&message, echo);
        }
    }
    // Vim keeps the last printed chunk of the command line in scrollback.
    // Cursor movement alone produces no new chunk.
    fn command_line_fragment_start(&self) -> Option<usize> {
        let command = self.command_line.as_ref().expect("command line");
        if !self.input_silent && !command.is_empty() {
            let start = command
                .as_str()
                .grapheme_indices(true)
                .map(|(byte, _)| byte)
                .take_while(|&byte| byte <= self.command_line_draw_start)
                .last()
                .unwrap_or(0);
            Some(text_display_position(
                &command.slice(0..start),
                display_width(self.command_line_prompt(), self.ambiwidth()),
                self.cols,
                self.ambiwidth(),
            ))
        } else {
            None
        }
    }
    pub(super) fn start_command_line_echo(&mut self) {
        self.retained_completion_menu = None;
        self.wrapped_listing_echo = None;
        self.command_line_draw_start = 0;
        self.command_line_echo = if self.input_silent {
            let mut echo = self.command_line_echo.take().unwrap_or_default();
            echo.ambiwidth = self.ambiwidth();
            echo.position = display_width(
                &self
                    .command_line
                    .as_ref()
                    .map(command_display_text)
                    .unwrap_or(Cow::Borrowed("")),
                self.ambiwidth(),
            );
            echo.cursor = None;
            echo.cursor_after_body_redraw = false;
            Some(echo)
        } else {
            None
        };
        self.update_command_line_rows();
    }
    pub(super) fn prepare_command_line_echo(&mut self) {
        if self.input_silent
            && self.command_line_echo.is_none()
            && let Some(command) = self.command_line.as_ref()
        {
            self.command_line_echo = Some(CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                command,
                self.cols,
                self.ambiwidth(),
            ));
        }
    }
    pub(super) fn prepare_raw_completion_echo(&mut self) {
        if self.input_silent {
            return;
        }
        if self
            .command_line_echo
            .as_ref()
            .is_none_or(|echo| echo.native.is_none())
            && let Some(command) = self.command_line.as_ref()
        {
            self.command_line_echo = Some(CommandLineEcho::native_snapshot(
                self.command_line_prompt(),
                command,
                self.cols,
                self.ambiwidth(),
            ));
        }
        let column = self.command_line_cursor_column();
        if let Some(echo) = self.command_line_echo.as_mut() {
            echo.completion_placeholder(column, self.cols);
        }
    }
    pub(super) fn reprint_raw_command_line_echo(&mut self) {
        if self.input_silent
            || !self
                .command_line
                .as_ref()
                .is_some_and(|command| command.has_raw_bytes())
        {
            return;
        }
        self.prepare_raw_completion_echo();
        self.redraw_command_line_echo();
        self.sync_command_line_cursor();
    }
    pub(super) fn rewrite_raw_command_line_echo(&mut self, start: usize) {
        if self.input_silent {
            return;
        }
        if self
            .command_line_echo
            .as_ref()
            .is_none_or(|echo| echo.native.is_none())
            && let Some(command) = self.command_line.as_ref()
        {
            self.command_line_echo = Some(CommandLineEcho::native_snapshot(
                self.command_line_prompt(),
                command,
                self.cols,
                self.ambiwidth(),
            ));
        }
        let Some(command) = self.command_line.as_ref() else {
            return;
        };
        self.command_line_draw_start = start;
        let column = text_display_position(
            &command.slice(0..start),
            display_width(self.command_line_prompt(), self.ambiwidth()),
            self.cols,
            self.ambiwidth(),
        );
        let overlay = self.completion_input_overlay();
        if let Some(echo) = self.command_line_echo.as_mut() {
            echo.position = echo.input_column(column, self.cols);
            let suffix = command.slice(start..command.len());
            if overlay {
                echo.paint_text(&suffix, self.cols);
            } else {
                echo.put_text(&suffix, self.cols);
            }
            echo.move_cursor(echo.position, self.cols);
        }
    }
    pub(super) fn append_command_line_echo(&mut self, start: usize) {
        if !self.input_silent
            && self
                .command_line
                .as_ref()
                .is_some_and(|command| start < command.len())
        {
            self.command_line_draw_start = start;
        }
        if let (Some(echo), Some(command)) = (&mut self.command_line_echo, &self.command_line) {
            echo.append_text(command, start, self.input_silent, self.cols);
        }
    }
    pub(super) fn resize_command_line_echo(&mut self) {
        self.command_line_rows = 1;
        self.completion_body_scroll = 0;
        if self.input_silent {
            if let Some(echo) = self.command_line_echo.as_mut() {
                echo.cells.clear();
                echo.cursor = None;
                echo.cursor_after_body_redraw = self.command_line.is_some();
            }
        } else {
            self.command_line_echo = None;
            self.command_line_draw_start = 0;
        }
    }
    pub(super) fn redraw_command_line_echo(&mut self) {
        self.redraw_command_line_echo_from(0);
    }
    pub(super) fn redraw_command_line_echo_from(&mut self, start: usize) {
        if !self.input_silent {
            self.preserve_completion_input_overlay();
            self.command_line_draw_start = start;
            let prompt = self.command_line_prompt().to_owned();
            if let Some(echo) = self
                .command_line_echo
                .as_mut()
                .filter(|echo| echo.native.is_some())
                && let Some(command) = self.command_line.as_ref()
            {
                echo.repaint(&prompt, command, self.cols);
            } else {
                self.command_line_echo = None;
            }
        }
    }
    pub(super) fn command_line_literal_echo(&mut self) {
        if self.input_silent {
            return;
        }
        let column = self.command_line_cursor_column();
        let mut displayed = self.command_line.as_ref().expect("literal input").clone();
        let byte = self
            .command_line_cursor
            .unwrap_or(displayed.len())
            .min(displayed.len());
        displayed.insert(byte, '^');
        let mut echo = CommandLineEcho::native_snapshot(
            self.command_line_prompt(),
            &displayed,
            self.cols,
            self.ambiwidth(),
        );
        self.command_line_rows = self
            .command_line_rows
            .max(echo.position / usize::from(self.cols).max(1) + 1);
        echo.position = column;
        echo.cursor = Some(column);
        self.command_line_echo = Some(echo);
    }
    pub(super) fn command_line_register_echo(&mut self) {
        if !self.input_silent
            && let Some(echo) = self.command_line_echo.as_mut()
        {
            echo.register_prompt(self.cols);
        }
    }
    pub(super) fn remove_command_line_register_echo(&mut self) {
        if !self.input_silent
            && let Some(echo) = self.command_line_echo.as_mut()
        {
            echo.remove_register_prompt();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CommandLineEcho;

    #[test]
    fn overwriting_stale_cells_at_a_wide_boundary_keeps_one_cell_per_position() {
        let mut echo = CommandLineEcho::snapshot(":", &"x".repeat(100), 80);
        echo.position = 79;
        echo.put("界Y", 80);
        assert!(
            echo.cells
                .windows(2)
                .all(|pair| pair[0].column + pair[0].width <= pair[1].column)
        );
        for (column, text, width) in [(79, ">", 1), (80, "界", 2), (82, "Y", 1), (83, "x", 1)] {
            let cell = echo
                .cells
                .iter()
                .find(|cell| cell.column == column)
                .unwrap();
            assert_eq!((cell.text.as_str(), cell.width), (text, width));
        }
    }
}
