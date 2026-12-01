use super::{Buffer, Cursor, MotionKind, Pos, TextObject};
fn order(pos: Pos) -> (usize, usize) {
    (pos.line, pos.byte)
}
pub(crate) fn select(
    buffer: &Buffer,
    anchor: Pos,
    pos: Pos,
    object: TextObject,
    count: u32,
) -> Result<(Pos, Pos), (Pos, Pos)> {
    match object {
        TextObject::InnerWord | TextObject::AroundWord => {
            word(buffer, anchor, pos, count, object == TextObject::AroundWord)
        }
        TextObject::InnerQuote | TextObject::AroundQuote => quote(
            buffer,
            anchor,
            pos,
            count,
            object == TextObject::AroundQuote,
        )
        .ok_or((anchor, pos)),
        TextObject::InnerParen | TextObject::AroundParen => paren(
            buffer,
            anchor,
            pos,
            count,
            object == TextObject::AroundParen,
            ('(', ')'),
        )
        .ok_or((anchor, pos)),
        TextObject::WordBig { around } => word_sized(buffer, anchor, pos, count, around, true),
        TextObject::OtherQuote { quote: q, around } => {
            quote_char(buffer, anchor, pos, count, around, q).ok_or((anchor, pos))
        }
        TextObject::Block { open, around } => {
            paren(buffer, anchor, pos, count, around, super::block_pair(open)).ok_or((anchor, pos))
        }
        TextObject::Paragraph { .. } => unreachable!("linewise paragraph selection"),
    }
}
fn word(
    buffer: &Buffer,
    anchor: Pos,
    pos: Pos,
    count: u32,
    around: bool,
) -> Result<(Pos, Pos), (Pos, Pos)> {
    word_sized(buffer, anchor, pos, count, around, false)
}
fn word_sized(
    buffer: &Buffer,
    mut anchor: Pos,
    pos: Pos,
    count: u32,
    around: bool,
    big: bool,
) -> Result<(Pos, Pos), (Pos, Pos)> {
    let mut cursor = Cursor::with_big(buffer, pos, big);
    let mut remaining = count;
    let mut include_white = false;
    let mut inclusive = true;
    let mut start = pos;
    if anchor == pos {
        cursor.back_in_line();
        start = cursor.pos;
        if (cursor.class() == 0) == around {
            if !cursor.end_word() {
                return Err((anchor, cursor.pos));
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
        anchor = start;
        remaining -= 1;
    }
    while remaining > 0 {
        inclusive = true;
        if order(cursor.pos) < order(anchor) {
            if cursor.decl() < 0 {
                return Err((anchor, cursor.pos));
            }
            if around != (cursor.class() != 0) {
                let class = cursor.class();
                if cursor.dec() < 0 {
                    return Err((anchor, cursor.pos));
                }
                if class == 0 || cursor.class() == class {
                    while cursor.class() == 0 {
                        if cursor.pos.byte == 0 && cursor.character().is_none() {
                            break;
                        }
                        if cursor.dec() < 0 {
                            return Ok((anchor, cursor.pos));
                        }
                    }
                    cursor.back_in_line();
                } else {
                    cursor.inc();
                }
            } else {
                let class = cursor.class();
                let status = cursor.dec();
                if status < 0 {
                    return Err((anchor, cursor.pos));
                }
                if status != 1 {
                    if class != 0 {
                        while cursor.class() == class {
                            if cursor.dec() != 0 {
                                break;
                            }
                        }
                    }
                    while cursor.class() == 0 {
                        if cursor.pos.byte == 0 && cursor.character().is_none() {
                            break;
                        }
                        if cursor.dec() != 0 {
                            break;
                        }
                    }
                }
                cursor.incl();
            }
        } else {
            if cursor.incl() < 0 {
                return Err((anchor, cursor.pos));
            }
            if around != (cursor.class() == 0) {
                if !cursor.forward_word() && remaining > 1 {
                    return Err((anchor, cursor.pos));
                }
                if !cursor.left() {
                    inclusive = false;
                }
            } else if !cursor.end_word() {
                return Err((anchor, cursor.pos));
            }
        }
        remaining -= 1;
    }
    if include_white && (cursor.class() != 0 || (cursor.pos.byte == 0 && !inclusive)) {
        let mut prior = Cursor::with_big(buffer, start, big);
        if prior.left() {
            prior.back_in_line();
            if prior.class() == 0 && prior.pos.byte > 0 {
                anchor = prior.pos;
            }
        }
    }
    Ok((anchor, cursor.pos))
}

fn paren(
    buffer: &Buffer,
    anchor: Pos,
    pos: Pos,
    count: u32,
    around: bool,
    pair: (char, char),
) -> Option<(Pos, Pos)> {
    let (first, last) = if order(anchor) <= order(pos) {
        (anchor, pos)
    } else {
        (pos, anchor)
    };
    let mut count = count;
    loop {
        let (start, end, kind) =
            super::paren_from(buffer, first, count, around, anchor == pos, pair)?;
        let mut cursor = Cursor::new(buffer, end);
        if kind == MotionKind::Exclusive {
            if end.byte == 0 && end.line > 0 {
                cursor.dec();
            } else if end.byte < buffer.line_content(end.line)?.len_bytes() {
                cursor.decl();
            }
        }
        // current_block(): an inner area that is not bigger than the Visual
        // area grows to the next enclosing block, for every pair, even when
        // it is a single position (pinned 8.2.3995; Vim 9.1 stops there).
        if !around && order(start) >= order(first) && order(cursor.pos) <= order(last) {
            count = count.checked_add(1)?;
            continue;
        }
        return Some((start, cursor.pos));
    }
}
struct PhysicalLine {
    bytes: Vec<u8>,
    boundaries: Vec<(usize, usize)>,
}
impl PhysicalLine {
    fn new(buffer: &Buffer, row: usize) -> Self {
        let line = buffer.line_content(row).unwrap();
        let mut bytes = Vec::new();
        let mut boundaries = Vec::new();
        for (at, c) in line.char_indices() {
            boundaries.push((bytes.len(), at));
            if let Some(raw) = line.raw_byte_at(at) {
                bytes.push(raw);
            } else {
                let mut encoded = [0; 4];
                bytes.extend_from_slice(c.encode_utf8(&mut encoded).as_bytes());
            }
        }
        boundaries.push((bytes.len(), line.len_bytes()));
        Self { bytes, boundaries }
    }
    fn at(&self, byte: usize) -> u8 {
        self.bytes.get(byte).copied().unwrap_or(0)
    }
    fn escaped(&self, byte: usize) -> bool {
        self.bytes[..byte]
            .iter()
            .rev()
            .take_while(|&&c| c == b'\\')
            .count()
            % 2
            == 1
    }
    fn next_quote(&self, q: u8, from: usize, skip_escaped: bool) -> Option<usize> {
        (from..self.bytes.len())
            .find(|&at| self.at(at) == q && (!skip_escaped || !self.escaped(at)))
    }
    fn prev_quote(&self, q: u8, before: usize, skip_escaped: bool) -> usize {
        (0..before.min(self.bytes.len()))
            .rev()
            .find(|&at| self.at(at) == q && (!skip_escaped || !self.escaped(at)))
            .unwrap_or(0)
    }
    fn previous(&self, byte: usize) -> usize {
        let at = self
            .boundaries
            .partition_point(|&(native, _)| native < byte);
        self.boundaries[at.saturating_sub(1)].0
    }
    fn internal(&self, byte: usize) -> usize {
        let at = self
            .boundaries
            .partition_point(|&(native, _)| native <= byte);
        self.boundaries[at.saturating_sub(1)].1
    }
}
fn quote(buffer: &Buffer, anchor: Pos, pos: Pos, count: u32, around: bool) -> Option<(Pos, Pos)> {
    quote_char(buffer, anchor, pos, count, around, '"')
}
fn quote_char(
    buffer: &Buffer,
    anchor: Pos,
    pos: Pos,
    count: u32,
    around: bool,
    quote: char,
) -> Option<(Pos, Pos)> {
    let q = quote as u8;
    if anchor.line != pos.line {
        return None;
    }
    let line = PhysicalLine::new(buffer, pos.line);
    let a = buffer.native_byte_column(anchor)?;
    let c = buffer.native_byte_column(pos)?;
    let empty = a == c;
    let before = a < c;
    let (left, right) = if before { (a, c) } else { (c, a) };
    let inside = !empty
        && left > 0
        && line.at(left - 1) == q
        && line.at(right) != 0
        && line.at(right + 1) == q;
    let selected = !empty && (left..=right).any(|at| line.at(at) == q);
    let (mut start, mut end);
    if !empty && line.at(c) == q {
        if before {
            start = line.next_quote(q, c + 1, false)?;
            end = if let Some(close) = line.next_quote(q, start + 1, true) {
                close
            } else {
                let close = start;
                start = c;
                close
            };
        } else {
            end = line.prev_quote(q, c, false);
            if line.at(end) != q {
                return None;
            }
            start = line.prev_quote(q, end, true);
            if line.at(start) != q {
                start = end;
                end = c;
            }
        }
    } else if line.at(c) == q || !empty {
        let target = if empty {
            c
        } else if before {
            line.next_quote(q, c, false)?
        } else {
            line.prev_quote(q, c, false)
        };
        let mut from = 0;
        loop {
            start = line.next_quote(q, from, false)?;
            if start > target {
                return None;
            }
            end = line.next_quote(q, start + 1, true)?;
            if start <= target && target <= end {
                break;
            }
            from = end + 1;
        }
    } else {
        start = line.prev_quote(q, c, true);
        if line.at(start) != q {
            start = line.next_quote(q, start, false)?;
        }
        end = line.next_quote(q, start + 1, true)?;
    }
    if around {
        if matches!(line.at(end + 1), b' ' | b'\t') {
            while matches!(line.at(end + 1), b' ' | b'\t') {
                end += 1;
            }
        } else {
            while start > 0 && matches!(line.at(start - 1), b' ' | b'\t') {
                start -= 1;
            }
        }
    }
    if !around && count < 2 && (empty || !inside) {
        start += 1;
    }
    let mut next_anchor = a;
    if empty
        || (before && !selected && (inside || (line.at(a) != q && (a == 0 || line.at(a - 1) != q))))
    {
        next_anchor = start;
    }
    if around || count > 1 || (!empty && inside) {
        end += 1;
    }
    let cursor = if empty || before {
        line.previous(end)
    } else {
        if inside || (!selected && line.at(a) != q && (line.at(a) == 0 || line.at(a + 1) != q)) {
            next_anchor = line.previous(end);
        }
        start
    };
    Some((
        Pos {
            byte: line.internal(next_anchor),
            ..pos
        },
        Pos {
            byte: line.internal(cursor),
            ..pos
        },
    ))
}
