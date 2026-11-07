use rv_core::Line;
use unicode_width::UnicodeWidthStr;

/// Nativeの文字幅と、行末の2セル文字の前に挿入するセル数。
#[derive(Clone, Copy, Debug)]
pub struct TextCells {
    pub width: usize,
    pub head: usize,
}
impl TextCells {
    pub fn total(self) -> usize {
        self.head + self.width
    }
}

pub fn text_cells(
    line: Line<'_>,
    byte: usize,
    text: &str,
    column: usize,
    columns: u16,
) -> TextCells {
    let alias = line.overlong_ascii_at(byte);
    let raw = line.raw_byte_at(byte);
    let width = if let Some(value) = alias {
        match value {
            0 => 4,
            1..=31 | 127 => 2,
            _ => line.decoded_grapheme(byte, text.into()).width().max(1),
        }
    } else if text == "\t" {
        8 - column % 8
    } else if raw.is_some() {
        4
    } else if text.chars().next().is_some_and(|c| c.is_ascii_control()) {
        2
    } else if text.chars().next().is_some_and(char::is_control) {
        4
    } else {
        text.width().max(1)
    };
    let multibyte =
        alias.is_some() || (raw.is_none() && text.chars().next().is_some_and(|c| c.len_utf8() > 1));
    let head = usize::from(
        columns > 1
            && width == 2
            && multibyte
            && column % usize::from(columns) == usize::from(columns) - 1,
    );
    TextCells { width, head }
}
