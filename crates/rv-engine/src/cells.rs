use rv_core::Line;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};
mod ambiguous;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ambiwidth {
    #[default]
    Single,
    Double,
}
impl Ambiwidth {
    pub fn width(self, text: &str) -> usize {
        match self {
            Self::Single => text.width(),
            Self::Double => {
                text.width()
                    + text
                        .chars()
                        .filter(|&ch| {
                            let code = u32::from(ch);
                            let at = ambiguous::AMBIGUOUS.partition_point(|&(_, end)| end < code);
                            ch.width() == Some(1)
                                && ambiguous::AMBIGUOUS
                                    .get(at)
                                    .is_some_and(|&(start, _)| start <= code)
                        })
                        .count()
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextMetrics {
    pub columns: u16,
    pub ambiwidth: Ambiwidth,
}
impl From<u16> for TextMetrics {
    fn from(columns: u16) -> Self {
        Self {
            columns,
            ..Self::default()
        }
    }
}
impl TextMetrics {
    pub fn cells(self, line: Line<'_>, byte: usize, text: &str, column: usize) -> TextCells {
        text_cells_with_metrics(line, byte, text, column, self)
    }
}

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
    TextMetrics::from(columns).cells(line, byte, text, column)
}
fn text_cells_with_metrics(
    line: Line<'_>,
    byte: usize,
    text: &str,
    column: usize,
    metrics: TextMetrics,
) -> TextCells {
    let columns = metrics.columns;
    let alias = line.overlong_ascii_at(byte);
    let raw = line.raw_byte_at(byte);
    let width = if let Some(value) = alias {
        match value {
            0 => 4,
            1..=31 | 127 => 2,
            _ => metrics
                .ambiwidth
                .width(&line.decoded_grapheme(byte, text.into()))
                .max(1),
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
        metrics.ambiwidth.width(text).max(1)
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
