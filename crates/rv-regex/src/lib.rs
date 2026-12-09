//! VimパターンのASTと、ロープ/行単位の正規表現実行。
mod ast;
mod captures;
mod casefold;
pub use casefold::{case_fold_equivalents, fold as case_fold_char};
mod composition;
mod cursor;
mod file_pattern;
pub use file_pattern::{FilePatternError, convert_file_pattern};
mod highlights;
mod literal_search;
mod pattern_source;
mod posix;
mod regstart;
mod word_assertions;
mod word_nfa;
pub use ast::{
    Ast, Case, ClassItem, Expr, Look, parse, parse_string, parse_string_text, parse_text,
};
use composition::{Atom, Guard, NativePredicate};
pub use highlights::HighlightMap;
pub use rv_core::ByteText;
use rv_core::Snapshot;
use std::ops::{Range, RangeInclusive};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseErrorKind {
    Invalid,
    Unsupported,
    Limit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Parse {
        offset: usize,
        message: &'static str,
        kind: ParseErrorKind,
        native_message: Option<&'static str>,
    },
    Compile(String),
    Search(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse {
                offset, message, ..
            } => write!(f, "{message} (位置{offset})"),
            Self::Compile(message) | Self::Search(message) => f.write_str(message),
        }
    }
}
impl Error {
    pub fn native_message(&self) -> Option<&str> {
        match self {
            Self::Parse { native_message, .. } => *native_message,
            _ => None,
        }
    }
}
impl std::error::Error for Error {}
#[derive(Clone, Debug)]
pub struct CompileOptions {
    pub keyword: rv_core::KeywordSet,
    pub ignore_case: bool,
    pub smart_case: bool,
    pub magic: bool,
    pub backtrack_limit: usize,
    /// 'isfname' for `\f` and `\F`. `None` reports them as unsupported.
    pub filename: Option<rv_core::KeywordSet>,
}
impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            keyword: rv_core::KeywordSet::default(),
            ignore_case: false,
            smart_case: false,
            magic: true,
            backtrack_limit: 1_000_000,
            filename: None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Linear,
    Backtracking,
}
enum Located {
    Found(
        Range<usize>,
        Option<regex_cursor::regex_automata::util::captures::Captures>,
    ),
    NotInLine,
    Unknown,
}

/// What [`Regex::find_in_line`] learned from one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineFind {
    Found(Match),
    NotInLine,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// Nativeの報告byte範囲（`\zs`/`\ze`適用後）。literal高速経路では終端が
    /// UTF-8途中や本文の外になり得る。
    pub range: Range<usize>,
    /// `\zs`/`\ze`を適用する前の、照合が実際に読んだ範囲。
    pub consumed: Range<usize>,
    /// 実在する捕捉範囲。`groups[0]`は一致全体で、`range`と同じ始点を持ち、
    /// 終端は本文内に切り詰められる（`range.end`以下）。文字列の取得にはcaptureを使う。
    pub groups: Vec<Option<Range<usize>>>,
}
enum Engine {
    Linear {
        prefilter: Option<regex_cursor::engines::meta::Regex>,
        matcher: word_nfa::WordNfa,
        ascii_fast: bool,
    },
    Backtracking {
        regex: fancy_regex::Regex,
        coordinator: word_nfa::WordNfa,
    },
}
pub struct Regex {
    string_mode: bool,
    native_pattern: bool,
    multiline: bool,
    literal_search: Option<literal_search::LiteralSearch>,
    engine: Engine,
    template: String,
    groups: usize,
    starts: usize,
    ends: usize,
    visuals: usize,
    options: CompileOptions,
}
// Native nfa_max_width counts splits along each path and stops above depth four.
fn lookbehind_width(expr: &Expr) -> Option<usize> {
    fn shape(expr: &Expr) -> Option<(usize, usize)> {
        let (width, splits) = match expr {
            Expr::Literal('\n')
            | Expr::Any(true)
            | Expr::Class { newline: true, .. }
            | Expr::Backreference(_) => return None,
            Expr::Literal(c) => (c.len_utf8(), 0),
            Expr::NativeAtom { native_width, .. } => (*native_width, 0),
            Expr::Any(false) => (21, 0), // Fixed Vim's MB_MAXBYTES.
            Expr::Class { native_width, .. } => ((*native_width)?, 0),
            Expr::Composed { native_width, .. } => (*native_width, 0),
            Expr::Group { expr, .. } => return shape(expr),
            Expr::Sequence(nodes) => {
                let mut result = (0usize, 0usize);
                for node in nodes {
                    let (width, splits) = shape(node)?;
                    result.0 = result.0.checked_add(width)?;
                    result.1 = result.1.checked_add(splits)?;
                }
                result
            }
            Expr::Alternative(nodes) => {
                let mut result = (0, 0);
                for (i, node) in nodes.iter().enumerate() {
                    let (width, splits) = shape(node)?;
                    // Native builds alternatives as left-associative splits.
                    let branches = (nodes.len() - 1).min(nodes.len() - i);
                    result.0 = result.0.max(width);
                    result.1 = result.1.max(splits.checked_add(branches)?);
                }
                result
            }
            Expr::Repeat { max: Some(0), .. } => (0, 0),
            Expr::Repeat {
                expr,
                min,
                max: Some(max),
                ..
            } => {
                let (width, splits) = shape(expr)?;
                (
                    width.checked_mul(*max as usize)?,
                    splits
                        .checked_mul(*max as usize)?
                        .checked_add((*max - *min) as usize)?,
                )
            }
            Expr::Repeat { max: None, .. } => return None,
            _ => (0, 0),
        };
        (splits <= 4).then_some((width, splits))
    }
    shape(expr).map(|(width, _)| width)
}
struct Emitter {
    string_mode: bool,
    backtracking: bool,
    coordinator: Option<rv_core::KeywordSet>,
    guards: Vec<Guard>,
    word: Option<word_assertions::WordAssertions>,
    ignore_case: bool,
    starts: usize,
    ends: usize,
    visuals: usize,
}
fn literal(c: char) -> String {
    match c {
        '\n' => "\\n".into(),
        '\r' => "\\r".into(),
        '\t' => "\\t".into(),
        '\0' => "\\x00".into(),
        c if "\\.^$|?*+()[]{}-&#~".contains(c) => format!("\\{c}"),
        c => c.to_string(),
    }
}
impl Emitter {
    fn guard(&mut self, guard: Guard) -> String {
        if self.backtracking {
            return guard.assertion();
        }
        let id = self.guards.len();
        self.guards.push(guard);
        format!("(?P<chk{id}>)")
    }
    fn cluster(&mut self, base: String, short_allowed: bool) -> String {
        let end = self.guard(Guard::ClusterEnd);
        let arabic = self.guard(Guard::ArabicTail);
        let long = self.guard(Guard::LongStep);
        let tail = format!(
            r"{long}(?:{arabic}[\x{{622}}\x{{623}}\x{{625}}\x{{627}}])?(?-i:{}*){end}",
            word_assertions::composing_class()
        );
        let tail = if short_allowed {
            let short = self.guard(Guard::ShortStep);
            format!("(?:{short}|{tail})")
        } else {
            tail
        };
        format!("(?:{base}){tail}")
    }
    fn native_atom(
        &mut self,
        base: &str,
        body: String,
        marks: Option<Vec<char>>,
        chance: u8,
        non_scalar: u8,
        native: Option<NativePredicate>,
    ) -> String {
        if self.backtracking {
            return if let Some(marks) = marks {
                format!("{}{body}", self.guard(Guard::Marks(marks)))
            } else {
                body
            };
        }
        let matcher = regex_cursor::engines::meta::Regex::new(&format!(
            "{}{}(?:{base})",
            if self.string_mode { "(?s)" } else { "" },
            if self.ignore_case { "(?i)" } else { "" }
        ))
        .expect("atom matcher");
        let id = self.guards.len();
        let start = self.guard(Guard::Atom(Atom {
            base: matcher,
            marks,
            chance,
            non_scalar,
            native,
        }));
        let end = self.guard(Guard::AtomEnd(id));
        format!("{start}{body}{end}")
    }
    fn emit(&mut self, expr: &Expr) -> Result<String, Error> {
        let body = match expr {
            Expr::Empty => String::new(),
            Expr::Literal(c) => {
                let body = if self.ignore_case && *c != '\n' {
                    casefold::literal(*c)
                } else {
                    literal(*c)
                };
                if self.backtracking {
                    body
                } else if *c == '\n' && !self.string_mode {
                    self.native_atom(&body, body.clone(), None, 99, 0, None)
                } else {
                    let matcher = regex_cursor::engines::meta::Regex::new(&format!(
                        "{}{body}",
                        if self.ignore_case { "(?i)" } else { "" }
                    ))
                    .expect("scalar matcher");
                    let guard = self.guard(Guard::Scalar(matcher));
                    format!("{guard}{body}")
                }
            }
            Expr::NativeAtom { value, marks, .. } => {
                let body = if marks.is_some() {
                    self.cluster(".".into(), true)
                } else {
                    ".".into()
                };
                self.native_atom(
                    r"[^\s\S]",
                    body,
                    marks.clone(),
                    95,
                    0,
                    Some(NativePredicate::Exact(*value)),
                )
            }
            Expr::Composed { base, marks, .. } => {
                let base = base.map_or_else(|| ".".to_owned(), |c| format!("(?-i:{})", literal(c)));
                let body = self.cluster(base.clone(), !self.backtracking || marks.is_empty());
                self.native_atom(
                    &base,
                    body,
                    Some(marks.clone()),
                    95,
                    if base == "." { 3 } else { 0 },
                    None,
                )
            }
            Expr::Any(newline) => {
                let cluster = self.cluster(".".into(), true);
                let (base, body) = if *newline {
                    (r"(?s:.)", format!(r"(?:{cluster}|\n)"))
                } else {
                    (".", cluster)
                };
                self.native_atom(base, body, None, 1, 3, None)
            }
            Expr::StartLine => "^".into(),
            Expr::EndLine if self.string_mode => self.guard(Guard::StringEnd),
            Expr::EndLine => "$".into(),
            Expr::WordStart => self
                .word
                .as_ref()
                .map_or_else(|| r"\b{start}".into(), |word| word.start.clone()),
            Expr::WordEnd => self
                .word
                .as_ref()
                .map_or_else(|| r"\b{end}".into(), |word| word.end.clone()),
            Expr::Class {
                negated,
                items,
                newline,
                case_sensitive,
                native_width,
            } => {
                let mut contents = String::new();
                let mut named = String::new();
                for item in items {
                    match item {
                        ClassItem::Char(c) => contents.push_str(&literal(*c)),
                        ClassItem::Range(a, b) => {
                            contents.push_str(&format!("{}-{}", literal(*a), literal(*b)))
                        }
                        ClassItem::NativeChar(_) => {}
                        ClassItem::NativeRange(a, b) => {
                            for (first, last) in [(0, 0xd7ff), (0xe000, 0x10ffff)] {
                                let first = first.max(a.value());
                                let last = last.min(b.value());
                                if first <= last {
                                    contents.push_str(&format!(
                                        "{}-{}",
                                        literal(char::from_u32(first).expect("scalar start")),
                                        literal(char::from_u32(last).expect("scalar end"))
                                    ));
                                }
                            }
                        }
                        ClassItem::Named(name) => {
                            if let Some(class) = posix::class(name) {
                                named.push_str(class);
                            } else {
                                named.push_str(&format!("[:{name}:]"));
                            }
                            // Vim tests file NUL as its internal NL (10).
                            if name == "space" && !self.string_mode {
                                contents.push_str(r"\x00");
                            }
                        }
                    }
                }
                if self.ignore_case && !case_sensitive {
                    contents.push_str(&casefold::expand(items, *native_width != Some(21)));
                }
                if !contents.is_empty() {
                    let syntax = regex_cursor::regex_automata::util::syntax::Config::new();
                    contents = regex_cursor::regex_automata::util::syntax::parse_with(
                        &format!("[{contents}]"),
                        &syntax,
                    )
                    .expect("generated character class")
                    .to_string();
                }
                contents.push_str(&named);
                let base = if contents.is_empty() {
                    if *negated {
                        if self.string_mode {
                            r"(?s:.)"
                        } else {
                            r"[^\n]"
                        }
                    } else {
                        r"[^\s\S]"
                    }
                    .to_owned()
                } else if self.string_mode {
                    format!("(?-i:[{}{contents}])", if *negated { "^" } else { "" })
                } else if *negated {
                    format!("(?-i:[^\\n{contents}])")
                } else {
                    format!("(?-i:[[{contents}]&&[^\\n]])")
                };
                let program_base = if items.iter().any(|item| {
                    matches!(item, ClassItem::NativeChar(_) | ClassItem::NativeRange(..))
                }) {
                    ".".to_owned()
                } else {
                    base.clone()
                };
                let cluster = self.cluster(program_base, true);
                let (base, body) = if *newline {
                    (format!(r"(?:{base}|\n)"), format!(r"(?:{cluster}|\n)"))
                } else {
                    (base, cluster)
                };
                self.native_atom(
                    &base,
                    body,
                    None,
                    50,
                    if *negated { 3 } else { 0 }
                        ^ if items
                            .iter()
                            .any(|item| matches!(item, ClassItem::Named(name) if name == "print"))
                        {
                            2
                        } else {
                            0
                        },
                    Some(NativePredicate::Class {
                        items: items.clone(),
                        negated: *negated,
                    }),
                )
            }
            Expr::Sequence(nodes) => nodes
                .iter()
                .map(|node| self.emit(node))
                .collect::<Result<Vec<_>, _>>()?
                .concat(),
            Expr::Alternative(nodes) => format!(
                "(?:{})",
                nodes
                    .iter()
                    .map(|node| self.emit(node))
                    .collect::<Result<Vec<_>, _>>()?
                    .join("|")
            ),
            Expr::Group { id, expr } => {
                let body = self.emit(expr)?;
                if let Some(id) = id {
                    format!("(?P<v{id}>{body})")
                } else {
                    format!("(?:{body})")
                }
            }
            Expr::Repeat {
                expr,
                min,
                max,
                greedy,
            } => {
                let mut body = self.emit(expr)?;
                if self.backtracking && expr.nullable() {
                    // Keep the repeated capture in the backtracking VM. Delegating
                    // it to the linear engine drops the last empty iteration.
                    body.push_str(r"(?=[\s\S]|\z)");
                }
                let repeat = match max {
                    None => format!("{{{min},}}"),
                    Some(max) if min == max => format!("{{{min}}}"),
                    Some(max) => format!("{{{min},{max}}}"),
                };
                let chance = if *min == 0 && max.is_some_and(|max| max > 1) {
                    // Native emits consecutive optional atoms; their adjacent
                    // splits have chance 1 even when the public NFA nests them.
                    self.guard(Guard::Chance(1))
                } else {
                    String::new()
                };
                format!(
                    "{chance}(?:{body}){repeat}{}",
                    if *greedy { "" } else { "?" }
                )
            }
            Expr::Backreference(id) => {
                if self.coordinator.is_some() {
                    self.guard(Guard::Backreference {
                        id: *id,
                        ignore_case: self.ignore_case,
                    })
                } else {
                    format!("\\k<v{id}>")
                }
            }
            Expr::Look { expr, kind } if self.coordinator.is_some() => {
                let keyword = self.coordinator.expect("coordinator keyword");
                let mut child = Self {
                    string_mode: self.string_mode,
                    backtracking: false,
                    coordinator: Some(keyword),
                    guards: Vec::new(),
                    word: None,
                    ignore_case: self.ignore_case,
                    starts: self.starts,
                    ends: self.ends,
                    visuals: self.visuals,
                };
                let mut body = child.emit(expr)?;
                body.push_str(&child.guard(Guard::Chance(50)));
                self.starts = child.starts;
                self.ends = child.ends;
                self.visuals = child.visuals;
                let program = word_nfa::WordNfa::compile(
                    &format!(
                        "(?{}{})(?:{body})",
                        if self.string_mode { "s" } else { "m" },
                        if self.ignore_case { "i" } else { "" }
                    ),
                    keyword,
                    child.guards,
                )?
                .with_string_mode(self.string_mode);
                // Invisible subprograms own captures too. Declare their names in
                // the parent without executing them on the normal path.
                let mut declarations = String::new();
                for name in program.names() {
                    declarations
                        .push_str(&format!("(?:{}(?P<{name}>))?", self.guard(Guard::Never)));
                }
                let guard = self.guard(Guard::Look {
                    kind: *kind,
                    width: lookbehind_width(expr),
                    program: std::sync::Arc::new(program),
                });
                format!("{declarations}{guard}")
            }
            Expr::Look { expr, kind } => {
                let body = self.emit(expr)?;
                format!(
                    "(?{}{body})",
                    match kind {
                        Look::Ahead => "=",
                        Look::NotAhead => "!",
                        Look::Behind => "<=",
                        Look::NotBehind => "<!",
                    }
                )
            }
            Expr::StartMatch => {
                let n = self.starts;
                self.starts += 1;
                format!("{}(?P<zs{n}>)", self.guard(Guard::Chance(50)))
            }
            Expr::EndMatch => {
                let n = self.ends;
                self.ends += 1;
                format!("{}(?P<ze{n}>)", self.guard(Guard::Chance(50)))
            }
            Expr::Visual => {
                let n = self.visuals;
                self.visuals += 1;
                let guard = if self.coordinator.is_some() {
                    self.guard(Guard::Visual)
                } else {
                    String::new()
                };
                format!("{guard}(?P<vis{n}>)")
            }
        };
        Ok(
            if self.coordinator.is_some()
                && matches!(
                    expr,
                    Expr::Literal(_)
                        | Expr::Composed { .. }
                        | Expr::Any(_)
                        | Expr::Class { .. }
                        | Expr::WordStart
                        | Expr::WordEnd
                        | Expr::StartLine
                        | Expr::EndLine
                        | Expr::Look { .. }
                        | Expr::Backreference(_)
                )
            {
                format!("{body}{}", self.guard(Guard::Transition))
            } else {
                body
            },
        )
    }
}
fn candidate_start(snapshot: &Snapshot, mut at: usize, lower: usize) -> usize {
    while at > lower && at < snapshot.len_bytes() {
        let (chunk, offset) = snapshot.chunk_at_byte(at).expect("candidate chunk");
        let c = chunk[at - offset..]
            .chars()
            .next()
            .expect("candidate scalar");
        let (chunk, offset) = snapshot.chunk_at_byte(at - 1).expect("candidate prefix");
        let previous = chunk[..at - offset]
            .chars()
            .next_back()
            .expect("previous scalar");
        if previous == '\n' || !composition::joins(previous, c) {
            break;
        }
        at -= previous.len_utf8();
    }
    at
}
fn ascii_candidate(snapshot: &Snapshot, range: Range<usize>, final_newline: bool) -> bool {
    let mut at = range.start;
    let end = range.end.min(snapshot.len_bytes());
    while at < end {
        let (chunk, offset) = snapshot.chunk_at_byte(at).expect("candidate chunk");
        let finish = end.min(offset + chunk.len());
        if !chunk.as_bytes()[at - offset..finish - offset].is_ascii() {
            return false;
        }
        at = finish;
    }
    if range.end >= snapshot.len_bytes() {
        return range.end <= snapshot.len_bytes() + usize::from(final_newline);
    }
    let (chunk, offset) = snapshot.chunk_at_byte(range.end).expect("candidate end");
    let next = chunk[range.end - offset..]
        .chars()
        .next()
        .expect("candidate scalar");
    if !rv_core::is_composing(next) || range.end == 0 {
        return true;
    }
    let (chunk, offset) = snapshot
        .chunk_at_byte(range.end - 1)
        .expect("candidate context");
    chunk.as_bytes()[range.end - 1 - offset] == b'\n'
}
fn fancy(pattern: &str, options: &CompileOptions) -> Result<fancy_regex::Regex, Error> {
    fancy_regex::RegexBuilder::new(pattern)
        .backtrack_limit(options.backtrack_limit)
        .build()
        .map_err(|error| Error::Compile(error.to_string()))
}
impl Regex {
    pub fn compile_text(
        pattern: &rv_core::ByteText,
        options: CompileOptions,
    ) -> Result<Self, Error> {
        if !pattern.has_raw_bytes() {
            return Self::compile(pattern.as_str(), options);
        }
        Self::compile_ast(
            ast::parse_text_mode(pattern, false, options.magic)?,
            options,
            false,
            true,
        )
    }
    pub fn compile_string_text(
        pattern: &rv_core::ByteText,
        options: CompileOptions,
    ) -> Result<Self, Error> {
        if !pattern.has_raw_bytes() {
            return Self::compile_string(pattern.as_str(), options);
        }
        Self::compile_ast(
            ast::parse_text_mode(pattern, true, options.magic)?,
            options,
            true,
            true,
        )
    }
    pub fn compile(pattern: &str, options: CompileOptions) -> Result<Self, Error> {
        Self::compile_mode(pattern, options, false)
    }
    pub fn compile_string(pattern: &str, options: CompileOptions) -> Result<Self, Error> {
        Self::compile_mode(pattern, options, true)
    }
    fn compile_mode(
        pattern: &str,
        options: CompileOptions,
        string_mode: bool,
    ) -> Result<Self, Error> {
        let ast =
            ast::parse_mode_with_filename(pattern, string_mode, options.magic, options.filename)?;
        Self::compile_ast(ast, options, string_mode, false)
    }
    fn compile_ast(
        ast: Ast,
        options: CompileOptions,
        string_mode: bool,
        native_pattern: bool,
    ) -> Result<Self, Error> {
        if !string_mode && ast.expr.fancy() && ast.expr.multiline() {
            return Err(Error::Compile(
                "後方参照・アサーションを含むパターンは行単位で実行します".into(),
            ));
        }
        let ignore = match ast.case {
            Case::Ignore => true,
            Case::Sensitive => false,
            Case::Options => options.ignore_case && !(options.smart_case && ast.has_uppercase),
        };
        let boundaries = ast.expr.word_boundary();
        let regstart = regstart::hint(&ast.expr, ignore);
        let word_fancy = boundaries
            && options.keyword != rv_core::KeywordSet::default()
            && !ast.expr.multiline();
        let backtracking = ast.expr.fancy() || word_fancy;
        let mut emitter = Emitter {
            string_mode,
            backtracking,
            coordinator: None,
            guards: Vec::new(),
            word: (boundaries && (ast.expr.fancy() || word_fancy))
                .then(|| word_assertions::WordAssertions::new(options.keyword)),
            ignore_case: ignore,
            starts: 0,
            ends: 0,
            visuals: 0,
        };
        let body = emitter.emit(&ast.expr)?;
        let start_edge = if backtracking {
            Guard::MatchEdge.assertion()
        } else {
            String::new()
        };
        let end_edge = emitter.guard(Guard::MatchEdge);
        let template = format!(
            "(?{}{}){start_edge}(?:{body}){end_edge}",
            if string_mode { "s" } else { "m" },
            if ignore { "i" } else { "" }
        );
        let engine = if backtracking {
            let mut coordinator = Emitter {
                string_mode,
                backtracking: false,
                coordinator: Some(options.keyword),
                guards: Vec::new(),
                word: None,
                ignore_case: ignore,
                starts: 0,
                ends: 0,
                visuals: 0,
            };
            let body = coordinator.emit(&ast.expr)?;
            let edge = coordinator.guard(Guard::MatchEdge);
            let program = format!(
                "(?{}{})(?:{body}){edge}",
                if string_mode { "s" } else { "m" },
                if ignore { "i" } else { "" }
            );
            Engine::Backtracking {
                regex: fancy(&template, &options)?,
                coordinator: word_nfa::WordNfa::compile(
                    &program,
                    options.keyword,
                    coordinator.guards,
                )?
                .with_string_mode(string_mode)
                .with_regstart(regstart)
                .with_native_start(regstart::native_hint(&ast.expr)),
            }
        } else {
            let prefilter = if native_pattern
                || boundaries
                || regstart.is_some()
                || emitter
                    .guards
                    .iter()
                    .any(|guard| matches!(guard, Guard::StringEnd))
            {
                None
            } else {
                Some(
                    regex_cursor::engines::meta::Regex::new(&template)
                        .map_err(|error| Error::Compile(error.to_string()))?,
                )
            };
            Engine::Linear {
                prefilter,
                matcher: word_nfa::WordNfa::compile(&template, options.keyword, emitter.guards)?
                    .with_string_mode(string_mode)
                    .with_regstart(regstart)
                    .with_native_start(regstart::native_hint(&ast.expr)),
                ascii_fast: ast.expr.ascii_candidate_safe(),
            }
        };
        Ok(Self {
            string_mode,
            native_pattern,
            literal_search: literal_search::LiteralSearch::new(&ast.expr, ignore),
            multiline: ast.expr.multiline(),
            engine,
            template,
            groups: ast.groups,
            starts: emitter.starts,
            ends: emitter.ends,
            visuals: emitter.visuals,
            options,
        })
    }
    pub fn engine_kind(&self) -> EngineKind {
        match self.engine {
            Engine::Linear { .. } => EngineKind::Linear,
            Engine::Backtracking { .. } => EngineKind::Backtracking,
        }
    }
    pub fn may_match_newline(&self) -> bool {
        self.multiline
    }
    /// Whether the pattern has a `\%V` atom, whose result depends on the
    /// Visual area given to the search.
    pub fn uses_visual_area(&self) -> bool {
        self.visuals > 0
    }
    /// バッファ末尾の仮想改行も検索する（置換用）。
    pub fn find_in_buffer(
        &self,
        snapshot: &Snapshot,
        start: usize,
        visual: Option<RangeInclusive<usize>>,
    ) -> Result<Option<Match>, Error> {
        self.find_with_final_newline(snapshot, start, visual, true, None)
    }
    fn result(
        &self,
        consumed: Range<usize>,
        mut get: impl FnMut(&str) -> Option<Range<usize>>,
    ) -> Match {
        let mut start = consumed.start;
        let mut end = consumed.end;
        for n in 0..self.starts {
            if let Some(range) = get(&format!("zs{n}")) {
                start = range.start;
            }
        }
        for n in 0..self.ends {
            if let Some(range) = get(&format!("ze{n}")) {
                end = range.start;
            }
        }
        let range = start..end.max(start);
        let mut groups = vec![Some(range.clone())];
        for id in 1..=self.groups {
            groups.push(get(&format!("v{id}")));
        }
        Match {
            range,
            consumed,
            groups,
        }
    }
    pub fn find(
        &self,
        snapshot: &Snapshot,
        start: usize,
        visual: Option<RangeInclusive<usize>>,
    ) -> Result<Option<Match>, Error> {
        self.find_with_final_newline(snapshot, start, visual, false, None)
    }
    /// `find`と同じ一致を返すが、照合開始位置(`Match::consumed`の先頭)が
    /// `limit`を超える一致は探さずに`None`とする。
    pub fn find_limited(
        &self,
        snapshot: &Snapshot,
        start: usize,
        visual: Option<RangeInclusive<usize>>,
        limit: usize,
    ) -> Result<Option<Match>, Error> {
        if start > limit {
            return Ok(None);
        }
        Ok(self
            .find_with_final_newline(snapshot, start, visual, false, Some(limit))?
            .filter(|found| found.consumed.start <= limit))
    }
    /// The first match starting in one line, decided from that line's text
    /// when possible.
    ///
    /// `line` is the text of the line that starts at byte `line_start` of
    /// `snapshot`, with its LF, and `at` is an offset in it. `Found` and
    /// `NotInLine` are what [`Regex::find`] from `line_start + at` (without a
    /// Visual area) reports about a match that starts by the line's LF.
    /// `Unknown` means the line alone does not decide it.
    pub fn find_in_line(
        &self,
        snapshot: &Snapshot,
        line_start: usize,
        line: &str,
        at: usize,
    ) -> LineFind {
        let (range, captures) = match self.locate_in_line(snapshot, line, at) {
            Located::Found(range, captures) => (range, captures),
            Located::NotInLine => return LineFind::NotInLine,
            Located::Unknown => return LineFind::Unknown,
        };
        let shift = |span: Range<usize>| line_start + span.start..line_start + span.end;
        LineFind::Found(self.result(shift(range), |name| {
            captures
                .as_ref()
                .and_then(|captures| captures.get_group_by_name(name))
                .map(|span| shift(span.range()))
        }))
    }
    /// Whether a match starts in `line` at or after `at`, as `find_in_line`
    /// decides it, without building the match.
    pub fn matches_in_line(&self, snapshot: &Snapshot, line: &str, at: usize) -> Option<bool> {
        match self.locate_in_line(snapshot, line, at) {
            Located::Found(..) => Some(true),
            Located::NotInLine => Some(false),
            Located::Unknown => None,
        }
    }
    fn locate_in_line(&self, snapshot: &Snapshot, line: &str, at: usize) -> Located {
        let Engine::Linear {
            prefilter: Some(prefilter),
            ascii_fast: true,
            ..
        } = &self.engine
        else {
            return Located::Unknown;
        };
        // A match without a line break lies in its line, and the LF that ends
        // the line gives the same context as the text after it.
        if self.multiline
            || self.string_mode
            || snapshot.has_raw_bytes()
            || self
                .literal_search
                .as_ref()
                .is_some_and(|literal| literal.ignore_case)
            || !line.ends_with('\n')
            || at >= line.len()
            || !line.is_char_boundary(at)
        {
            return Located::Unknown;
        }
        let input = regex_cursor::Input::new(line).range(at..line.len());
        let (range, captures) = if let Some(literal) = &self.literal_search {
            // A case-sensitive literal first matches where its text first
            // occurs.
            match literal.finder.find(&line.as_bytes()[at..]) {
                Some(offset) => (
                    at + offset..at + offset + literal.finder.needle().len(),
                    None,
                ),
                None => return Located::NotInLine,
            }
        } else if self.starts == 0 && self.ends == 0 && self.groups == 0 {
            match prefilter.search(input) {
                Some(found) => (found.range(), None),
                None => return Located::NotInLine,
            }
        } else {
            let mut captures = prefilter.create_captures();
            prefilter.captures(input, &mut captures);
            match captures.get_match() {
                Some(found) => (found.range(), Some(captures)),
                None => return Located::NotInLine,
            }
        };
        // Past the LF, a match starts in a later line.
        if range.start >= line.len() {
            return Located::NotInLine;
        }
        if !line.as_bytes()[range.clone()].is_ascii()
            || line[range.end..]
                .chars()
                .next()
                .is_some_and(rv_core::is_composing)
        {
            return Located::Unknown;
        }
        Located::Found(range, captures)
    }
    fn find_with_final_newline(
        &self,
        snapshot: &Snapshot,
        start: usize,
        visual: Option<RangeInclusive<usize>>,
        final_newline: bool,
        limit: Option<usize>,
    ) -> Result<Option<Match>, Error> {
        let Some((chunk, offset)) = snapshot.chunk_at_byte(start) else {
            return Err(Error::Search("検索位置が範囲外です".into()));
        };
        if !chunk.is_char_boundary(start - offset) {
            return Err(Error::Search("検索位置が文字の途中です".into()));
        }
        if let Some(bounds) = &visual {
            if bounds.is_empty() {
                return Err(Error::Search("選択範囲が逆です".into()));
            }
            for &position in [bounds.start(), bounds.end()] {
                let Some((chunk, offset)) = snapshot.chunk_at_byte(position) else {
                    return Err(Error::Search("選択位置が範囲外です".into()));
                };
                if !chunk.is_char_boundary(position - offset) {
                    return Err(Error::Search("選択位置が文字の途中です".into()));
                }
            }
        }
        if let Some(literal) = self
            .literal_search
            .as_ref()
            .filter(|literal| literal.ignore_case || snapshot.has_raw_bytes())
        {
            return Ok(literal.find(snapshot, start, limit));
        }
        match &self.engine {
            Engine::Linear {
                prefilter,
                matcher,
                ascii_fast,
            } => {
                let start = if let Some(prefilter) =
                    prefilter.as_ref().filter(|_| !snapshot.has_raw_bytes())
                {
                    let input = regex_cursor::Input::new(cursor::SnapshotCursor::new(
                        snapshot,
                        start,
                        final_newline,
                    ))
                    .range(
                        start..match limit.filter(|_| !self.multiline) {
                            // A single-line match starting by `limit` ends by
                            // the newline that follows it.
                            Some(limit) => {
                                (limit + 1).min(snapshot.len_bytes() + usize::from(final_newline))
                            }
                            None => snapshot.len_bytes() + usize::from(final_newline),
                        },
                    );
                    let mut captures = prefilter.create_captures();
                    prefilter.captures(input, &mut captures);
                    let Some(found) = captures.get_match() else {
                        return Ok(None);
                    };
                    if *ascii_fast && ascii_candidate(snapshot, found.range(), final_newline) {
                        return Ok(Some(self.result(found.range(), |name| {
                            captures.get_group_by_name(name).map(|span| span.range())
                        })));
                    }
                    candidate_start(snapshot, found.start(), start)
                } else {
                    start
                };
                Ok(matcher
                    .find_limited(snapshot, start, final_newline, limit)
                    .map(|slots| {
                        self.result(matcher.group(&slots, None).expect("whole match"), |name| {
                            matcher.group(&slots, Some(name))
                        })
                    }))
            }
            Engine::Backtracking { regex, coordinator } => {
                if self.string_mode {
                    let text = snapshot.text();
                    return Ok(coordinator
                        .find_line(snapshot, &text, start, visual, &self.options)?
                        .map(|slots| {
                            self.result(
                                coordinator.group(&slots, None).expect("whole match"),
                                |name| coordinator.group(&slots, Some(name)),
                            )
                        }));
                }
                if self.visuals > 0 && visual.is_none() {
                    return Ok(None);
                }
                let mut offset = 0;
                for row in 0..snapshot.line_count() {
                    // Each row reports only matches that start in it.
                    if limit.is_some_and(|limit| offset > limit) {
                        return Ok(None);
                    }
                    let mut text = snapshot.line(row).expect("snapshot line");
                    let next = offset + text.len();
                    if text.ends_with('\n') {
                        text.pop();
                    }
                    if start > offset + text.len() {
                        offset = next;
                        continue;
                    }
                    if self.native_pattern
                        || snapshot.has_raw_bytes()
                        || coordinator.has_regstart()
                        || self.groups > 0
                        || self.starts > 0
                        || self.ends > 0
                        || text
                            .chars()
                            .zip(text.chars().skip(1))
                            .any(|(a, b)| composition::joins(a, b))
                    {
                        let line = rv_core::Buffer::with_empty_buffer(
                            snapshot
                                .text_range(offset..offset + text.len())
                                .expect("line bytes"),
                            false,
                        )
                        .snapshot();
                        let bounds = visual.as_ref().and_then(|bounds| {
                            (*bounds.end() >= offset && *bounds.start() <= offset + text.len())
                                .then(|| {
                                    bounds.start().saturating_sub(offset)
                                        ..=bounds.end().saturating_sub(offset).min(text.len())
                                })
                        });
                        if let Some(slots) = coordinator.find_line(
                            &line,
                            &text,
                            start.saturating_sub(offset),
                            bounds,
                            &self.options,
                        )? {
                            let range = coordinator.group(&slots, None).expect("whole match");
                            return Ok(Some(self.result(
                                offset + range.start..offset + range.end,
                                |name| {
                                    coordinator
                                        .group(&slots, Some(name))
                                        .map(|range| offset + range.start..offset + range.end)
                                },
                            )));
                        }
                        offset = next;
                        continue;
                    }
                    let dynamic = if let Some(bounds) = visual.as_ref().filter(|_| self.visuals > 0)
                    {
                        let assertion = if *bounds.end() < offset
                            || *bounds.start() > offset + text.len()
                        {
                            "(?!)".to_owned()
                        } else {
                            let min = bounds.start().saturating_sub(offset).min(text.len());
                            let max = bounds.end().saturating_sub(offset).min(text.len());
                            let min = text.char_indices().take_while(|(at, _)| *at < min).count();
                            let max = text.char_indices().take_while(|(at, _)| *at < max).count();
                            format!("(?<=\\A[\\s\\S]{{{min},{max}}})")
                        };
                        let mut pattern = self.template.clone();
                        for n in 0..self.visuals {
                            pattern = pattern.replace(&format!("(?P<vis{n}>)"), &assertion);
                        }
                        Some(fancy(&pattern, &self.options)?)
                    } else {
                        None
                    };
                    let regex = dynamic.as_ref().unwrap_or(regex);
                    if let Some(captures) = regex
                        .captures_from_pos(text.as_str(), start.saturating_sub(offset))
                        .map_err(|error| Error::Search(error.to_string()))?
                    {
                        let m = captures.get(0).expect("complete match");
                        return Ok(Some(self.result(
                            offset + m.start()..offset + m.end(),
                            |name| {
                                captures
                                    .name(name)
                                    .map(|m| offset + m.start()..offset + m.end())
                            },
                        )));
                    }
                    offset = next;
                }
                Ok(None)
            }
        }
    }
}
