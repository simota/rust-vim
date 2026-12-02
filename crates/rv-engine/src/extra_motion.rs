//! Everyday motions beyond the M1/M2 stage table: `f` `F` `t` `T` `;` `,`,
//! `E` `ge` `gE`, `%` and `N%`, `{` `}`, `H` `M` `L`, and the identifier
//! searches `*` `#` `g*` `g#`. Each follows the Vim 8.2 function named in its
//! comment.
use crate::{Editor, Motion, MotionKind};
use rv_core::{Buffer, Pos};

/// The last `f` `F` `t` `T` for `;` and `,` (Vim's `lastc`, `lastcdir`, `lastctype`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LastFind {
    pub(crate) target: Option<char>,
    pub(crate) forward: bool,
    pub(crate) till: bool,
}

/// Result of a motion: the destination, its kind, and whether it is a jump.
pub(crate) struct Reached {
    pub(crate) pos: Pos,
    pub(crate) kind: MotionKind,
    pub(crate) jump: bool,
}

impl Motion {
    pub(crate) fn is_extra(self) -> bool {
        matches!(
            self,
            Self::RelativeMark { .. }
                | Self::Find { .. }
                | Self::RepeatFind { .. }
                | Self::WordEndBack
                | Self::WordEndBackBig
                | Self::UnmatchedParen { .. }
                | Self::UnmatchedBrace { .. }
                | Self::Section { .. }
                | Self::CommentBoundary { .. }
                | Self::ConditionalBoundary { .. }
                | Self::MatchPair
                | Self::Percent
                | Self::ParagraphForward
                | Self::ParagraphBack
                | Self::ScreenTop
                | Self::ScreenMiddle
                | Self::ScreenBottom
        )
    }
}

/// The text of a line without its line break.
fn line_text(buffer: &Buffer, line: usize) -> Option<String> {
    let mut text = buffer.line(line)?;
    if text.ends_with('\n') {
        text.pop();
    }
    Some(text)
}

/// Vim's `searchc()`: the byte of the count-th `target` in the line.
fn find_in_line(
    buffer: &Buffer,
    pos: Pos,
    target: char,
    forward: bool,
    till: bool,
    count: u32,
    mut stop: bool,
) -> Option<usize> {
    let line = buffer.line_content(pos.line)?;
    let text = line_text(buffer, pos.line)?;
    let mut byte = pos.byte;
    for _ in 0..count {
        loop {
            if forward {
                byte = line.next_boundary(byte)?;
                if byte >= line.len_bytes() {
                    return None;
                }
            } else {
                byte = line.previous_boundary(byte)?;
            }
            if stop && text[byte..].starts_with(target) {
                break;
            }
            stop = true;
        }
    }
    if till {
        byte = if forward {
            line.previous_boundary(byte)?
        } else {
            line.next_boundary(byte)?
        };
    }
    Some(byte)
}

/// Vim's `bckend_word(count, bigword, FALSE)` for `ge` and `gE`.
fn word_end_back(buffer: &Buffer, pos: Pos, big: bool, count: u32) -> (Pos, bool) {
    let class = |pos: Pos| -> u32 {
        let line = buffer.line_content(pos.line).expect("word line");
        let class = line.native_character(pos.byte).map_or(0, |(value, _)| {
            char::from_u32(value).map_or(2, crate::word_class)
        });
        if big && class != 0 { 1 } else { class }
    };
    let dec = |pos: &mut Pos| -> bool {
        let line = buffer.line_content(pos.line).expect("word line");
        if let Some(byte) = line.previous_boundary(pos.byte) {
            pos.byte = byte;
            true
        } else if pos.line > 0 {
            pos.line -= 1;
            pos.byte = buffer
                .line_content(pos.line)
                .expect("word line")
                .len_bytes();
            true
        } else {
            false
        }
    };
    let mut pos = pos;
    for _ in 0..count {
        let start = class(pos);
        if !dec(&mut pos) {
            return (pos, false);
        }
        if start != 0 {
            while class(pos) == start {
                if !dec(&mut pos) {
                    return (pos, true);
                }
            }
        }
        while class(pos) == 0 {
            if pos.byte == 0 && buffer.line_content(pos.line).is_some_and(|l| l.is_empty()) {
                break;
            }
            if !dec(&mut pos) {
                return (pos, true);
            }
        }
    }
    (pos, true)
}

pub(super) const DEFAULT_SECTIONS: &str = "SHNHH HUnhsh";
pub(super) const DEFAULT_PARAGRAPHS: &str = "IPLPPPQPP TPHPLIPpLpItpplpipbp";

#[derive(Clone, Copy)]
pub(super) struct ParagraphMacros<'a> {
    sections: &'a [u8],
    paragraphs: &'a [u8],
}

impl Editor {
    pub(super) fn paragraph_macros(&self) -> ParagraphMacros<'_> {
        let value = |name| match self.option(name) {
            Some(crate::OptionValue::Str(text)) => text.as_encoded_bytes(),
            _ => unreachable!("paragraph and section options are strings"),
        };
        ParagraphMacros {
            sections: value("sections"),
            paragraphs: value("paragraphs"),
        }
    }
}

impl ParagraphMacros<'_> {
    pub(super) const DEFAULT: Self = Self {
        sections: DEFAULT_SECTIONS.as_bytes(),
        paragraphs: DEFAULT_PARAGRAPHS.as_bytes(),
    };

    pub(super) fn starts(self, line: rv_core::Line<'_>, section: bool) -> bool {
        match line.native_byte_at(0) {
            None => !section,
            Some(12) => true,
            Some(b'.') => {
                let s0 = line.native_byte_at(1).unwrap_or(0);
                // A preserved raw byte occupies two storage bytes.
                let after_first = if line.raw_byte_at(1).is_some() { 3 } else { 2 };
                let s1 = line.native_byte_at(after_first).unwrap_or(0);
                let in_macro = |option: &[u8]| {
                    option.chunks(2).any(|pair| {
                        let m0 = pair[0];
                        let m1 = pair.get(1).copied().unwrap_or(0);
                        (m0 == s0 || (m0 == b' ' && (s0 == 0 || s0 == b' ')))
                            && (m1 == s1
                                || ((m1 == 0 || m1 == b' ') && (s0 == 0 || s1 == 0 || s1 == b' ')))
                    })
                };
                in_macro(self.sections) || (!section && in_macro(self.paragraphs))
            }
            _ => false,
        }
    }
}

/// Vim's `findpar()`: the destination and whether the motion became inclusive.
pub(super) fn paragraph_or_section(
    buffer: &Buffer,
    line: usize,
    motion: Motion,
    count: u32,
    operating: bool,
    macros: ParagraphMacros<'_>,
) -> Option<(Pos, bool)> {
    let section = matches!(motion, Motion::Section { .. });
    let forward = matches!(
        motion,
        Motion::Section { forward: true, .. } | Motion::ParagraphForward
    );
    let closing = matches!(motion, Motion::Section { closing: true, .. });
    let include_close = operating && section && forward && !closing;
    let last = buffer.line_count() - 1;
    let mut current = line;
    let mut remaining = count;
    while remaining > 0 {
        remaining -= 1;
        let mut skipped = false;
        let mut first = true;
        loop {
            let content = buffer.line_content(current)?;
            if !content.is_empty() {
                skipped = true;
            }
            if !first && skipped {
                let boundary = match content.native_byte_at(0) {
                    Some(b'{') => section && !closing,
                    Some(b'}') => closing || include_close,
                    Some(b'.' | 12) | None => macros.starts(content, section),
                    _ => false,
                };
                if boundary {
                    break;
                }
            }
            first = false;
            let next = if forward {
                (current < last).then(|| current + 1)
            } else {
                current.checked_sub(1)
            };
            match next {
                Some(next) => current = next,
                None => {
                    if remaining > 0 {
                        return None;
                    }
                    break;
                }
            }
        }
    }
    if include_close && buffer.line_content(current)?.chars().next() == Some('}') {
        if current == last {
            return Some((
                Pos {
                    line: current,
                    byte: 0,
                },
                false,
            ));
        }
        current += 1;
    }
    if current == last && (!section || include_close) {
        let text = buffer.line_content(current)?;
        if !text.is_empty() {
            let byte = text.previous_boundary(text.len_bytes()).unwrap_or(0);
            return Some((
                Pos {
                    line: current,
                    byte,
                },
                true,
            ));
        }
    }
    Some((
        Pos {
            line: current,
            byte: 0,
        },
        false,
    ))
}

fn char_at(text: &str, byte: usize) -> Option<char> {
    text.get(byte..)?.chars().next()
}

fn skip_white(bytes: &[u8], mut at: usize) -> usize {
    while matches!(bytes.get(at), Some(b' ' | b'\t')) {
        at += 1;
    }
    at
}

/// Counts backslashes before `col` (Vim's repeated `check_prevcol`).
fn backslashes_before(bytes: &[u8], col: usize) -> usize {
    bytes[..col]
        .iter()
        .rev()
        .take_while(|&&b| b == b'\\')
        .count()
}

fn pair_of(c: char) -> Option<(char, bool)> {
    Some(match c {
        '(' => (')', false),
        '{' => ('}', false),
        '[' => (']', false),
        ')' => ('(', true),
        '}' => ('{', true),
        ']' => ('[', true),
        _ => return None,
    })
}

/// Vim's `check_linecomment()` for non-Lisp buffers: the byte of a `//`
/// comment outside a string, or `usize::MAX`.
fn line_comment(bytes: &[u8]) -> usize {
    let mut at = 0;
    let mut in_string = false;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' if at + 1 < bytes.len() => {
                at += 2;
                continue;
            }
            b'"' => in_string = !in_string,
            b'/' if !in_string && bytes.get(at + 1) == Some(&b'/') => {
                let prev = at.checked_sub(1).map(|p| bytes[p]);
                if prev != Some(b'*') || bytes.get(at + 2) != Some(&b'*') {
                    return at;
                }
            }
            _ => {}
        }
        at += 1;
    }
    usize::MAX
}

/// Vim's `findmatchlimit()` with the default 'matchpairs' and
/// 'cpoptions' (smart matching). Returns the match and whether the motion is
/// linewise (preprocessor lines).
pub(super) fn find_match(
    buffer: &Buffer,
    start: Pos,
    motion: Motion,
    mut remaining: u32,
) -> Option<(Pos, bool)> {
    let mut last = None;
    let count_lines = buffer.line_count();
    let mut line = start.line;
    let mut linep = line_text(buffer, line)?;
    let mut col = start.byte;
    let mut hash_dir = 0i32;
    let mut comment_dir = 0i32;
    let mut backwards = false;
    let mut initc = '\0';
    let mut findc = '\0';
    let mut match_escaped = false;
    let comment_motion = matches!(motion, Motion::CommentBoundary { .. });
    if let Motion::CommentBoundary { forward } = motion {
        backwards = !forward;
        comment_dir = if forward { 1 } else { -1 };
    } else if let Motion::ConditionalBoundary { forward } = motion {
        hash_dir = if forward { 1 } else { -1 };
    } else if let Motion::UnmatchedBrace { forward } | Motion::UnmatchedParen { forward } = motion {
        let (open, close) = if matches!(motion, Motion::UnmatchedBrace { .. }) {
            ('{', '}')
        } else {
            ('(', ')')
        };
        (initc, findc) = if forward {
            (open, close)
        } else {
            (close, open)
        };
        backwards = !forward;
    } else {
        let bytes = linep.as_bytes();
        let first = skip_white(bytes, 0);
        if bytes.get(first) == Some(&b'#') && col <= first {
            let rest = &bytes[skip_white(bytes, first + 1)..];
            if rest.starts_with(b"if") || rest.starts_with(b"endif") || rest.starts_with(b"el") {
                hash_dir = 1;
            }
        } else if bytes.get(col) == Some(&b'/') {
            if bytes.get(col + 1) == Some(&b'*') {
                comment_dir = 1;
                col += 1;
            } else if col > 0 && bytes[col - 1] == b'*' {
                comment_dir = -1;
                backwards = true;
                col -= 1;
            }
        } else if bytes.get(col) == Some(&b'*') {
            if bytes.get(col + 1) == Some(&b'/') {
                comment_dir = -1;
                backwards = true;
            } else if col > 0 && bytes[col - 1] == b'/' {
                comment_dir = 1;
            }
        }
        if hash_dir == 0 && comment_dir == 0 {
            if col >= bytes.len() && col > 0 {
                col = linep.floor_char_boundary(col - 1);
            }
            while let Some(c) = char_at(&linep, col) {
                if let Some((other, back)) = pair_of(c) {
                    initc = c;
                    findc = other;
                    backwards = back;
                    break;
                }
                col += c.len_utf8();
            }
            if findc == '\0' {
                if bytes.get(first) == Some(&b'#') {
                    hash_dir = 1;
                } else {
                    return None;
                }
            } else {
                match_escaped = backslashes_before(bytes, col) % 2 == 1;
            }
        }
    }
    if hash_dir != 0 {
        let explicit = matches!(motion, Motion::ConditionalBoundary { .. });
        let dir = if explicit {
            hash_dir
        } else {
            let bytes = linep.as_bytes();
            let rest = &bytes[skip_white(bytes, skip_white(bytes, 0) + 1)..];
            if rest.starts_with(b"if") || rest.starts_with(b"el") {
                1
            } else if rest.starts_with(b"endif") {
                -1
            } else {
                return None;
            }
        };
        let mut count = 0usize;
        loop {
            if dir > 0 {
                if line + 1 >= count_lines {
                    return last;
                }
                line += 1;
            } else {
                if line == 0 {
                    return last;
                }
                line -= 1;
            }
            let text = line_text(buffer, line)?;
            let bytes = text.as_bytes();
            let hash = skip_white(bytes, 0);
            if bytes.get(hash) != Some(&b'#') {
                continue;
            }
            let found = Pos { line, byte: hash };
            let rest = &bytes[skip_white(bytes, hash + 1)..];
            let opening = rest.starts_with(b"if");
            let closing = rest.starts_with(b"endif");
            if (dir > 0 && opening) || (dir < 0 && closing) {
                count += 1;
                continue;
            } else if (dir > 0 && closing) || (dir < 0 && opening) {
                if count > 0 {
                    count -= 1;
                    continue;
                }
            } else if count != 0 || !rest.starts_with(b"el") || (dir < 0 && !explicit) {
                continue;
            }
            last = Some((found, true));
            remaining -= 1;
            if remaining == 0 {
                return last;
            }
        }
    }

    let mut comment_col = if backwards && comment_dir != 0 {
        line_comment(linep.as_bytes())
    } else {
        usize::MAX
    };
    let mut do_quotes: i32 = -1;
    let mut start_in_quotes: Option<bool> = None;
    let mut inquote = false;
    let mut count = 0usize;
    let mut match_pos: Option<Pos> = None;
    loop {
        // Advance one character.
        if backwards {
            if col == 0 {
                if line == 0 {
                    return match_pos.map(|pos| (pos, false)).or(last);
                }
                line -= 1;
                linep = line_text(buffer, line)?;
                col = linep.len();
                do_quotes = -1;
                if comment_dir != 0 {
                    comment_col = line_comment(linep.as_bytes());
                }
            } else {
                col = linep.floor_char_boundary(col - 1);
            }
        } else if col >= linep.len() {
            if line + 1 >= count_lines {
                return last;
            }
            line += 1;
            linep = line_text(buffer, line)?;
            col = 0;
            do_quotes = -1;
        } else {
            col += char_at(&linep, col).map_or(1, char::len_utf8);
        }
        let bytes = linep.as_bytes();
        let at = |i: usize| bytes.get(i).copied().unwrap_or(0);

        if comment_dir != 0 {
            if comment_dir > 0 {
                if at(col) == b'*' && at(col + 1) == b'/' {
                    col += 1;
                    last = Some((Pos { line, byte: col }, false));
                    remaining -= 1;
                    if remaining == 0 {
                        return last;
                    }
                }
            } else {
                if col == 0 {
                    continue;
                }
                if at(col - 1) == b'/'
                    && at(col) == b'*'
                    && (col == 1 || at(col - 2) != b'*')
                    && col < comment_col
                {
                    match_pos = Some(Pos {
                        line,
                        byte: col - 1,
                    });
                } else if at(col - 1) == b'*' && at(col) == b'/' {
                    if let Some(pos) = match_pos.take() {
                        last = Some((pos, false));
                        remaining -= 1;
                        if remaining == 0 {
                            return last;
                        }
                    }
                    if col > 1 && at(col - 2) == b'/' && col <= comment_col {
                        last = Some((
                            Pos {
                                line,
                                byte: col - 2,
                            },
                            false,
                        ));
                        remaining -= 1;
                        if remaining == 0 {
                            return last;
                        }
                        col -= 2;
                    } else if !comment_motion {
                        return None;
                    }
                }
            }
            continue;
        }

        if do_quotes == -1 {
            let mut quotes = 0;
            let mut at_start = false;
            let mut i = 0;
            while i < bytes.len() {
                if i == col + usize::from(backwards) {
                    at_start = quotes & 1 == 1;
                }
                if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\'' || at(i + 1) != b'\'') {
                    quotes += 1;
                }
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 1;
                }
                i += 1;
            }
            do_quotes = i32::from(quotes & 1 == 0);
            if do_quotes == 0 {
                inquote = false;
                if bytes.last() == Some(&b'\\') {
                    do_quotes = 1;
                    if start_in_quotes.is_none() {
                        inquote = true;
                        start_in_quotes = Some(true);
                    } else if backwards {
                        inquote = true;
                    }
                }
                if line > 0 {
                    let previous = line_text(buffer, line - 1)?;
                    if previous.ends_with('\\') {
                        do_quotes = 1;
                        if start_in_quotes.is_none() {
                            inquote = at_start;
                            if inquote {
                                start_in_quotes = Some(true);
                            }
                        } else if !backwards {
                            inquote = true;
                        }
                    }
                }
            }
        }
        if start_in_quotes.is_none() {
            start_in_quotes = Some(false);
        }

        let c = char_at(&linep, col).unwrap_or('\0');
        match c {
            '\0' => {
                if col == 0 || at(col - 1) != b'\\' {
                    inquote = false;
                    start_in_quotes = Some(false);
                }
                continue;
            }
            '"' => {
                if do_quotes == 1 && backslashes_before(bytes, col).is_multiple_of(2) {
                    inquote = !inquote;
                    start_in_quotes = Some(false);
                }
                continue;
            }
            '\'' => {
                if backwards {
                    if col > 1 {
                        if at(col - 2) == b'\'' {
                            col -= 2;
                            continue;
                        } else if at(col - 2) == b'\\' && col > 2 && at(col - 3) == b'\'' {
                            col -= 3;
                            continue;
                        }
                    }
                } else if at(col + 1) != 0 {
                    if at(col + 1) == b'\\' && at(col + 2) != 0 && at(col + 3) == b'\'' {
                        col += 3;
                        continue;
                    } else if at(col + 2) == b'\'' {
                        col += 2;
                        continue;
                    }
                }
            }
            _ => {}
        }
        if (!inquote || start_in_quotes == Some(true)) && (c == initc || c == findc) {
            let escaped = backslashes_before(bytes, col) % 2 == 1;
            if escaped == match_escaped {
                if c == initc {
                    count += 1;
                } else {
                    if count == 0 {
                        last = Some((Pos { line, byte: col }, false));
                        remaining -= 1;
                        if remaining == 0 {
                            return last;
                        }
                        continue;
                    }
                    count -= 1;
                }
            }
        }
    }
}

/// Vim's `find_ident_under_cursor(FIND_IDENT|FIND_STRING)`: the start byte
/// and text of the keyword (or other non-blank text) at or after `byte`.
pub(crate) fn ident_under_cursor(text: &str, byte: usize) -> Option<(usize, &str)> {
    let class = |at: usize| char_at(text, at).map_or(0, crate::word_class);
    let mut col = byte;
    let mut found_class = 0;
    let mut pass = 0;
    for i in 0..2 {
        pass = i;
        col = byte;
        while col < text.len() {
            let this = class(col);
            if this != 0 && (i == 1 || this != 1) {
                break;
            }
            col += char_at(text, col).map_or(1, char::len_utf8);
        }
        let this = class(col);
        while col > 0 && this != 0 {
            let previous = text.floor_char_boundary(col - 1);
            let previous_class = class(previous);
            if this != previous_class {
                break;
            }
            col = previous;
        }
        found_class = this.min(2);
        if found_class == 2 {
            break;
        }
    }
    if col >= text.len() || (pass == 0 && found_class != 2) {
        return None;
    }
    let first = class(col);
    let mut end = col;
    while end < text.len() {
        let this = class(end);
        if (pass == 0 && this != first) || (pass == 1 && this == 0) {
            break;
        }
        end += char_at(text, end).map_or(1, char::len_utf8);
    }
    Some((col, &text[col..end]))
}

impl Editor {
    /// Resolves one of the motions in this module from the cursor, updating
    /// the remembered find for `f` `F` `t` `T`. `None` means Vim beeps.
    pub(super) fn reach_extra_motion(
        &mut self,
        motion: Motion,
        count: Option<u32>,
        operating: bool,
    ) -> Option<Reached> {
        let pos = self.windows[self.active_window].cursor;
        let count1 = count.unwrap_or(1).max(1);
        let char_motion = |pos: Pos, kind: MotionKind| Reached {
            pos,
            kind,
            jump: false,
        };
        match motion {
            Motion::RelativeMark { forward, linewise } => Some(Reached {
                pos: crate::marks::relative_mark(self.buffer(), pos, forward, linewise, count1)?,
                kind: motion.kind(),
                jump: true,
            }),
            Motion::Find {
                target,
                forward,
                till,
            } => {
                if !self.redo_keeps_find.take().is_some_and(|keep| keep) {
                    self.last_find = LastFind {
                        target: Some(target),
                        forward,
                        till,
                    };
                }
                let byte = find_in_line(self.buffer(), pos, target, forward, till, count1, true)?;
                Some(char_motion(
                    Pos { byte, ..pos },
                    if forward {
                        MotionKind::Inclusive
                    } else {
                        MotionKind::Exclusive
                    },
                ))
            }
            Motion::RepeatFind { reverse } => {
                let last = self.last_find;
                let target = last.target?;
                let forward = last.forward != reverse;
                let stop = !(count1 == 1 && last.till);
                let byte =
                    find_in_line(self.buffer(), pos, target, forward, last.till, count1, stop)?;
                Some(char_motion(
                    Pos { byte, ..pos },
                    if forward {
                        MotionKind::Inclusive
                    } else {
                        MotionKind::Exclusive
                    },
                ))
            }
            Motion::WordEndBack | Motion::WordEndBackBig => {
                let (next, ok) =
                    word_end_back(self.buffer(), pos, motion == Motion::WordEndBackBig, count1);
                let next = self.buffer().editing_floor_pos(next);
                if !ok {
                    // Vim leaves the cursor where the motion stopped and beeps.
                    self.set_cursor(next);
                    return None;
                }
                Some(char_motion(next, MotionKind::Inclusive))
            }
            Motion::MatchPair
            | Motion::UnmatchedBrace { .. }
            | Motion::UnmatchedParen { .. }
            | Motion::CommentBoundary { .. }
            | Motion::ConditionalBoundary { .. } => {
                let (next, linewise) = find_match(self.buffer(), pos, motion, count1)?;
                Some(Reached {
                    pos: next,
                    kind: if linewise {
                        MotionKind::Linewise
                    } else {
                        motion.kind()
                    },
                    jump: true,
                })
            }
            Motion::Percent => {
                let count = count?;
                if count > 100 {
                    return None;
                }
                let lines = self.buffer().line_count();
                let line = (count as usize * lines).div_ceil(100).max(1) - 1;
                Some(Reached {
                    pos: self.first_nonblank_of(line),
                    kind: MotionKind::Linewise,
                    jump: true,
                })
            }
            Motion::ParagraphForward | Motion::ParagraphBack | Motion::Section { .. } => {
                let (mut next, inclusive) = paragraph_or_section(
                    self.buffer(),
                    pos.line,
                    motion,
                    count1,
                    operating,
                    self.paragraph_macros(),
                )?;
                if !operating && matches!(motion, Motion::Section { .. }) {
                    next = self.first_nonblank_of(next.line);
                }
                Some(Reached {
                    pos: next,
                    kind: if inclusive {
                        MotionKind::Inclusive
                    } else {
                        MotionKind::Exclusive
                    },
                    jump: true,
                })
            }
            Motion::ScreenTop | Motion::ScreenMiddle | Motion::ScreenBottom => {
                let line = self.screen_line(motion, count);
                Some(Reached {
                    pos: self.first_nonblank_of(line),
                    kind: MotionKind::Linewise,
                    jump: true,
                })
            }
            _ => unreachable!("not an extra motion"),
        }
    }

    fn first_nonblank_of(&self, line: usize) -> Pos {
        let pos = Pos { line, byte: 0 };
        crate::motion::destination(self.buffer(), pos, '^', None, 1).map_or(pos, |(pos, _)| pos)
    }

    /// Moves the cursor with an extra motion outside an operator.
    pub(super) fn execute_extra_motion(&mut self, motion: Motion, count: Option<u32>) {
        let Some(reached) = self.reach_extra_motion(motion, count, false) else {
            self.flush_generated_input();
            return;
        };
        self.last_motion_kind = reached.kind;
        if reached.jump {
            self.set_pcmark();
        }
        let mut next = reached.pos;
        if matches!(motion, Motion::ScreenTop | Motion::ScreenBottom) {
            let line = self.correct_screen_line(next.line);
            if line != next.line {
                next = self.first_nonblank_of(line);
            }
        }
        if !matches!(self.mode, crate::Mode::Visual { .. }) {
            let line = self.buffer().line_content(next.line).expect("motion line");
            if next.byte >= line.len_bytes() {
                next.byte = line.previous_boundary(line.len_bytes()).unwrap_or(0);
            }
        }
        self.set_cursor(next);
        self.windows[self.active_window].desired_column = None;
    }

    /// Applies an operator over an extra motion.
    pub(super) fn operate_extra_motion(
        &mut self,
        op: crate::Operator,
        motion: Motion,
        count: Option<u32>,
        register: Option<crate::RegisterName>,
    ) {
        let pos = self.windows[self.active_window].cursor;
        let Some(reached) = self.reach_extra_motion(motion, count, true) else {
            self.cancel_change();
            return;
        };
        if reached.jump {
            self.set_pcmark();
        }
        let Some(result) =
            crate::operator_motion::normalize(self.buffer(), pos, reached.pos, reached.kind, op)
        else {
            self.cancel_change();
            return;
        };
        self.last_motion_kind = result.kind;
        let numbered = matches!(
            motion,
            Motion::MatchPair | Motion::ParagraphForward | Motion::ParagraphBack
        );
        let backward_lines = op == crate::Operator::Yank
            && result.kind == MotionKind::Linewise
            && result.range.start.line < pos.line;
        self.operate_range(op, result, register, numbered);
        if backward_lines {
            self.set_cursor(reached.pos);
        }
    }

    /// `*` `#` `g*` `g#` (Vim's `nv_ident` and `normal_search`).
    pub(super) fn search_ident(
        &mut self,
        forward: bool,
        whole: bool,
        op: Option<crate::Operator>,
        register: Option<crate::RegisterName>,
        count: Option<u32>,
    ) {
        let cursor = self.windows[self.active_window].cursor;
        let text = line_text(self.buffer(), cursor.line).expect("cursor line");
        let Some((start, ident)) = ident_under_cursor(&text, cursor.byte) else {
            self.cancel_change();
            self.report_text_cursor_message("E348: No string under cursor".into());
            self.flush_generated_input();
            return;
        };
        let magic = self.magic();
        let escaped: &[char] = match (forward, magic) {
            (true, true) => &['/', '.', '*', '~', '[', '^', '$', '\\'],
            (true, false) => &['/', '^', '$', '\\'],
            (false, true) => &['/', '?', '.', '*', '~', '[', '^', '$', '\\'],
            (false, false) => &['/', '?', '^', '$', '\\'],
        };
        let keyword = |c: Option<char>| c.is_some_and(|c| crate::word_class(c) >= 2);
        let mut pattern = String::new();
        if whole && keyword(ident.chars().next()) {
            pattern.push_str("\\<");
        }
        for c in ident.chars() {
            if escaped.contains(&c) {
                pattern.push('\\');
            }
            pattern.push(c);
        }
        if whole && keyword(ident.chars().last()) {
            pattern.push_str("\\>");
        }
        self.search_start_override = Some(Pos {
            line: cursor.line,
            byte: start,
        });
        let pattern: rv_core::ByteText = pattern.into();
        self.add_search_history(&pattern, if forward { '/' } else { '?' });
        self.set_command_search_pattern(pattern);
        self.search_no_smartcase = true;
        self.search_offset = Default::default();
        self.search_forward = forward;
        self.repeat_search(false, count, op, register);
    }
}

#[cfg(test)]
mod paragraph_macro_tests {
    use super::*;

    #[test]
    fn macro_names_match_original_file_bytes() {
        let buffer = Buffer::with_empty_buffer(
            rv_core::ByteText::from_bytes(b".\xffA\n.\xc3\xbfA\n.\xffB\n."),
            false,
        );
        let macros = ParagraphMacros {
            sections: b"\xffA",
            paragraphs: b"\xc3\xbf",
        };
        for (row, section, paragraph) in [
            (0, true, true),
            (1, false, true),
            (2, false, false),
            (3, false, false),
        ] {
            let line = buffer.line_content(row).unwrap();
            assert_eq!(macros.starts(line, true), section);
            assert_eq!(macros.starts(line, false), paragraph);
        }
    }
}
