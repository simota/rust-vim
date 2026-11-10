use crate::Editor;
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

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
fn display_grapheme(text: &str) -> Cow<'_, str> {
    let first = text.chars().next().unwrap_or(' ');
    if first.is_ascii_control() {
        Cow::Owned(format!("^{}", char::from(first as u8 ^ 0x40)))
    } else if ('\u{80}'..='\u{9f}').contains(&first) {
        Cow::Owned(format!("<{:02x}>", u32::from(first)))
    } else {
        Cow::Borrowed(text)
    }
}
fn display_width(text: &str, ambiwidth: crate::Ambiwidth) -> usize {
    text.graphemes(true)
        .map(|glyph| ambiwidth.width(&display_grapheme(glyph)))
        .sum()
}
impl CommandLineEcho {
    fn put(&mut self, text: &str, columns: u16) {
        for grapheme in text.graphemes(true) {
            let displayed = display_grapheme(grapheme);
            let width = self.ambiwidth.width(&displayed);
            if width == 0 {
                break;
            }
            let start = self.position;
            let end = start + width;
            if end <= usize::from(columns) {
                self.cells
                    .retain(|cell| cell.column + cell.width <= start || cell.column >= end);
                self.cells.push(CommandLineEchoCell {
                    column: start,
                    text: displayed.into_owned(),
                    width,
                });
            }
            self.position = end;
        }
        self.cells.sort_by_key(|cell| cell.column);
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
            self.position += display_width(&command[redraw..], self.ambiwidth);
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
            display_width(self.command_line_prompt(), self.ambiwidth())
                + display_width(&command[..byte], self.ambiwidth())
        })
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
    }

    pub fn command_line_echo(&self) -> Option<&CommandLineEcho> {
        self.command_line.as_ref()?;
        self.command_line_echo.as_ref()
    }
    pub fn completed_command_line_echo(&self) -> Option<&CommandLineEcho> {
        self.command_line.is_none().then_some(())?;
        self.command_line_echo.as_ref()
    }
    pub(super) fn complete_command_line_echo(&mut self) {
        if self.command_line_echo.is_none() {
            self.command_line_echo = Some(CommandLineEcho::snapshot_with_ambiwidth(
                self.command_line_prompt(),
                self.command_line.as_deref().expect("command line"),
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
            echo.position =
                display_width(self.command_line.as_deref().unwrap_or(""), self.ambiwidth());
            echo.cursor = None;
            Some(echo)
        } else {
            None
        };
    }
    pub(super) fn prepare_command_line_echo(&mut self) {
        if self.input_silent
            && self.command_line_echo.is_none()
            && let Some(command) = self.command_line.as_deref()
        {
            self.command_line_echo = Some(CommandLineEcho::snapshot_with_ambiwidth(
                self.command_line_prompt(),
                command,
                self.cols,
                self.ambiwidth(),
            ));
        }
    }
    pub(super) fn append_command_line_echo(&mut self, start: usize) {
        if let (Some(echo), Some(command)) = (&mut self.command_line_echo, &self.command_line) {
            echo.append(command, start, self.input_silent, self.cols);
        }
    }
    pub(super) fn resize_command_line_echo(&mut self) {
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
