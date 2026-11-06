//! VimパターンのASTと、ロープ/行単位の正規表現実行。
mod ast;
mod cursor;
mod highlights;
mod word_assertions;
mod word_nfa;
pub use ast::{Ast, Case, ClassItem, Expr, Look, parse};
pub use highlights::HighlightMap;
use rv_core::Snapshot;
use std::ops::{Range, RangeInclusive};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Parse {
        offset: usize,
        message: &'static str,
    },
    Compile(String),
    Search(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse { offset, message } => write!(f, "{message} (位置{offset})"),
            Self::Compile(message) | Self::Search(message) => f.write_str(message),
        }
    }
}
impl std::error::Error for Error {}
#[derive(Clone, Debug)]
pub struct CompileOptions {
    pub keyword: rv_core::KeywordSet,
    pub ignore_case: bool,
    pub smart_case: bool,
    pub backtrack_limit: usize,
}
impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            keyword: rv_core::KeywordSet::default(),
            ignore_case: false,
            smart_case: false,
            backtrack_limit: 1_000_000,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Linear,
    Backtracking,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub range: Range<usize>,
    pub consumed: Range<usize>,
    pub groups: Vec<Option<Range<usize>>>,
}
enum Engine {
    Linear(regex_cursor::engines::meta::Regex),
    Backtracking(fancy_regex::Regex),
    WordLinear(word_nfa::WordNfa),
}
pub struct Regex {
    engine: Engine,
    template: String,
    groups: usize,
    starts: usize,
    ends: usize,
    visuals: usize,
    options: CompileOptions,
}
struct Emitter {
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
    fn emit(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Empty => String::new(),
            Expr::Literal(c) => literal(*c),
            Expr::Any(false) => ".".into(),
            Expr::Any(true) => "[\\s\\S]".into(),
            Expr::StartLine => "^".into(),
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
            } => {
                let mut contents = String::new();
                let mut named = String::new();
                for item in items {
                    match item {
                        ClassItem::Char(c) => contents.push_str(&literal(*c)),
                        ClassItem::Range(a, b) => {
                            contents.push_str(&format!("{}-{}", literal(*a), literal(*b)))
                        }
                        ClassItem::Named(name) => named.push_str(&format!("[:{name}:]")),
                    }
                }
                if !contents.is_empty() {
                    let syntax = regex_cursor::regex_automata::util::syntax::Config::new()
                        .case_insensitive(self.ignore_case && !case_sensitive);
                    contents = regex_cursor::regex_automata::util::syntax::parse_with(
                        &format!("[{contents}]"),
                        &syntax,
                    )
                    .expect("generated character class")
                    .to_string();
                }
                contents.push_str(&named);
                let base = if contents.is_empty() && !negated {
                    r"[^\s\S]".to_owned()
                } else if *negated {
                    format!("(?-i:[^\\n{contents}])")
                } else {
                    format!("(?-i:[[{contents}]&&[^\\n]])")
                };
                if *newline {
                    format!("(?:{base}|\\n)")
                } else {
                    base
                }
            }
            Expr::Sequence(nodes) => nodes.iter().map(|node| self.emit(node)).collect::<String>(),
            Expr::Alternative(nodes) => format!(
                "(?:{})",
                nodes
                    .iter()
                    .map(|node| self.emit(node))
                    .collect::<Vec<_>>()
                    .join("|")
            ),
            Expr::Group { id, expr } => {
                let body = self.emit(expr);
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
                let mut body = self.emit(expr);
                if self.word.is_some() && expr.nullable() {
                    // Keep the repeated capture in the backtracking VM. Delegating
                    // it to the linear engine drops the last empty iteration.
                    body.push_str(r"(?=[\s\S]|\z)");
                }
                let repeat = match max {
                    None => format!("{{{min},}}"),
                    Some(max) if min == max => format!("{{{min}}}"),
                    Some(max) => format!("{{{min},{max}}}"),
                };
                format!("(?:{body}){repeat}{}", if *greedy { "" } else { "?" })
            }
            Expr::Backreference(id) => format!("\\k<v{id}>"),
            Expr::Look { expr, kind } => {
                let body = self.emit(expr);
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
                format!("(?P<zs{n}>)")
            }
            Expr::EndMatch => {
                let n = self.ends;
                self.ends += 1;
                format!("(?P<ze{n}>)")
            }
            Expr::Visual => {
                let n = self.visuals;
                self.visuals += 1;
                format!("(?P<vis{n}>)")
            }
        }
    }
}
fn fancy(pattern: &str, options: &CompileOptions) -> Result<fancy_regex::Regex, Error> {
    fancy_regex::RegexBuilder::new(pattern)
        .backtrack_limit(options.backtrack_limit)
        .build()
        .map_err(|error| Error::Compile(error.to_string()))
}
impl Regex {
    pub fn compile(pattern: &str, options: CompileOptions) -> Result<Self, Error> {
        let ast = parse(pattern)?;
        if ast.expr.fancy() && ast.expr.multiline() {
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
        let word_fancy = boundaries
            && options.keyword != rv_core::KeywordSet::default()
            && !ast.expr.multiline();
        let mut emitter = Emitter {
            word: (boundaries && (ast.expr.fancy() || word_fancy))
                .then(|| word_assertions::WordAssertions::new(options.keyword)),
            ignore_case: ignore,
            starts: 0,
            ends: 0,
            visuals: 0,
        };
        let template = format!(
            "(?m{}){}",
            if ignore { "i" } else { "" },
            emitter.emit(&ast.expr)
        );
        let engine = if ast.expr.fancy() || word_fancy {
            Engine::Backtracking(fancy(&template, &options)?)
        } else if boundaries {
            Engine::WordLinear(word_nfa::WordNfa::compile(&template, options.keyword)?)
        } else {
            Engine::Linear(
                regex_cursor::engines::meta::Regex::new(&template)
                    .map_err(|error| Error::Compile(error.to_string()))?,
            )
        };
        Ok(Self {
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
            Engine::Linear(_) => EngineKind::Linear,
            Engine::WordLinear(_) => EngineKind::Linear,
            Engine::Backtracking(_) => EngineKind::Backtracking,
        }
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
        self.find_with_final_newline(snapshot, start, visual, false)
    }
    fn find_with_final_newline(
        &self,
        snapshot: &Snapshot,
        start: usize,
        visual: Option<RangeInclusive<usize>>,
        final_newline: bool,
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
        match &self.engine {
            Engine::WordLinear(engine) => {
                Ok(engine.find(snapshot, start, final_newline).map(|slots| {
                    self.result(engine.group(&slots, None).expect("whole match"), |name| {
                        engine.group(&slots, Some(name))
                    })
                }))
            }
            Engine::Linear(regex) => {
                let mut captures = regex.create_captures();
                regex.captures(
                    regex_cursor::Input::new(cursor::SnapshotCursor::new(
                        snapshot,
                        start,
                        final_newline,
                    ))
                    .range(start..snapshot.len_bytes() + usize::from(final_newline)),
                    &mut captures,
                );
                let Some(found) = captures.get_match() else {
                    return Ok(None);
                };
                Ok(Some(self.result(found.range(), |name| {
                    captures.get_group_by_name(name).map(|span| span.range())
                })))
            }
            Engine::Backtracking(regex) => {
                if self.visuals > 0 && visual.is_none() {
                    return Ok(None);
                }
                let mut offset = 0;
                for row in 0..snapshot.line_count() {
                    let mut text = snapshot.line(row).expect("snapshot line");
                    let next = offset + text.len();
                    if text.ends_with('\n') {
                        text.pop();
                    }
                    if start > offset + text.len() {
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
