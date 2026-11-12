use crate::Editor;
use rv_core::ByteText;
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone)]
pub struct CommandLineEchoCell {
    pub column: usize,
    pub text: String,
    pub width: usize,
}
/// 入力本文とは別の表示済みセル。silent中の編集では古い表示が残る。
#[derive(Default)]
pub struct CommandLineEcho {
    pub cells: Vec<CommandLineEchoCell>,
    pub cursor: Option<usize>,
    position: usize,
    ambiwidth: crate::Ambiwidth,
}
fn command_display_text(text: &ByteText) -> Cow<'_, str> {
    if !text.has_raw_bytes() {
        return Cow::Borrowed(text.as_str());
    }
    Cow::Owned(
        command_display_runs(text)
            .into_iter()
            .map(|(run, _)| run)
            .collect(),
    )
}
// Invalid bytes end a native message run; decoded UTF8 aliases do not.
fn command_display_runs(text: &ByteText) -> Vec<(String, bool)> {
    let mut runs = Vec::new();
    let mut plain = String::new();
    let mut at = 0;
    while at < text.len() {
        if let Some((value, length)) = text.raw_utf8_at(at) {
            if let Some(c) = char::from_u32(value) {
                plain.push(c);
            } else {
                plain.push_str(&format!("<{value:04x}>"));
            }
            at += length;
        } else if let Some(byte) = text.raw_byte_at(at) {
            if !plain.is_empty() {
                runs.push((std::mem::take(&mut plain), false));
            }
            runs.push((format!("<{byte:02x}>"), true));
            at += text.as_str()[at..].chars().next().unwrap().len_utf8();
        } else {
            let c = text.as_str()[at..].chars().next().unwrap();
            plain.push(c);
            at += c.len_utf8();
        }
    }
    if !plain.is_empty() {
        runs.push((plain, false));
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
    for (run, _) in command_display_runs(text) {
        position = display_position(&run, position, columns, ambiwidth);
    }
    position
}
fn display_grapheme(text: &str) -> Cow<'_, str> {
    let first = text.chars().next().unwrap_or(' ');
    if first.is_ascii_control() {
        Cow::Owned(format!("^{}", char::from(first as u8 ^ 0x40)))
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
    fn put(&mut self, text: &str, columns: u16) {
        for grapheme in text.graphemes(true) {
            let displayed = display_grapheme(grapheme);
            let width = self.ambiwidth.width(&displayed);
            if width == 0 {
                break;
            }
            let columns = usize::from(columns).max(1);
            if self.position % columns + width > columns {
                if matches!(displayed, Cow::Owned(_)) {
                    for c in displayed.chars() {
                        self.put(c.encode_utf8(&mut [0; 4]), columns as u16);
                    }
                    continue;
                }
                let column = self.position;
                if self
                    .cells
                    .last()
                    .is_some_and(|cell| cell.column + cell.width > column)
                {
                    self.cells
                        .retain(|cell| cell.column + cell.width <= column || cell.column > column);
                }
                let needs_sort = self.cells.last().is_some_and(|cell| cell.column > column);
                self.cells.push(CommandLineEchoCell {
                    column,
                    text: ">".into(),
                    width: 1,
                });
                if needs_sort {
                    self.cells.sort_by_key(|cell| cell.column);
                }
                self.position += 1;
            }
            let start = self.position;
            let end = start + width;
            if self
                .cells
                .last()
                .is_some_and(|cell| cell.column + cell.width > start)
            {
                self.cells
                    .retain(|cell| cell.column + cell.width <= start || cell.column >= end);
            }
            let needs_sort = self.cells.last().is_some_and(|cell| cell.column > start);
            self.cells.push(CommandLineEchoCell {
                column: start,
                text: displayed.into_owned(),
                width,
            });
            if needs_sort {
                self.cells.sort_by_key(|cell| cell.column);
            }
            self.position = end;
        }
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
        let mut echo = Self {
            ambiwidth,
            ..Self::default()
        };
        echo.put(prompt, columns);
        let cursor = text_display_position(text, echo.position, columns, ambiwidth);
        let mut after_invalid = false;
        for (run, invalid) in command_display_runs(text) {
            let leading = run
                .char_indices()
                .take_while(|(_, c)| rv_core::is_composing(*c))
                .last()
                .map_or(0, |(at, c)| at + c.len_utf8());
            if after_invalid && leading > 0 {
                if let Some(cell) = echo
                    .cells
                    .iter_mut()
                    .find(|cell| cell.column + cell.width == echo.position)
                {
                    cell.text.push_str(&run[..leading]);
                }
                // screen_puts consumes a leading composing cell, while
                // message output subtracts that cell before clearing its tail.
                echo.position += 1;
                echo.put(&run[leading..], columns);
                echo.position = echo.position.saturating_sub(1);
            } else {
                echo.put(&run, columns);
            }
            after_invalid = invalid;
        }
        echo.cells.retain(|cell| cell.column < echo.position);
        echo.cursor = Some(cursor);
        // #TODO(agent): UNVERIFIED repeated native timer redraws can append composing marks again.
        echo
    }
    fn append_text(&mut self, command: &ByteText, start: usize, silent: bool, columns: u16) {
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
    pub fn command_line_display_rows(&self) -> usize {
        if self.command_line.is_none() {
            return 1;
        }
        self.command_line_rows
            .max(self.current_command_line_rows())
            .min(usize::from(self.rows).max(1))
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
                echo.position = column;
                if !self.input_silent {
                    echo.cursor = Some(column);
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
    /// 本文スクロールによるcmdline再描画では、完了済みの入力表示を消す。
    pub fn clear_completed_command_line_echo(&mut self) {
        if self.command_line.is_none() {
            self.command_line_echo = None;
        }
    }
    pub(super) fn finish_wrapped_command_line(&mut self, scroll: usize) {
        if scroll == 0 {
            return;
        }
        self.command_line_echo = None;
        self.mark_wrapped_file_read(scroll);
        if self.history_output.is_none()
            && self.pending_load.is_none()
            && self.pending_save.is_none()
            && self.pending_shell.is_none()
            && self.pending_readonly.is_none()
            && self.pending_ex.is_none()
            && !self.range_confirmation_is_pending()
            && let Some(message) = self.message.clone()
        {
            self.show_output(vec![message]);
        }
        if let Some(output) = self.history_output.as_mut() {
            output.command_line_scroll = scroll;
        }
    }
    pub(super) fn complete_command_line_echo(&mut self) {
        if self.command_line_display_rows() > 1 {
            self.command_line_echo = None;
            return;
        }
        if self.command_line_echo.is_none() {
            self.command_line_echo = Some(CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                self.command_line.as_ref().expect("command line"),
                self.cols,
                self.ambiwidth(),
            ));
        }
        self.command_line_echo
            .as_mut()
            .expect("command echo")
            .cursor = None;
    }
    pub(super) fn start_command_line_echo(&mut self) {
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
    pub(super) fn append_command_line_echo(&mut self, start: usize) {
        if let (Some(echo), Some(command)) = (&mut self.command_line_echo, &self.command_line) {
            echo.append_text(command, start, self.input_silent, self.cols);
        }
    }
    pub(super) fn resize_command_line_echo(&mut self) {
        self.command_line_rows = 1;
        if self.input_silent {
            if let Some(echo) = self.command_line_echo.as_mut() {
                echo.cells.clear();
                echo.cursor = None;
            }
        } else {
            self.command_line_echo = None;
        }
    }
    pub(super) fn redraw_command_line_echo(&mut self) {
        if !self.input_silent {
            self.command_line_echo = None;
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
        let mut echo = CommandLineEcho::snapshot_text_with_ambiwidth(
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
