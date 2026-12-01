use crate::{Error, ParseErrorKind};
const POSIX_NAMES: &[&str] = &[
    "alnum",
    "alpha",
    "blank",
    "cntrl",
    "digit",
    "graph",
    "lower",
    "print",
    "punct",
    "space",
    "upper",
    "xdigit",
    "tab",
    "return",
    "backspace",
    "escape",
    "ident",
    "keyword",
    "fname",
];
fn buffer_character(character: char, string_mode: bool) -> char {
    if character == '\n' && !string_mode {
        '\0'
    } else {
        character
    }
}
// Fixed Native recognizes only these range spellings as builtin classes.
fn collection_width(source: &str) -> Option<usize> {
    let (negated, source) = source
        .strip_prefix('^')
        .map_or((false, source), |s| (true, s));
    let bytes = source.as_bytes();
    let mut at = 0;
    let mut config = 0;
    let mut newline = false;
    while at < bytes.len() {
        if at + 2 < bytes.len() && bytes[at + 1] == b'-' {
            config |= match &bytes[at..at + 3] {
                b"0-9" => 2,
                b"0-7" => 4,
                b"a-z" => 16,
                b"A-Z" => 8,
                b"a-f" => 64,
                b"A-F" => 32,
                _ => return Some(21),
            };
            at += 3;
        } else if bytes[at..].starts_with(br"\n") {
            newline = true;
            at += 2;
        } else if bytes[at] == b'\n' || bytes[at] == 0 {
            newline = true;
            at += 1;
        } else if bytes[at] == b'_' {
            config |= 1;
            at += 1;
        } else {
            return Some(21);
        }
    }
    let width = match config {
        2 | 4 | 98 if !negated => 1,
        2 | 4 | 98 | 27 | 25 | 24 | 16 | 8 => 3,
        _ => return Some(21),
    };
    (!newline).then_some(width)
}
// Native advances by the emitted scalar's UTF-8 size even when its old source
// pointer points at a continuation byte in a quoted composing atom.
fn quoted_composing_width(first: char, source: &str) -> usize {
    let mut width = first.len_utf8();
    while width < source.len() {
        let c = if source.is_char_boundary(width) {
            source[width..]
                .chars()
                .next()
                .expect("quoted composing tail")
        } else {
            char::from(source.as_bytes()[width])
        };
        width += c.len_utf8();
    }
    width
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Case {
    #[default]
    Options,
    Ignore,
    Sensitive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Ahead,
    NotAhead,
    Behind,
    NotBehind,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClassItem {
    Char(char),
    Range(char, char),
    NativeChar(rv_core::NativeCodepoint),
    NativeRange(rv_core::NativeCodepoint, rv_core::NativeCodepoint),
    Named(String),
}
impl ClassItem {
    fn point(&self) -> Option<rv_core::NativeCodepoint> {
        match self {
            Self::Char(c) => Some((*c).into()),
            Self::NativeChar(c) => Some(*c),
            _ => None,
        }
    }
    fn native_point(value: rv_core::NativeCodepoint) -> Self {
        value.as_char().map_or(Self::NativeChar(value), Self::Char)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Empty,
    Literal(char),
    NativeAtom {
        value: rv_core::NativeCodepoint,
        marks: Option<Vec<char>>,
        native_width: usize,
    },
    Composed {
        base: Option<char>,
        marks: Vec<char>,
        // Preserve source width before sorting and deduplicating the marks.
        native_width: usize,
    },
    Any(bool),
    Class {
        negated: bool,
        items: Vec<ClassItem>,
        newline: bool,
        case_sensitive: bool,
        // Native may recognize a source range spelling as a narrower builtin.
        native_width: Option<usize>,
    },
    StartLine,
    EndLine,
    WordStart,
    WordEnd,
    StartMatch,
    EndMatch,
    Visual,
    Sequence(Vec<Expr>),
    Alternative(Vec<Expr>),
    Group {
        id: Option<usize>,
        expr: Box<Expr>,
    },
    Repeat {
        expr: Box<Expr>,
        min: u32,
        max: Option<u32>,
        greedy: bool,
    },
    Backreference(usize),
    Look {
        expr: Box<Expr>,
        kind: Look,
    },
}
impl Expr {
    pub(crate) fn nullable(&self) -> bool {
        match self {
            Self::Literal(_)
            | Self::NativeAtom { .. }
            | Self::Composed { .. }
            | Self::Any(_)
            | Self::Class { .. } => false,
            Self::Sequence(nodes) => nodes.iter().all(Self::nullable),
            Self::Alternative(nodes) => nodes.iter().any(Self::nullable),
            Self::Group { expr, .. } => expr.nullable(),
            Self::Repeat { expr, min, .. } => *min == 0 || expr.nullable(),
            _ => true,
        }
    }

    pub(crate) fn ascii_candidate_safe(&self) -> bool {
        match self {
            Self::Composed { .. } | Self::NativeAtom { .. } => false,
            Self::Repeat { expr, .. } => !expr.nullable() && expr.ascii_candidate_safe(),
            Self::Group { expr, .. } | Self::Look { expr, .. } => expr.ascii_candidate_safe(),
            Self::Sequence(nodes) | Self::Alternative(nodes) => {
                nodes.iter().all(Self::ascii_candidate_safe)
            }
            _ => true,
        }
    }
    pub(crate) fn word_boundary(&self) -> bool {
        match self {
            Self::WordStart | Self::WordEnd => true,
            Self::Sequence(nodes) | Self::Alternative(nodes) => {
                nodes.iter().any(Self::word_boundary)
            }
            Self::Group { expr, .. } | Self::Repeat { expr, .. } | Self::Look { expr, .. } => {
                expr.word_boundary()
            }
            _ => false,
        }
    }
    pub(crate) fn depth(&self) -> usize {
        1 + match self {
            Self::Sequence(v) | Self::Alternative(v) => {
                v.iter().map(Self::depth).max().unwrap_or(0)
            }
            Self::Group { expr, .. } | Self::Repeat { expr, .. } | Self::Look { expr, .. } => {
                expr.depth()
            }
            _ => 0,
        }
    }
    pub(crate) fn fancy(&self) -> bool {
        match self {
            Self::Backreference(_) | Self::Look { .. } | Self::Visual => true,
            Self::Sequence(v) | Self::Alternative(v) => v.iter().any(Self::fancy),
            Self::Group { expr, .. } | Self::Repeat { expr, .. } => expr.fancy(),
            _ => false,
        }
    }
    pub(crate) fn multiline(&self) -> bool {
        match self {
            Self::Literal('\n') | Self::Any(true) | Self::Class { newline: true, .. } => true,
            Self::Sequence(v) | Self::Alternative(v) => v.iter().any(Self::multiline),
            Self::Group { expr, .. } | Self::Repeat { expr, .. } | Self::Look { expr, .. } => {
                expr.multiline()
            }
            _ => false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ast {
    pub expr: Expr,
    pub case: Case,
    pub has_uppercase: bool,
    pub groups: usize,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Magic,
    NoMagic,
    VeryMagic,
    VeryNoMagic,
}
#[derive(Clone)]
enum Token {
    Atom(Expr),
    Open(bool),
    Close,
    Alt,
    Star(bool),
    Plus,
    Optional,
    Bounds(u32, Option<u32>, bool),
    Look(Look),
    Caret(bool),
    Dollar(bool),
}
struct Lexer<'a> {
    text: &'a str,
    native: Option<crate::pattern_source::PatternSource<'a>>,
    at: usize,
    mode: Mode,
    case: Case,
    upper: bool,
    string_mode: bool,
    /// 'isfname' for `\f`/`\F`; `None` keeps them unsupported.
    filename: Option<rv_core::KeywordSet>,
}
impl Lexer<'_> {
    /// `\f` (or `\F` without digits): the 'isfname' bytes plus every
    /// character from U+0100, as `:help 'isfname'` documents.
    fn filename_class(&self, c: char, newline: bool) -> Option<Expr> {
        let set = self.filename?;
        let mut items = Vec::new();
        let mut start: Option<u32> = None;
        for code in 1..=256u32 {
            let member = code < 256
                && set.contains(char::from_u32(code).expect("Latin1"))
                && !(c == 'F' && (0x30..=0x39).contains(&code));
            match (member, start) {
                (true, None) => start = Some(code),
                (false, Some(first)) => {
                    let last = code - 1;
                    let (first, last) = (
                        char::from_u32(first).expect("Latin1"),
                        char::from_u32(last).expect("Latin1"),
                    );
                    items.push(if first == last {
                        ClassItem::Char(first)
                    } else {
                        ClassItem::Range(first, last)
                    });
                    start = None;
                }
                _ => {}
            }
        }
        items.push(ClassItem::Range('\u{100}', char::MAX));
        Some(Expr::Class {
            negated: false,
            items,
            newline,
            case_sensitive: true,
            native_width: None,
        })
    }
    fn native_literal(&mut self, value: rv_core::NativeCodepoint, start: usize) -> Token {
        let source = self.native.as_ref().expect("Native source");
        let original = source.original(start);
        let length = source.composing_length(original);
        let leading = value.as_char().is_some_and(rv_core::is_composing);
        let composed = value.len_utf8() != length || leading;
        let mut marks = Vec::new();
        let mut width = value.len_utf8();
        if composed {
            if leading {
                marks.push(value.as_char().expect("composing scalar"));
            }
            while width < length {
                let (next, _) = source.unit(original + width).expect("composing source");
                width += next.len_utf8();
                marks.push(next.as_char().expect("composing source scalar"));
            }
            self.at = source.stored(original + length);
            marks.sort_unstable();
            marks.dedup();
        }
        if let Some(c) = value.as_char() {
            self.upper |= crate::posix::is_upper(c);
            Token::Atom(if composed {
                Expr::Composed {
                    base: (!leading).then_some(buffer_character(c, self.string_mode)),
                    marks,
                    native_width: width,
                }
            } else {
                Expr::Literal(buffer_character(c, self.string_mode))
            })
        } else {
            Token::Atom(Expr::NativeAtom {
                value,
                marks: composed.then_some(marks),
                native_width: width,
            })
        }
    }
    fn raw_unit(&self) -> Option<(rv_core::NativeCodepoint, usize)> {
        let source = self.native.as_ref()?;
        source.text.raw_byte_at(self.at)?;
        let original = source.original(self.at);
        let (value, length) = source.unit(original)?;
        Some((value, source.stored(original + length)))
    }
    fn error(&self, message: &'static str) -> Error {
        Error::Parse {
            offset: self.at,
            message,
            native_message: None,
            kind: ParseErrorKind::Invalid,
        }
    }
    fn unsupported(&self, message: &'static str) -> Error {
        Error::Parse {
            offset: self.at,
            message,
            native_message: None,
            kind: ParseErrorKind::Unsupported,
        }
    }
    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }
    fn take(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn composed_token(&mut self, token: Token, literal: bool) -> Token {
        if matches!(token, Token::Atom(Expr::Any(_)))
            && let Some(source) = self.native.as_ref()
            && let Some((value, width)) = source.unit(source.original(self.at))
            && value.as_char().is_some_and(rv_core::is_composing)
        {
            let start = self.at;
            self.at = source.stored(source.original(start) + width);
            return self.native_literal(value, start);
        }
        let base = match &token {
            Token::Atom(Expr::Literal(c)) if literal => Some(*c),
            Token::Atom(Expr::Any(_)) => None,
            _ => return token,
        };
        let leading = base.is_some_and(rv_core::is_composing);
        let mut previous = base.unwrap_or('\0');
        if !leading
            && !self
                .peek()
                .is_some_and(|c| crate::composition::joins(previous, c))
        {
            return token;
        }
        let mut marks = Vec::new();
        if let Some(c) = base.filter(|_| leading) {
            marks.push(c);
        }
        while self
            .peek()
            .is_some_and(|c| crate::composition::joins(previous, c))
        {
            previous = self.take().expect("composing scalar");
            marks.push(previous);
        }
        let native_width = base.filter(|_| !leading).map_or(0, char::len_utf8)
            + marks.iter().map(|c| c.len_utf8()).sum::<usize>();
        marks.sort_unstable();
        marks.dedup();
        Token::Atom(Expr::Composed {
            base: base.filter(|_| !leading),
            marks,
            native_width,
        })
    }
    fn magic(&self, c: char) -> bool {
        match self.mode {
            Mode::VeryMagic => c.is_ascii_punctuation() && c != '_',
            Mode::Magic => ".^$[*~".contains(c),
            Mode::NoMagic => "^$".contains(c),
            Mode::VeryNoMagic => false,
        }
    }
    fn collection_end(&self) -> Option<usize> {
        let mut chars = self.text[self.at..].chars();
        if chars.clone().next() == Some('^') {
            chars.next();
        }
        if matches!(chars.clone().next(), Some(']' | '-')) {
            chars.next();
        }
        while let Some(c) = chars.next() {
            match c {
                ']' => return Some(self.text.len() - chars.as_str().len() - 1),
                '-' => {
                    if chars.clone().next().is_some_and(|c| c != ']') {
                        chars.next();
                    }
                }
                '\\' if chars
                    .clone()
                    .next()
                    .is_some_and(|c| "]^-n\\rtebdoxuU".contains(c)) =>
                {
                    chars.next();
                }
                '[' => {
                    let remaining = chars.as_str();
                    let count = if remaining.starts_with(':') {
                        POSIX_NAMES.iter().find_map(|name| {
                            remaining
                                .strip_prefix(':')?
                                .strip_prefix(name)?
                                .starts_with(":]")
                                .then_some(name.len() + 3)
                        })
                    } else if let Some(marker @ ('.' | '=')) = chars.clone().next() {
                        let mut inner = chars.clone();
                        inner.next();
                        inner.next();
                        (inner.next() == Some(marker) && inner.next() == Some(']')).then_some(4)
                    } else {
                        None
                    };
                    if let Some(count) = count {
                        for _ in 0..count {
                            chars.next();
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }
    fn class(&mut self, mut newline: bool) -> Result<Expr, Error> {
        let start = self.at;
        let end = self
            .collection_end()
            .ok_or_else(|| self.error("文字クラスが閉じられていません"))?;
        let negated = if self.peek() == Some('^') {
            self.take();
            true
        } else {
            false
        };
        let mut items = Vec::new();
        let mut quoted_dashes = std::collections::BTreeSet::new();
        if self.peek() == Some(']') {
            self.take();
            items.push(ClassItem::Char(']'));
            while self.peek().is_some_and(rv_core::is_composing) {
                self.take();
            }
        }
        while self.at < end {
            if let Some((value, next)) = self.raw_unit() {
                let source = self.native.as_ref().expect("Native source");
                let original = source.original(self.at);
                self.at = source
                    .stored(original + source.composing_length(original))
                    .max(next);
                if value.value() == u32::from(b'-') {
                    quoted_dashes.insert(items.len());
                }
                if let Some(c) = value.as_char() {
                    self.upper |= crate::posix::is_upper(c);
                }
                let value = value
                    .as_char()
                    .map(|c| buffer_character(c, self.string_mode).into())
                    .unwrap_or(value);
                items.push(ClassItem::native_point(value));
                continue;
            }
            let c = self.take().expect("collection character");
            if c == '['
                && self.peek() == Some(':')
                && POSIX_NAMES.iter().any(|name| {
                    self.text[self.at + 1..]
                        .strip_prefix(name)
                        .is_some_and(|tail| tail.starts_with(":]"))
                })
            {
                self.take();
                let start = self.at;
                let end = self.text[start..]
                    .find(":]")
                    .ok_or_else(|| self.error("POSIXクラスが閉じられていません"))?
                    + start;
                let name = &self.text[start..end];
                if ![
                    "alnum", "alpha", "blank", "cntrl", "digit", "graph", "lower", "print",
                    "punct", "space", "upper", "xdigit",
                ]
                .contains(&name)
                {
                    return Err(if POSIX_NAMES.contains(&name) {
                        self.unsupported("未対応のPOSIXクラスです")
                    } else {
                        self.error("未対応のPOSIXクラスです")
                    });
                }
                if items.len() > 1
                    && items.last() == Some(&ClassItem::Char('-'))
                    && !quoted_dashes.contains(&(items.len() - 1))
                {
                    // Native's scanner ends at this named atom's closing ],
                    // and the unfinished range contributes no hyphen.
                    items.pop();
                }
                items.push(ClassItem::Named(name.into()));
                self.at = end + 2;
                continue;
            }
            if c == '[' && matches!(self.peek(), Some('=' | '.')) {
                let mut inner = self.text[self.at..].chars();
                let marker = inner.next();
                inner.next();
                if inner.next() == marker && inner.next() == Some(']') {
                    return Err(self.unsupported("等価クラスと照合要素は未対応です"));
                }
            }
            let quoted = c == '\\' && self.peek().is_some_and(|c| "]^-n\\rtebdoxuU".contains(c));
            let c = if quoted {
                match self
                    .take()
                    .ok_or_else(|| self.error("文字クラスの引用が途中です"))?
                {
                    'd' | 'o' | 'x' | 'u' | 'U' => {
                        return Err(self.unsupported("文字クラス内の数値指定は未対応です"));
                    }
                    'n' => {
                        if self.string_mode {
                            items.push(ClassItem::Char('\n'));
                            continue;
                        }
                        let before_range = items.len() > 1
                            && items.last() == Some(&ClassItem::Char('-'))
                            && !quoted_dashes.contains(&(items.len() - 1));
                        let mut following = self.text[self.at..].chars();
                        let after_dash = following.next() == Some('-');
                        let after_range = after_dash && following.next().is_some_and(|c| c != ']');
                        if after_dash && !after_range {
                            // Vim's collection parser treats NL before a trailing
                            // hyphen as a buffer NUL, rather than a line break.
                            items.push(ClassItem::Char('\0'));
                            continue;
                        }
                        if before_range || after_range {
                            return Err(self.unsupported("改行を端点にした文字範囲は未対応です"));
                        }
                        newline |= !negated;
                        while self.peek().is_some_and(rv_core::is_composing) {
                            self.take();
                        }
                        continue;
                    }
                    't' => '\t',
                    'r' => '\r',
                    'e' => '\x1b',
                    'b' => '\x08',
                    c => c,
                }
            } else {
                c
            };
            self.upper |= crate::posix::is_upper(c);
            if quoted && c == '-' {
                quoted_dashes.insert(items.len());
            }
            items.push(ClassItem::Char(buffer_character(c, self.string_mode)));
            let mut previous = c;
            while self
                .peek()
                .is_some_and(|next| crate::composition::joins(previous, next))
            {
                previous = self.take().expect("collection tail");
            }
        }
        self.at = end + 1;
        while self
            .peek()
            .is_some_and(|c| crate::composition::joins(']', c))
        {
            self.take();
        }
        let mut normalized = Vec::new();
        let mut at = 0;
        while at < items.len() {
            if at + 2 < items.len()
                && !quoted_dashes.contains(&(at + 1))
                && items[at + 1] == ClassItem::Char('-')
                && let (Some(first), Some(last)) = (items[at].point(), items[at + 2].point())
                && (first.as_char().is_none() || last.as_char().is_none())
            {
                if first.value() > last.value() {
                    let mut error = self.error("文字クラスの範囲が逆です");
                    if let Error::Parse { native_message, .. } = &mut error {
                        *native_message = Some("E944: Reverse range in character class");
                    }
                    return Err(error);
                }
                normalized.push(ClassItem::NativeRange(first, last));
                at += 3;
                continue;
            }
            if at + 2 < items.len()
                && !quoted_dashes.contains(&(at + 1))
                && let (ClassItem::Char(a), ClassItem::Char('-'), ClassItem::Char(b)) =
                    (&items[at], &items[at + 1], &items[at + 2])
            {
                // Vim stores file NUL as NL. Interpret range endpoints in that
                // alphabet before translating membership to Snapshot scalars.
                let start = if *a == '\0' { '\n' } else { *a };
                let end = if *b == '\0' { '\n' } else { *b };
                if start > end {
                    let mut error = self.error("文字クラスの範囲が逆です");
                    if let Error::Parse { native_message, .. } = &mut error {
                        *native_message = Some("E944: Reverse range in character class");
                    }
                    return Err(error);
                }
                if start <= '\n' && end >= '\n' {
                    if start < '\n' {
                        normalized.push(ClassItem::Range(start, '\t'));
                    }
                    normalized.push(ClassItem::Char('\0'));
                    if end > '\n' {
                        normalized.push(ClassItem::Range('\u{b}', end));
                    }
                } else {
                    normalized.push(ClassItem::Range(start, end));
                }
                at += 3;
                continue;
            }
            normalized.push(items[at].clone());
            at += 1;
        }
        let native_width = collection_width(&self.text[start..end]);
        if native_width.is_none() {
            // Native's builtin-range recognition runs before the general
            // collection parser and promotes raw NL to a line separator.
            newline = true;
            normalized.retain(|item| item != &ClassItem::Char('\0'));
        }
        Ok(Expr::Class {
            negated,
            items: normalized,
            newline,
            case_sensitive: false,
            native_width,
        })
    }
    fn builtin(&self, c: char, newline: bool) -> Option<Expr> {
        let chars = match c.to_ascii_lowercase() {
            'd' => "0-9",
            's' => " \t",
            'w' => "0-9A-Za-z_",
            'h' => "A-Za-z_",
            'a' => "A-Za-z",
            'l' => "a-z",
            'u' => "A-Z",
            'x' => "0-9A-Fa-f",
            'o' => "0-7",
            _ => return None,
        };
        let mut items = Vec::new();
        let chars: Vec<_> = chars.chars().collect();
        let mut at = 0;
        while at < chars.len() {
            if at + 2 < chars.len() && chars[at + 1] == '-' {
                items.push(ClassItem::Range(chars[at], chars[at + 2]));
                at += 3;
            } else {
                items.push(ClassItem::Char(chars[at]));
                at += 1;
            }
        }
        Some(Expr::Class {
            negated: c.is_ascii_uppercase(),
            items,
            newline,
            case_sensitive: true,
            native_width: Some(if "dsxo".contains(c) { 1 } else { 3 }),
        })
    }
    fn special(&mut self, c: char) -> Result<Token, Error> {
        Ok(match c {
            '.' => Token::Atom(Expr::Any(false)),
            '[' => {
                let saved = self.at;
                match self.class(false) {
                    Ok(class) => Token::Atom(class),
                    Err(Error::Parse {
                        message: "文字クラスが閉じられていません",
                        ..
                    }) => {
                        self.at = saved;
                        Token::Atom(Expr::Literal('['))
                    }
                    Err(error) => return Err(error),
                }
            }
            '(' => Token::Open(true),
            ')' => Token::Close,
            '|' => Token::Alt,
            '*' => Token::Star(false),
            '+' => Token::Plus,
            '?' | '=' => Token::Optional,
            '^' => Token::Caret(matches!(self.mode, Mode::VeryMagic | Mode::VeryNoMagic)),
            '$' => Token::Dollar(matches!(self.mode, Mode::VeryMagic | Mode::VeryNoMagic)),
            '<' => Token::Atom(Expr::WordStart),
            '>' => Token::Atom(Expr::WordEnd),
            '{' => {
                let start = self.at;
                let end = self.text[start..]
                    .find('}')
                    .ok_or_else(|| self.error("繰り返しが閉じられていません"))?
                    + start;
                let mut value = &self.text[start..end];
                if let Some(trimmed) = value.strip_suffix('\\') {
                    value = trimmed;
                }
                let greedy = !value.starts_with('-');
                if !greedy {
                    value = &value[1..];
                }
                if !value
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte == b',')
                {
                    return Err(self.error("繰り返しの数値が不正です"));
                }
                let (mut min, mut max) = if value.is_empty() {
                    (0, None)
                } else if let Some((min, max)) = value.split_once(',') {
                    (
                        if min.is_empty() {
                            0
                        } else {
                            min.parse()
                                .map_err(|_| self.error("繰り返しの数値が不正です"))?
                        },
                        if max.is_empty() {
                            None
                        } else {
                            Some(
                                max.parse()
                                    .map_err(|_| self.error("繰り返しの数値が不正です"))?,
                            )
                        },
                    )
                } else {
                    let count = value
                        .parse()
                        .map_err(|_| self.error("繰り返しの数値が不正です"))?;
                    (count, Some(count))
                };
                if let Some(upper) = max
                    && min > upper
                {
                    max = Some(min);
                    min = upper;
                }
                self.at = end + 1;
                Token::Bounds(min, max, greedy)
            }
            '@' => {
                let kind = match self.take() {
                    Some('=') => Look::Ahead,
                    Some('!') => Look::NotAhead,
                    Some('<') => match self.take() {
                        Some('=') => Look::Behind,
                        Some('!') => Look::NotBehind,
                        _ => return Err(self.error("未対応の後読みです")),
                    },
                    Some(c) if c.is_ascii_digit() || c == '>' => {
                        return Err(self.unsupported("未対応の後置アサーションです"));
                    }
                    _ => return Err(self.error("未対応の後置アサーションです")),
                };
                Token::Look(kind)
            }
            '%' => match self.take() {
                Some('(') => Token::Open(false),
                Some('V') => Token::Atom(Expr::Visual),
                Some(c) if c.is_ascii_digit() || "doxuU^$#C[<>.'".contains(c) => {
                    return Err(self.unsupported("未対応の%構文です"));
                }
                _ => return Err(self.error("未対応の%構文です")),
            },
            '~' | '&' => return Err(self.unsupported("このパターン構文は未対応です")),
            c => {
                self.upper |= crate::posix::is_upper(c);
                Token::Atom(Expr::Literal(buffer_character(c, self.string_mode)))
            }
        })
    }
    fn tokens(&mut self) -> Result<(Vec<Token>, Vec<usize>), Error> {
        let mut tokens = Vec::new();
        let mut offsets = Vec::new();
        while self.at < self.text.len() {
            let start = self.at;
            macro_rules! emit {
                ($token:expr) => {{
                    let token = $token;
                    tokens.push(token);
                    offsets.push(start);
                }};
            }

            if let Some((value, next)) = self.raw_unit() {
                if value.value() == 0 {
                    break;
                }
                self.at = next;
                emit!(self.native_literal(value, start));
                continue;
            }
            let c = self.take().expect("pattern character");

            if c == '\\' {
                if self.native.is_some() && self.peek().is_some_and(|c| !c.is_ascii()) {
                    let source = self.native.as_ref().expect("Native source");
                    let original = source.original(self.at);
                    let (value, length) = source.unit(original).expect("quoted character");
                    self.at = source.stored(original + length);
                    emit!(self.native_literal(value, start));
                    continue;
                }
                let Some(c) = self.take() else {
                    emit!(Token::Atom(Expr::Literal('\\')));
                    break;
                };
                match c {
                    'v' => {
                        self.mode = Mode::VeryMagic;
                        continue;
                    }
                    'm' => {
                        self.mode = Mode::Magic;
                        continue;
                    }
                    'M' => {
                        self.mode = Mode::NoMagic;
                        continue;
                    }
                    'V' => {
                        self.mode = Mode::VeryNoMagic;
                        continue;
                    }
                    'c' => {
                        self.case = Case::Ignore;
                        continue;
                    }
                    'C' => {
                        if self.case != Case::Ignore {
                            self.case = Case::Sensitive;
                        }
                        continue;
                    }
                    'z' => {
                        emit!(Token::Atom(match self.take() {
                            Some('s') => Expr::StartMatch,
                            Some('e') => Expr::EndMatch,
                            Some('(' | '1'..='9') =>
                                return Err(self.unsupported("未対応のz構文です")),
                            _ => return Err(self.error("未対応のz構文です")),
                        }));
                        continue;
                    }
                    '1'..='9' => {
                        emit!(Token::Atom(Expr::Backreference(c as usize - '0' as usize)));
                        continue;
                    }
                    '_' => {
                        let c = self.take().ok_or_else(|| self.error("_構文が途中です"))?;
                        let atom = match c {
                            '.' => Expr::Any(true),
                            '[' => self.class(true)?,
                            '^' => Expr::StartLine,
                            '$' => Expr::EndLine,
                            'f' | 'F' if self.filename.is_some() => {
                                self.filename_class(c, true).expect("filename set")
                            }
                            c => self.builtin(c, true).ok_or_else(|| {
                                if "fFiIkKpPZ".contains(c) {
                                    self.unsupported("未対応の_構文です")
                                } else {
                                    self.error("未対応の_構文です")
                                }
                            })?,
                        };
                        emit!(self.composed_token(Token::Atom(atom), false));
                        continue;
                    }
                    'n' | 'r' | 't' | 'e' | 'b' => {
                        emit!(Token::Atom(Expr::Literal(match c {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            'e' => '\x1b',
                            _ => '\x08',
                        })));
                        continue;
                    }
                    c if self.builtin(c, false).is_some() => {
                        emit!(Token::Atom(self.builtin(c, false).unwrap()));
                        continue;
                    }
                    'f' | 'F' if self.filename.is_some() => {
                        emit!(Token::Atom(
                            self.filename_class(c, false).expect("filename set")
                        ));
                        continue;
                    }
                    'f' | 'F' | 'i' | 'I' | 'k' | 'K' | 'p' | 'P' | 'Z' => {
                        return Err(self.unsupported("この文字クラスは未対応です"));
                    }
                    '\\' => {
                        emit!(Token::Atom(Expr::Literal('\\')));
                        continue;
                    }
                    c if !c.is_ascii() => {
                        // Fixed Vim's NFA reparses a quoted multibyte scalar
                        // after emitting it once (nfa_do_multibyte).
                        self.upper |= crate::posix::is_upper(c);
                        if rv_core::is_composing(c) {
                            // The mark attaches to the quoted backslash. Native's
                            // composing loop also emits its last continuation byte,
                            // which cannot belong to a valid UTF-8 composing tail.
                            let mut bytes = [0; 4];
                            let encoded = c.encode_utf8(&mut bytes).as_bytes();
                            let start = self.at - c.len_utf8() - 1;
                            while self.peek().is_some_and(rv_core::is_composing) {
                                self.take();
                            }
                            emit!(Token::Atom(Expr::Composed {
                                base: None,
                                marks: vec![c, char::from(encoded[encoded.len() - 1])],
                                native_width: quoted_composing_width(c, &self.text[start..self.at]),
                            }));
                        } else {
                            emit!(Token::Atom(Expr::Composed {
                                base: Some(c),
                                marks: Vec::new(),
                                native_width: c.len_utf8(),
                            }));
                            self.at -= c.len_utf8();
                        }
                        continue;
                    }
                    _ => {}
                }
                let token = if self.magic(c) {
                    Token::Atom(Expr::Literal(buffer_character(c, self.string_mode)))
                } else {
                    self.special(c)?
                };
                emit!(self.composed_token(token, false));
            } else {
                let token = if self.magic(c) {
                    self.special(c)?
                } else {
                    self.upper |= crate::posix::is_upper(c);
                    if self.native.is_some() {
                        self.native_literal(c.into(), start)
                    } else {
                        Token::Atom(Expr::Literal(buffer_character(c, self.string_mode)))
                    }
                };
                let token = if matches!(token, Token::Star(_)) {
                    Token::Star(true)
                } else {
                    token
                };
                emit!(self.composed_token(token, true));
            }
        }
        for (index, token) in tokens.iter().enumerate() {
            if matches!(token, Token::Atom(Expr::Visual)) && index != 0 && index + 1 != tokens.len()
            {
                return Err(Error::Parse {
                    offset: offsets[index],
                    message: "%Vはパターンの先頭か末尾に置いてください",
                    native_message: None,
                    kind: ParseErrorKind::Unsupported,
                });
            }
        }
        Ok((tokens, offsets))
    }
}
struct Parser<'a> {
    source: &'a str,
    native: Option<crate::pattern_source::PatternSource<'a>>,
    tokens: Vec<Token>,
    offsets: Vec<usize>,
    end: usize,
    at: usize,
    groups: usize,
    closed: [bool; 10],
}
impl Parser<'_> {
    fn error(&self, message: &'static str) -> Error {
        Error::Parse {
            offset: self.offsets.get(self.at).copied().unwrap_or(self.end),
            message,
            native_message: None,
            kind: ParseErrorKind::Invalid,
        }
    }
    fn limit(&self, message: &'static str) -> Error {
        Error::Parse {
            offset: self.offsets.get(self.at).copied().unwrap_or(self.end),
            message,
            native_message: None,
            kind: ParseErrorKind::Limit,
        }
    }
    fn compose_literal(&mut self, base: char) -> Expr {
        if self.at > 0
            && self.offsets.get(self.at) == self.offsets.get(self.at - 1).map(|at| at + 1).as_ref()
            && self.offsets.get(self.at).is_some_and(|&at| {
                if let Some(source) = self.native.as_ref() {
                    source.unit(source.original(at)).is_some_and(|(value, _)| {
                        value.as_char().is_some_and(rv_core::is_composing)
                    })
                } else {
                    self.source[at..]
                        .chars()
                        .next()
                        .is_some_and(rv_core::is_composing)
                }
            })
            && let Some(Token::Atom(Expr::Composed {
                base: None,
                marks,
                native_width,
            })) = self.tokens.get(self.at)
        {
            let marks = marks.clone();
            self.at += 1;
            Expr::Composed {
                base: Some(base),
                marks,
                native_width: base.len_utf8() + native_width,
            }
        } else {
            Expr::Literal(base)
        }
    }
    fn expression(&mut self, nested: bool, depth: usize) -> Result<Expr, Error> {
        if depth > 64 {
            return Err(self.limit("パターンの入れ子が深すぎます"));
        }
        let mut branches = Vec::new();
        let mut sequence = Vec::new();
        while let Some(token) = self.tokens.get(self.at).cloned() {
            match token {
                Token::Close => {
                    if !nested {
                        let mut error = self.error("余分な閉じ括弧です");
                        if let Error::Parse { native_message, .. } = &mut error {
                            *native_message = Some(
                                if self.source.as_bytes().get(self.offsets[self.at]) == Some(&b'\\')
                                {
                                    r"E55: Unmatched \)"
                                } else {
                                    "E55: Unmatched )"
                                },
                            );
                        }
                        return Err(error);
                    }
                    break;
                }
                Token::Alt => {
                    self.at += 1;
                    branches.push(pack(sequence));
                    sequence = Vec::new();
                    continue;
                }
                Token::Star(_)
                | Token::Plus
                | Token::Optional
                | Token::Bounds(..)
                | Token::Look(_) => {
                    self.at += 1;
                    if matches!(token, Token::Star(true))
                        && (sequence.is_empty() || matches!(sequence.last(), Some(Expr::StartLine)))
                    {
                        sequence.push(self.compose_literal('*'));
                        continue;
                    }
                    let Some(previous) = sequence.pop() else {
                        return Err(self.error("繰り返すアトムがありません"));
                    };
                    if matches!(previous, Expr::Repeat { .. }) {
                        return Err(self.error("繰り返しを連続して指定できません"));
                    }
                    let node = match token {
                        Token::Look(kind) => Expr::Look {
                            expr: Box::new(previous),
                            kind,
                        },
                        Token::Star(_) => Expr::Repeat {
                            expr: Box::new(previous),
                            min: 0,
                            max: None,
                            greedy: true,
                        },
                        Token::Plus => Expr::Repeat {
                            expr: Box::new(previous),
                            min: 1,
                            max: None,
                            greedy: true,
                        },
                        Token::Optional => Expr::Repeat {
                            expr: Box::new(previous),
                            min: 0,
                            max: Some(1),
                            greedy: true,
                        },
                        Token::Bounds(min, max, greedy) => Expr::Repeat {
                            expr: Box::new(previous),
                            min,
                            max,
                            greedy,
                        },
                        _ => unreachable!(),
                    };
                    if node.depth() > 128 {
                        return Err(self.limit("パターンの入れ子が深すぎます"));
                    }
                    sequence.push(node);
                    continue;
                }
                _ => {}
            }
            self.at += 1;
            let mut node = match token {
                Token::Open(capture) => {
                    let escaped =
                        self.source.as_bytes().get(self.offsets[self.at - 1]) == Some(&b'\\');
                    let id = if capture {
                        self.groups += 1;
                        if self.groups > 9 {
                            return Err(self.error("キャプチャが多すぎます"));
                        }
                        Some(self.groups)
                    } else {
                        None
                    };
                    let expr = self.expression(true, depth + 1)?;
                    if !matches!(self.tokens.get(self.at), Some(Token::Close)) {
                        let mut error = self.error("括弧が閉じられていません");
                        if let Error::Parse { native_message, .. } = &mut error {
                            *native_message = Some(match (capture, escaped) {
                                (true, true) => "E54: Unmatched \\(",
                                (true, false) => "E54: Unmatched (",
                                (false, true) => "E53: Unmatched \\%(",
                                (false, false) => "E53: Unmatched %(",
                            });
                        }
                        return Err(error);
                    }
                    self.at += 1;
                    if let Some(id) = id {
                        self.closed[id] = true;
                    }
                    Expr::Group {
                        id,
                        expr: Box::new(expr),
                    }
                }
                Token::Atom(Expr::Backreference(id)) => {
                    if !self.closed[id] {
                        return Err(self.error("未定義の後方参照です"));
                    }
                    Expr::Backreference(id)
                }
                Token::Atom(atom) => atom,
                Token::Caret(always) => {
                    if always
                        || sequence.is_empty()
                        || matches!(sequence.last(), Some(Expr::Literal('\n')))
                    {
                        Expr::StartLine
                    } else {
                        Expr::Literal('^')
                    }
                }
                Token::Dollar(always) => {
                    if always
                        || matches!(
                            self.tokens.get(self.at),
                            None | Some(
                                Token::Alt | Token::Close | Token::Atom(Expr::Literal('\n'))
                            )
                        )
                    {
                        Expr::EndLine
                    } else {
                        Expr::Literal('$')
                    }
                }
                _ => unreachable!(),
            };
            if let Expr::Literal(base @ ('^' | '$')) = node {
                node = self.compose_literal(base);
            }
            if node.depth() > 128 {
                return Err(self.limit("パターンの入れ子が深すぎます"));
            }
            sequence.push(node);
        }
        branches.push(pack(sequence));
        Ok(if branches.len() == 1 {
            branches.pop().unwrap()
        } else {
            Expr::Alternative(branches)
        })
    }
}
fn pack(mut nodes: Vec<Expr>) -> Expr {
    match nodes.len() {
        0 => Expr::Empty,
        1 => nodes.pop().unwrap(),
        _ => Expr::Sequence(nodes),
    }
}
pub fn parse(pattern: &str) -> Result<Ast, Error> {
    parse_mode(pattern, false, true)
}
pub fn parse_string(pattern: &str) -> Result<Ast, Error> {
    parse_mode(pattern, true, true)
}
pub fn parse_text(pattern: &rv_core::ByteText) -> Result<Ast, Error> {
    if pattern.has_raw_bytes() {
        parse_text_mode(pattern, false, true)
    } else {
        parse(pattern.as_str())
    }
}
pub fn parse_string_text(pattern: &rv_core::ByteText) -> Result<Ast, Error> {
    if pattern.has_raw_bytes() {
        parse_text_mode(pattern, true, true)
    } else {
        parse_string(pattern.as_str())
    }
}
pub(super) fn parse_mode(pattern: &str, string_mode: bool, magic: bool) -> Result<Ast, Error> {
    parse_source(pattern, string_mode, magic, None, None)
}
pub(super) fn parse_mode_with_filename(
    pattern: &str,
    string_mode: bool,
    magic: bool,
    filename: Option<rv_core::KeywordSet>,
) -> Result<Ast, Error> {
    parse_source(pattern, string_mode, magic, None, filename)
}
pub(super) fn parse_text_mode(
    pattern: &rv_core::ByteText,
    string_mode: bool,
    magic: bool,
) -> Result<Ast, Error> {
    parse_source(
        pattern.as_str(),
        string_mode,
        magic,
        Some(crate::pattern_source::PatternSource::new(pattern)),
        None,
    )
}
fn parse_source<'a>(
    pattern: &'a str,
    string_mode: bool,
    magic: bool,
    native: Option<crate::pattern_source::PatternSource<'a>>,
    filename: Option<rv_core::KeywordSet>,
) -> Result<Ast, Error> {
    let mut lexer = Lexer {
        text: pattern,
        native,
        at: 0,
        mode: if magic { Mode::Magic } else { Mode::NoMagic },
        case: Case::Options,
        upper: false,
        string_mode,
        filename,
    };
    let (tokens, offsets) = lexer.tokens()?;
    let mut parser = Parser {
        source: pattern,
        native: lexer.native.take(),
        tokens,
        offsets,
        end: pattern.len(),
        at: 0,
        groups: 0,
        closed: [false; 10],
    };
    let expr = parser.expression(false, 0)?;
    if expr.depth() > 128 {
        return Err(parser.limit("パターンの入れ子が深すぎます"));
    }
    Ok(Ast {
        expr,
        case: lexer.case,
        has_uppercase: lexer.upper,
        groups: parser.groups,
    })
}
