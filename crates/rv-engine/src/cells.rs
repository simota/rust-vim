use rv_core::Line;
use std::num::NonZeroUsize;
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
        // Printable ASCII is one cell each, never ambiguous and never U+00AD.
        if text.bytes().all(|byte| matches!(byte, b' '..=b'~')) {
            return text.len();
        }
        let width = text.width() + text.chars().filter(|&ch| ch == '\u{ad}').count();
        match self {
            Self::Single => width,
            Self::Double => {
                width
                    + text
                        .chars()
                        .filter(|&ch| {
                            let code = u32::from(ch);
                            let at = ambiguous::AMBIGUOUS.partition_point(|&(_, end)| end < code);
                            (ch.width() == Some(1) || ch == '\u{ad}')
                                && ambiguous::AMBIGUOUS
                                    .get(at)
                                    .is_some_and(|&(start, _)| start <= code)
                        })
                        .count()
            }
        }
    }
}
pub fn native_cursor_uncertain(code: u32) -> bool {
    [ambiguous::AMBIGUOUS, ambiguous::EMOJI]
        .into_iter()
        .any(|ranges| {
            let at = ranges.partition_point(|&(_, end)| end < code);
            ranges.get(at).is_some_and(|&(start, _)| start <= code)
        })
}

pub(super) const DEFAULT_TABSTOP: NonZeroUsize = NonZeroUsize::new(8).unwrap();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextMetrics {
    pub columns: u16,
    /// Width after the first row, or zero when all rows have the same width.
    pub continuation_columns: u16,
    pub ambiwidth: Ambiwidth,
    pub tabstop: NonZeroUsize,
}

impl Default for TextMetrics {
    fn default() -> Self {
        Self {
            columns: 0,
            continuation_columns: 0,
            ambiwidth: Ambiwidth::Single,
            tabstop: DEFAULT_TABSTOP,
        }
    }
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
    pub fn columns_on_row(self, row: usize) -> u16 {
        if row == 0 || self.continuation_columns == 0 {
            self.columns
        } else {
            self.continuation_columns
        }
    }
    pub fn screen_position(self, column: usize) -> (usize, u16) {
        let first = usize::from(self.columns).max(1);
        if self.continuation_columns == 0 {
            return (column / first, (column % first) as u16);
        }
        if column < first {
            return (0, column as u16);
        }
        let remaining = column - first;
        let width = usize::from(self.columns_on_row(1)).max(1);
        (1 + remaining / width, (remaining % width) as u16)
    }
    pub fn fits_on_screen_row(self, column: usize, width: usize) -> bool {
        let columns = usize::from(self.columns);
        let continued = usize::from(self.columns_on_row(1));
        if width <= columns.min(continued) {
            return true;
        }
        if width > columns.max(continued) {
            return false;
        }
        width <= usize::from(self.columns_on_row(self.screen_position(column).0))
    }
    pub fn tab_padding(self, column: usize) -> usize {
        let stop = self.tabstop.get();
        stop - column % stop
    }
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
    let alias = line.raw_utf8_at(byte).map(|(value, _)| value);
    let raw = line.raw_byte_at(byte);
    let shaped =
        crate::arabic_display_grapheme(line, byte, text, &line.decoded_grapheme(byte, text.into()));
    let width = if let Some(shaped) = shaped {
        metrics.ambiwidth.width(&shaped)
    } else if let Some(value) = alias {
        match value {
            0 => 4,
            1..=31 | 127 => 2,
            128..=159 => 4,
            value if native_unprintable(value) => 6,
            0x110000.. => 1,
            _ => metrics
                .ambiwidth
                .width(&line.decoded_grapheme(byte, text.into()))
                .max(1),
        }
    } else if text == "\t" {
        metrics.tab_padding(column)
    } else if raw.is_some() {
        4
    } else if text.chars().next().is_some_and(|c| c.is_ascii_control()) {
        2
    } else if text
        .chars()
        .next()
        .is_some_and(|c| native_unprintable(c as u32))
    {
        6
    } else if text.chars().next().is_some_and(char::is_control) {
        4
    } else {
        metrics
            .ambiwidth
            .width(&line.decoded_grapheme(byte, text.into()))
            .max(1)
    };
    let multibyte =
        alias.is_some() || (raw.is_none() && text.chars().next().is_some_and(|c| c.len_utf8() > 1));
    let head = if metrics.columns != 0 && width == 2 && multibyte {
        let (row, col) = metrics.screen_position(column);
        usize::from(metrics.columns_on_row(row + 1) > 1 && col + 1 == metrics.columns_on_row(row))
    } else {
        0
    };
    TextCells { width, head }
}

/// 固定Vimのutf_printableにある非表示区間。非スカラーの上限外u32は1セル。
pub fn native_unprintable(value: u32) -> bool {
    matches!(value, 0x070f | 0x180b..=0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xd800..=0xdfff | 0xfeff | 0xfff9..=0xfffb | 0xfffe..=0xffff)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The general computation, without the printable ASCII shortcut.
    fn general_width(ambiwidth: Ambiwidth, text: &str) -> usize {
        let width = text.width() + text.chars().filter(|&ch| ch == '\u{ad}').count();
        width
            + match ambiwidth {
                Ambiwidth::Single => 0,
                Ambiwidth::Double => text
                    .chars()
                    .filter(|&ch| {
                        let code = u32::from(ch);
                        let at = ambiguous::AMBIGUOUS.partition_point(|&(_, end)| end < code);
                        (ch.width() == Some(1) || ch == '\u{ad}')
                            && ambiguous::AMBIGUOUS
                                .get(at)
                                .is_some_and(|&(start, _)| start <= code)
                    })
                    .count(),
            }
    }

    #[test]
    fn ascii_shortcut_matches_general_width() {
        let mut texts: Vec<String> = (0..=0x7fu8).map(|b| char::from(b).to_string()).collect();
        texts.extend(
            [
                "", "abc", "a b~", "\r\n", "a\tb", "\u{7f}x", "é", "a\u{ad}", "日本", "a\u{301}",
                "±x",
            ]
            .map(String::from),
        );
        for text in &texts {
            for ambiwidth in [Ambiwidth::Single, Ambiwidth::Double] {
                assert_eq!(
                    ambiwidth.width(text),
                    general_width(ambiwidth, text),
                    "{text:?} {ambiwidth:?}"
                );
            }
        }
    }
}
