//! Vim 8.2のcurrent_word/current_quote/current_blockを基準とする範囲選択。
use crate::{MotionKind, MotionResult, Operator, TextObject};
use rv_core::{Buffer, Pos};
mod visual;
pub(super) use visual::select as select_visual;

// 空行と行末で選択のカウントが変わるため、行末のNUL相当位置も走査する。
#[derive(Clone, Copy)]
struct Cursor<'a> {
    buffer: &'a Buffer,
    pos: Pos,
}
impl<'a> Cursor<'a> {
    fn new(buffer: &'a Buffer, pos: Pos) -> Self {
        Self { buffer, pos }
    }
    fn character(self) -> Option<char> {
        self.buffer
            .line_content(self.pos.line)?
            .graphemes_from(self.pos.byte)?
            .next()?
            .1
            .chars()
            .next()
    }
    fn class(self) -> u32 {
        self.character().map_or(0, crate::word_class)
    }
    fn inc(&mut self) -> i8 {
        let line = self
            .buffer
            .line_content(self.pos.line)
            .expect("object line");
        if let Some(byte) = line.next_boundary(self.pos.byte) {
            self.pos.byte = byte;
            return if byte == line.len_bytes() { 2 } else { 0 };
        }
        if self.pos.line + 1 < self.buffer.line_count() {
            self.pos.line += 1;
            self.pos.byte = 0;
            1
        } else {
            -1
        }
    }
    fn incl(&mut self) -> i8 {
        let status = self.inc();
        if status >= 1 && self.pos.byte > 0 {
            self.inc()
        } else {
            status
        }
    }
    fn dec(&mut self) -> i8 {
        if self.left() {
            return 0;
        }
        if self.pos.line == 0 {
            return -1;
        }
        self.pos.line -= 1;
        self.pos.byte = self.buffer.line_content(self.pos.line).unwrap().len_bytes();
        1
    }
    fn decl(&mut self) -> i8 {
        let status = self.dec();
        if status == 1 && self.pos.byte > 0 {
            self.dec()
        } else {
            status
        }
    }
    fn left(&mut self) -> bool {
        let Some(byte) = self
            .buffer
            .line_content(self.pos.line)
            .unwrap()
            .previous_boundary(self.pos.byte)
        else {
            return false;
        };
        self.pos.byte = byte;
        true
    }
    fn back_in_line(&mut self) {
        let class = self.class();
        loop {
            let previous = *self;
            if !self.left() {
                break;
            }
            if self.class() != class {
                *self = previous;
                break;
            }
        }
    }
    fn forward_word(&mut self) -> bool {
        let class = self.class();
        let last_line = self.pos.line + 1 == self.buffer.line_count();
        let status = self.inc();
        if status < 0 || (status >= 1 && last_line) {
            return false;
        }
        if status >= 1 {
            return true;
        }
        if class != 0 {
            while self.class() == class {
                if self.inc() != 0 {
                    return true;
                }
            }
        }
        while self.class() == 0 {
            if self.pos.byte == 0 && self.character().is_none() {
                break;
            }
            if self.inc() != 0 {
                return true;
            }
        }
        true
    }
    fn end_word(&mut self) -> bool {
        let class = self.class();
        if self.inc() < 0 {
            return false;
        }
        if self.class() == class && class != 0 {
            while self.class() == class {
                if self.inc() < 0 {
                    return false;
                }
            }
        } else if class == 0 {
            while self.class() == 0 {
                if self.pos.byte == 0 && self.character().is_none() {
                    return true;
                }
                if self.inc() < 0 {
                    return false;
                }
            }
            let class = self.class();
            while self.class() == class {
                if self.inc() < 0 {
                    return false;
                }
            }
        }
        self.dec();
        true
    }
    fn escaped(self) -> bool {
        let mut prior = self;
        let mut count = 0;
        while prior.left() && prior.character() == Some('\\') {
            count += 1;
        }
        count % 2 == 1
    }
    fn find(&mut self, target: char, forward: bool) -> Option<Pos> {
        let other = if target == '(' { ')' } else { '(' };
        let mut depth = 0;
        let mut quotes = MatchQuotes::default();
        while if forward { self.inc() } else { self.dec() } >= 0 {
            if forward && target == ')' && !quotes.accept(self) {
                continue;
            }
            let c = self.character();
            if matches!(c, Some('(' | ')')) && !self.escaped() {
                if c == Some(other) {
                    depth += 1;
                } else if c == Some(target) {
                    if depth == 0 {
                        return Some(self.pos);
                    }
                    depth -= 1;
                }
            }
        }
        None
    }
    fn indent(self) -> bool {
        matches!(self.character(), Some(' ' | '\t'))
            && self
                .buffer
                .line_content(self.pos.line)
                .unwrap()
                .char_indices()
                .take_while(|(byte, _)| *byte <= self.pos.byte)
                .all(|(_, c)| matches!(c, ' ' | '\t'))
    }
}

#[derive(Default)]
struct MatchQuotes {
    line: Option<usize>,
    enabled: bool,
    inside: bool,
    started_inside: Option<bool>,
}
impl MatchQuotes {
    fn accept(&mut self, cursor: &mut Cursor<'_>) -> bool {
        if self.line != Some(cursor.pos.line) {
            let (even, at_start, trailing) = quote_info(cursor.buffer, cursor.pos);
            self.line = Some(cursor.pos.line);
            self.enabled = even;
            if !even {
                self.inside = false;
                if trailing {
                    self.enabled = true;
                    if self.started_inside.is_none() {
                        self.inside = true;
                        self.started_inside = Some(true);
                    }
                }
                if cursor.pos.line > 0 && line_ends_in_backslash(cursor.buffer, cursor.pos.line - 1)
                {
                    self.enabled = true;
                    if self.started_inside.is_none() {
                        self.inside = at_start;
                        if at_start {
                            self.started_inside = Some(true);
                        }
                    } else {
                        self.inside = true;
                    }
                }
            }
            if self.started_inside.is_none() {
                self.started_inside = Some(false);
            }
        }
        match cursor.character() {
            None => {
                if cursor.pos.byte == 0 || !line_ends_in_backslash(cursor.buffer, cursor.pos.line) {
                    self.inside = false;
                    self.started_inside = Some(false);
                }
                false
            }
            Some('"') => {
                if self.enabled && !raw_escaped(*cursor) {
                    self.inside = !self.inside;
                    self.started_inside = Some(false);
                }
                false
            }
            Some('\'') => {
                let mut probe = *cursor;
                probe.inc();
                let width = if probe.character() == Some('\\') {
                    3
                } else {
                    2
                };
                if width == 3 {
                    probe.inc();
                }
                probe.inc();
                if probe.pos.line == cursor.pos.line
                    && probe.pos.byte == cursor.pos.byte + width
                    && probe.character() == Some('\'')
                {
                    *cursor = probe;
                }
                false
            }
            _ => !self.inside || self.started_inside == Some(true),
        }
    }
}
fn raw_escaped(mut cursor: Cursor<'_>) -> bool {
    let mut count = 0;
    while cursor.left() && cursor.character() == Some('\\') {
        if cursor
            .buffer
            .line_content(cursor.pos.line)
            .unwrap()
            .next_boundary(cursor.pos.byte)
            != Some(cursor.pos.byte + 1)
        {
            break;
        }
        count += 1;
    }
    count % 2 == 1
}
fn line_ends_in_backslash(buffer: &Buffer, line: usize) -> bool {
    buffer.line_content(line).unwrap().chars().last() == Some('\\')
}
fn quote_info(buffer: &Buffer, pos: Pos) -> (bool, bool, bool) {
    let line = buffer.line_content(pos.line).unwrap();
    let mut chars = line.char_indices().peekable();
    let mut previous = None;
    let mut count = 0;
    let mut at_start = true;
    while let Some((byte, c)) = chars.next() {
        if byte == pos.byte {
            at_start = count % 2 == 0;
        }
        if c == '"' && !(previous == Some('\'') && chars.peek().is_some_and(|(_, c)| *c == '\'')) {
            count += 1;
        }
        previous = Some(c);
        if c == '\\'
            && let Some((_, escaped)) = chars.next()
        {
            previous = Some(escaped);
        }
    }
    (
        count % 2 == 0,
        at_start,
        line_ends_in_backslash(buffer, pos.line),
    )
}

pub fn resolve_text_object(
    buffer: &Buffer,
    pos: Pos,
    object: TextObject,
    count: u32,
    op: Operator,
) -> Option<MotionResult> {
    select(buffer, pos, object, count, op).ok()
}
pub(super) fn select(
    buffer: &Buffer,
    pos: Pos,
    object: TextObject,
    count: u32,
    op: Operator,
) -> Result<MotionResult, Pos> {
    if count == 0 {
        return Err(pos);
    }
    let (start, end, kind) = match object {
        TextObject::InnerWord | TextObject::AroundWord => {
            word(buffer, pos, count, object == TextObject::AroundWord)?
        }
        TextObject::InnerQuote | TextObject::AroundQuote => {
            quote(buffer, pos, count, object == TextObject::AroundQuote).ok_or(pos)?
        }
        TextObject::InnerParen | TextObject::AroundParen => {
            paren(buffer, pos, count, object == TextObject::AroundParen).ok_or(pos)?
        }
    };
    crate::operator_motion::normalize(buffer, start, end, kind, op).ok_or(pos)
}
fn word(
    buffer: &Buffer,
    pos: Pos,
    count: u32,
    around: bool,
) -> Result<(Pos, Pos, MotionKind), Pos> {
    let mut cursor = Cursor::new(buffer, pos);
    cursor.back_in_line();
    let mut start = cursor.pos;
    let mut include_white = false;
    let mut inclusive = true;
    if (cursor.class() == 0) == around {
        if !cursor.end_word() {
            return Err(cursor.pos);
        }
    } else {
        cursor.forward_word();
        if cursor.pos.byte == 0 {
            cursor.decl();
        } else {
            cursor.left();
        }
        include_white = around;
    }
    for remaining in (1..count).rev() {
        inclusive = true;
        if cursor.incl() < 0 {
            return Err(cursor.pos);
        }
        if around != (cursor.class() == 0) {
            if !cursor.forward_word() && remaining > 1 {
                return Err(cursor.pos);
            }
            if !cursor.left() {
                inclusive = false;
            }
        } else if !cursor.end_word() {
            return Err(cursor.pos);
        }
    }
    if include_white && (cursor.class() != 0 || (cursor.pos.byte == 0 && !inclusive)) {
        let mut prior = Cursor::new(buffer, start);
        if prior.left() {
            prior.back_in_line();
            if prior.class() == 0 && prior.pos.byte > 0 {
                start = prior.pos;
            }
        }
    }
    Ok((
        start,
        cursor.pos,
        if inclusive {
            MotionKind::Inclusive
        } else {
            MotionKind::Exclusive
        },
    ))
}
fn quote(buffer: &Buffer, pos: Pos, count: u32, around: bool) -> Option<(Pos, Pos, MotionKind)> {
    let line = buffer.line_content(pos.line)?;
    let quotes = || {
        line.char_indices()
            .scan(0usize, |slashes, (byte, c)| {
                let escaped = *slashes % 2 == 1;
                *slashes = if c == '\\' { *slashes + 1 } else { 0 };
                Some((byte, c, escaped))
            })
            .filter(|(_, c, _)| *c == '"')
    };
    let (open, close) = if Cursor::new(buffer, pos).character() == Some('"') {
        let mut pairs = quotes();
        loop {
            let open = pairs.next()?.0;
            let close = pairs.find(|(_, _, escaped)| !escaped)?.0;
            if open <= pos.byte && pos.byte <= close {
                break (open, close);
            }
        }
    } else {
        let open = quotes()
            .take_while(|(byte, _, _)| *byte < pos.byte)
            .filter(|(_, _, escaped)| !escaped)
            .last()
            .map(|(byte, _, _)| byte)
            .or_else(|| {
                quotes()
                    .find(|(byte, _, _)| *byte >= pos.byte)
                    .map(|(byte, _, _)| byte)
            })?;
        let close = quotes()
            .find(|(byte, _, escaped)| *byte > open && !escaped)?
            .0;
        (open, close)
    };
    let mut start = Pos { byte: open, ..pos };
    let mut end = Cursor::new(buffer, Pos { byte: close, ..pos });
    end.inc();
    if around {
        if matches!(end.character(), Some(' ' | '\t')) {
            while matches!(end.character(), Some(' ' | '\t')) {
                end.inc();
            }
        } else {
            let mut prior = Cursor::new(buffer, start);
            // 前側はVimがバイト単位で調べるため、結合文字付き空白を含めない。
            while prior.left()
                && matches!(prior.character(), Some(' ' | '\t'))
                && line.next_boundary(prior.pos.byte) == Some(prior.pos.byte + 1)
            {
                start = prior.pos;
            }
        }
    } else if count < 2 {
        start.byte = open + 1;
        end.pos.byte = close;
    }
    Some((start, end.pos, MotionKind::Exclusive))
}
fn paren(buffer: &Buffer, pos: Pos, count: u32, around: bool) -> Option<(Pos, Pos, MotionKind)> {
    paren_from(buffer, pos, count, around, true)
}
fn paren_from(
    buffer: &Buffer,
    pos: Pos,
    count: u32,
    around: bool,
    skip_opening: bool,
) -> Option<(Pos, Pos, MotionKind)> {
    let mut from = Cursor::new(buffer, pos);
    if skip_opening && from.character() == Some('(') {
        from.inc();
    }
    let mut backward = from;
    let first = backward.find('(', false);
    let forward = first.is_none();
    let open = if let Some(open) = first {
        open
    } else {
        from.find('(', true)?
    };
    let mut open = Cursor::new(buffer, open);
    for _ in 1..count {
        let next = open.find('(', forward)?;
        open.pos = next;
    }
    let mut end = open;
    end.find(')', true)?;
    if around {
        return Some((open.pos, end.pos, MotionKind::Inclusive));
    }
    open.incl();
    let start = open.pos;
    let mut sol = end.pos.byte == 0;
    end.decl();
    while end.indent() {
        sol = true;
        if end.decl() != 0 {
            break;
        }
    }
    let kind = if sol {
        end.incl();
        MotionKind::Exclusive
    } else if (start.line, start.byte) <= (end.pos.line, end.pos.byte) {
        MotionKind::Inclusive
    } else {
        end.pos = start;
        MotionKind::Exclusive
    };
    Some((start, end.pos, kind))
}
