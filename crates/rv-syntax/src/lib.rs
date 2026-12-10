//! Incremental syntax state, owned by the caller's parsing worker.

use rv_core::{Edit, Pos, Snapshot};
use std::ops::ControlFlow;

mod highlight;
mod inject;
use inject::{Injected, Injector};
use tree_sitter::{InputEdit, ParseOptions, Parser, Point, Query, Tree};

struct Parsed {
    snapshot: Snapshot,
    tree: Tree,
    injections: Vec<Injected>,
}

/// A grammar the syntax worker can parse, chosen by file extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Tsx,
    Go,
    Markdown,
    Bash,
    C,
    Css,
    Html,
    Json,
    Toml,
    Yaml,
}

impl Language {
    pub fn from_extension(extension: &str) -> Option<Self> {
        Some(match extension {
            "rs" => Self::Rust,
            "py" | "pyi" => Self::Python,
            "js" | "mjs" | "cjs" | "jsx" => Self::JavaScript,
            "ts" | "mts" | "cts" => Self::TypeScript,
            "tsx" => Self::Tsx,
            "go" => Self::Go,
            "md" | "markdown" => Self::Markdown,
            "sh" | "bash" => Self::Bash,
            "c" | "h" => Self::C,
            "css" => Self::Css,
            "html" | "htm" => Self::Html,
            "json" | "jsonc" => Self::Json,
            "toml" => Self::Toml,
            "yaml" | "yml" => Self::Yaml,
            _ => return None,
        })
    }

    /// The Vim 'filetype' name of the grammar.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "python",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Tsx => "typescriptreact",
            Self::Go => "go",
            Self::Markdown => "markdown",
            Self::Bash => "sh",
            Self::C => "c",
            Self::Css => "css",
            Self::Html => "html",
            Self::Json => "json",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
        }
    }

    /// A Vim 'filetype' value or a fenced code block's language name.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "rust" => Self::Rust,
            "python" => Self::Python,
            "javascript" | "javascriptreact" => Self::JavaScript,
            "typescript" => Self::TypeScript,
            "typescriptreact" => Self::Tsx,
            "go" => Self::Go,
            "markdown" => Self::Markdown,
            "shell" => Self::Bash,
            "c" => Self::C,
            "css" => Self::Css,
            "html" => Self::Html,
            "json" => Self::Json,
            "toml" => Self::Toml,
            "yaml" => Self::Yaml,
            _ => return Self::from_extension(name),
        })
    }

    /// The grammar for a file: its name, its extension, then a `#!` first line.
    pub fn detect(path: &std::path::Path, first_line: impl FnOnce() -> Vec<u8>) -> Option<Self> {
        let named = path
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .and_then(Self::from_file_name);
        let extension = || {
            path.extension()
                .and_then(std::ffi::OsStr::to_str)
                .and_then(Self::from_extension)
        };
        named
            .or_else(extension)
            .or_else(|| Self::from_shebang(&first_line()))
    }

    fn from_file_name(name: &str) -> Option<Self> {
        Some(match name {
            ".bashrc" | ".bash_profile" | ".bash_login" | ".bash_logout" | ".bash_aliases"
            | ".profile" | "PKGBUILD" | "APKBUILD" => Self::Bash,
            "Cargo.lock" | "Pipfile" | "poetry.lock" | "uv.lock" => Self::Toml,
            ".clang-format" | ".clang-tidy" | ".clangd" => Self::Yaml,
            ".babelrc" | ".eslintrc" | ".prettierrc" | ".jshintrc" | "flake.lock" => Self::Json,
            _ => return None,
        })
    }

    fn from_shebang(line: &[u8]) -> Option<Self> {
        let command = std::str::from_utf8(line.strip_prefix(b"#!")?).ok()?;
        let mut words = command.split_ascii_whitespace();
        let mut program = words.next()?.rsplit('/').next()?;
        if program == "env" {
            program = words.find(|word| !word.starts_with('-') && !word.contains('='))?;
        }
        let program = program.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        Some(match program {
            "sh" | "bash" | "dash" | "ksh" | "ash" => Self::Bash,
            "python" | "pypy" => Self::Python,
            "node" | "nodejs" => Self::JavaScript,
            _ => return None,
        })
    }

    /// Whether the grammar's highlight query lists specific patterns before
    /// catch-alls, so that the first pattern capturing a node decides it.
    fn first_pattern_wins(self) -> bool {
        matches!(self, Self::Rust | Self::Go | Self::Json)
    }

    fn grammar(self) -> (tree_sitter::Language, String) {
        use tree_sitter_javascript::{HIGHLIGHT_QUERY as JS, JSX_HIGHLIGHT_QUERY as JSX};
        use tree_sitter_typescript::HIGHLIGHTS_QUERY as TS;
        let (language, queries): (tree_sitter::Language, &[&str]) = match self {
            Self::Rust => (
                tree_sitter_rust::LANGUAGE.into(),
                &[tree_sitter_rust::HIGHLIGHTS_QUERY],
            ),
            Self::Python => (
                tree_sitter_python::LANGUAGE.into(),
                &[tree_sitter_python::HIGHLIGHTS_QUERY],
            ),
            Self::JavaScript => (tree_sitter_javascript::LANGUAGE.into(), &[JS, JSX]),
            Self::TypeScript => (
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
                &[TS, JS],
            ),
            Self::Tsx => (tree_sitter_typescript::LANGUAGE_TSX.into(), &[TS, JS, JSX]),
            Self::Go => (
                tree_sitter_go::LANGUAGE.into(),
                &[tree_sitter_go::HIGHLIGHTS_QUERY],
            ),
            Self::Markdown => (
                tree_sitter_md::LANGUAGE.into(),
                &[tree_sitter_md::HIGHLIGHT_QUERY_BLOCK],
            ),
            Self::Bash => (
                tree_sitter_bash::LANGUAGE.into(),
                &[tree_sitter_bash::HIGHLIGHT_QUERY],
            ),
            Self::C => (
                tree_sitter_c::LANGUAGE.into(),
                &[tree_sitter_c::HIGHLIGHT_QUERY],
            ),
            Self::Css => (
                tree_sitter_css::LANGUAGE.into(),
                &[tree_sitter_css::HIGHLIGHTS_QUERY],
            ),
            Self::Html => (
                tree_sitter_html::LANGUAGE.into(),
                &[tree_sitter_html::HIGHLIGHTS_QUERY],
            ),
            Self::Json => (
                tree_sitter_json::LANGUAGE.into(),
                &[tree_sitter_json::HIGHLIGHTS_QUERY],
            ),
            Self::Toml => (
                tree_sitter_toml_ng::LANGUAGE.into(),
                &[tree_sitter_toml_ng::HIGHLIGHTS_QUERY],
            ),
            Self::Yaml => (
                tree_sitter_yaml::LANGUAGE.into(),
                &[tree_sitter_yaml::HIGHLIGHTS_QUERY],
            ),
        };
        (language, queries.join("\n"))
    }
}

/// A parser and its last completed tree for one document.
pub struct SyntaxParser {
    language: Language,
    parser: Parser,
    query: Query,
    injector: Injector,
    state: Option<Parsed>,
}

impl SyntaxParser {
    pub fn new(language: Language) -> Result<Self, String> {
        let (grammar, query) = language.grammar();
        let mut parser = Parser::new();
        parser
            .set_language(&grammar)
            .map_err(|error| error.to_string())?;
        let query = Query::new(&grammar, &query).map_err(|error| error.to_string())?;
        let injector = Injector::new(language, &grammar)?;
        Ok(Self {
            language,
            parser,
            query,
            injector,
            state: None,
        })
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn baseline(&self) -> Option<&Snapshot> {
        Some(&self.state.as_ref()?.snapshot)
    }

    /// Apply byte edits in order if their baseline is still cached.
    pub fn reparse(
        &mut self,
        snapshot: &Snapshot,
        changes: Option<(&Snapshot, &[Edit])>,
        cancelled: impl Fn() -> bool,
    ) -> bool {
        if cancelled() || u32::try_from(snapshot.len_bytes()).is_err() {
            return false;
        }
        if self
            .state
            .as_ref()
            .is_some_and(|state| same_text(&state.snapshot, snapshot))
        {
            return true;
        }
        let edited_tree = changes.and_then(|(baseline, edits)| {
            let state = self.state.as_ref()?;
            if !same_text(&state.snapshot, baseline) {
                return None;
            }
            let mut tree = state.tree.clone();
            for edit in baseline.edit_coordinates(edits)? {
                u32::try_from(edit.old.end).ok()?;
                u32::try_from(edit.new_end_byte).ok()?;
                tree.edit(&InputEdit {
                    start_byte: edit.old.start,
                    old_end_byte: edit.old.end,
                    new_end_byte: edit.new_end_byte,
                    start_position: point(edit.start),
                    old_end_position: point(edit.old_end),
                    new_end_position: point(edit.new_end),
                });
            }
            Some(tree)
        });

        let mut read = |byte, _| read_at(snapshot, byte);
        let mut progress = |_: &tree_sitter::ParseState| {
            if cancelled() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let parsed = self.parser.parse_with_options(
            &mut read,
            edited_tree.as_ref(),
            Some(ParseOptions::new().progress_callback(&mut progress)),
        );
        if let Some(tree) = parsed
            && !cancelled()
            && let Some(injections) = self.injector.parse(&tree, snapshot, &cancelled)
        {
            self.state = Some(Parsed {
                snapshot: snapshot.clone(),
                tree,
                injections,
            });
            true
        } else {
            self.parser.reset();
            false
        }
    }
}

fn read_at(snapshot: &Snapshot, byte: usize) -> &[u8] {
    if byte >= snapshot.len_bytes() {
        return &[];
    }
    let (chunk, start) = snapshot.chunk_at_byte(byte).expect("byte in snapshot");
    &chunk.as_bytes()[byte - start..]
}

fn point(position: Pos) -> Point {
    Point::new(position.line, position.byte)
}

fn same_text(left: &Snapshot, right: &Snapshot) -> bool {
    left.version() == right.version() && left.shares_text(right)
}

#[cfg(test)]
mod tests;
