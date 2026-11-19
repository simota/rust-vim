use crate::{Editor, Key, OptionValue, TextMetrics};
use rv_core::{Edit, Line, Pos};
use std::ops::Range;

pub(super) struct InsertWrap {
    pub edits: Vec<Edit>,
    pub last_break_end: usize,
    pub last_prefix_len: usize,
}

impl Editor {
    fn insert_textwidth(&self) -> usize {
        match (self.option("tw"), self.option("wm")) {
            (Some(OptionValue::Int(0)), Some(OptionValue::Int(margin))) if *margin != 0 => {
                let number_width = if self.option("number") == Some(&OptionValue::Bool(true)) {
                    8
                } else {
                    0
                };
                usize::try_from((i64::from(self.cols) - number_width).saturating_sub(*margin))
                    .unwrap_or(0)
            }
            (Some(OptionValue::Int(width)), _) => usize::try_from(*width).unwrap_or(0),
            _ => 0,
        }
    }

    pub(super) fn at_insert_wrap_margin(&self, pos: Pos) -> bool {
        let width = self.insert_textwidth();
        width != 0
            && self.buffer().line_content(pos.line).is_some_and(|line| {
                let metrics = TextMetrics {
                    columns: 0,
                    ..self.text_metrics()
                };
                crate::motion::column_of(line, pos.byte, metrics) >= width
            })
    }

    pub(super) fn plan_insert_wrap(&self, key: Key, pos: Pos) -> Option<InsertWrap> {
        let width = self.insert_textwidth();
        if width == 0 || pos.byte == 0 {
            return None;
        }
        let character = match key {
            Key::Char(value) if value != '\x08' => value,
            Key::Native(value) => char::from_u32(value.value()).unwrap_or('\u{fffd}'),
            _ => return None,
        };
        if matches!(character, ' ' | '\t') {
            return None;
        }
        let metrics = TextMetrics {
            columns: 0,
            ..self.text_metrics()
        };
        let mut encoded = [0; 4];
        let char_width = if character.is_ascii_control() {
            2
        } else {
            metrics.ambiwidth.width(character.encode_utf8(&mut encoded))
        };
        let buffer = self.buffer();
        let line = buffer.line_content(pos.line)?;
        if crate::motion::column_of(line, pos.byte, metrics) + char_width <= width {
            return None;
        }
        let line_start = buffer.pos_to_byte(Pos { byte: 0, ..pos })?;
        let comment = comment_continuation(line);
        let mut wrap = InsertWrap {
            edits: Vec::new(),
            last_break_end: 0,
            last_prefix_len: 0,
        };
        let mut offset = 0;
        let mut prefix_width = 0;
        let mut repeat_prefix = comment.repeats;
        loop {
            let minimum = if offset == 0 { comment.end } else { offset };
            let Some(blank) = break_before_cursor(
                line,
                offset,
                minimum..pos.byte,
                width,
                char_width,
                prefix_width,
                metrics,
            ) else {
                break;
            };
            let block_closed = comment.block && block_closes_before(line, minimum, blank.start);
            let prefix = if (offset == 0 || repeat_prefix) && !block_closed {
                comment.prefix.as_str()
            } else {
                ""
            };
            repeat_prefix &= !block_closed;
            wrap.edits.push(Edit {
                range: line_start + blank.start..line_start + blank.end,
                text: format!("\n{prefix}").into(),
            });
            offset = blank.end;
            wrap.last_break_end = offset;
            wrap.last_prefix_len = prefix.len();
            prefix_width = prefix.chars().fold(0, |col, c| {
                col + if c == '\t' {
                    crate::cells::tab_padding(col)
                } else {
                    1
                }
            });
        }
        (!wrap.edits.is_empty()).then_some(wrap)
    }
}

#[derive(Default)]
struct CommentContinuation {
    end: usize,
    prefix: String,
    repeats: bool,
    block: bool,
}

fn take_blanks(characters: &mut std::iter::Peekable<impl Iterator<Item = char>>) -> String {
    let mut blanks = String::new();
    while characters.peek().is_some_and(|c| matches!(c, ' ' | '\t')) {
        blanks.push(characters.next().expect("blank"));
    }
    blanks
}

fn comment_continuation(line: Line<'_>) -> CommentContinuation {
    let mut characters = line.chars().peekable();
    let mut prefix = take_blanks(&mut characters);
    let indent_len = prefix.len();
    let head: String = line.chars().skip(indent_len).take(6).collect();
    let has_blank = |leader: &str| {
        head.strip_prefix(leader)
            .is_some_and(|tail| tail.is_empty() || tail.starts_with([' ', '\t']))
    };
    if head.starts_with('>') {
        while characters.next_if_eq(&'>').is_some() {
            prefix.push('>');
            prefix.push_str(&take_blanks(&mut characters));
        }
        return CommentContinuation {
            end: prefix.len(),
            prefix,
            repeats: true,
            block: false,
        };
    }
    let (leader, replacement, repeats, block) = if head.starts_with("/*") {
        ("/*", " *", true, true)
    } else if head.starts_with("*/") {
        let end = indent_len
            + 2
            + characters
                .skip(2)
                .take_while(|c| matches!(c, ' ' | '\t'))
                .count();
        return CommentContinuation {
            end,
            ..Default::default()
        };
    } else if has_blank("*") {
        ("*", "*", true, true)
    } else if has_blank("#") {
        ("#", "#", true, false)
    } else if has_blank("-") {
        ("-", " ", false, false)
    } else if let Some(leader) = ["//", "%", "XCOMM"]
        .into_iter()
        .find(|p| head.starts_with(p))
    {
        (leader, leader, true, false)
    } else {
        return CommentContinuation::default();
    };
    let blanks: String = characters
        .skip(leader.len())
        .take_while(|c| matches!(c, ' ' | '\t'))
        .collect();
    let end = indent_len + leader.len() + blanks.len();
    if leader == "/*" {
        prefix.clear();
    }
    prefix.push_str(replacement);
    if blanks.is_empty() && block {
        prefix.push(' ');
    } else {
        prefix.push_str(&blanks);
    }
    CommentContinuation {
        end,
        prefix,
        repeats,
        block,
    }
}

fn block_closes_before(line: Line<'_>, from: usize, to: usize) -> bool {
    let mut previous = '\0';
    line.char_indices()
        .skip_while(|(at, _)| *at < from)
        .take_while(|(at, _)| *at < to)
        .any(|(_, c)| {
            let closes = previous == '*' && c == '/';
            previous = c;
            closes
        })
}

fn break_before_cursor(
    line: Line<'_>,
    offset: usize,
    bounds: Range<usize>,
    width: usize,
    char_width: usize,
    prefix_width: usize,
    metrics: TextMetrics,
) -> Option<Range<usize>> {
    let mut column = prefix_width;
    let mut saw_text = false;
    let mut candidate: Option<Range<usize>> = None;
    let mut in_blank = false;
    for (at, grapheme) in line
        .graphemes_from(offset)?
        .take_while(|(at, _)| *at < bounds.end)
    {
        let blank = grapheme == " " || grapheme == "\t";
        let cells = metrics.cells(line, at, &grapheme, column).total();
        if let Some(break_at) = &mut candidate
            && in_blank
            && blank
            && break_at.end == at
        {
            break_at.end = at + grapheme.len();
        } else if blank
            && !in_blank
            && saw_text
            && at >= bounds.start
            && (column <= width || candidate.is_none())
        {
            candidate = Some(at..at + grapheme.len());
        }
        saw_text |= !blank;
        in_blank = blank;
        column += cells;
    }
    if column + char_width > width {
        candidate
    } else {
        None
    }
}
