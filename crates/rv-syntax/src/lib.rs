//! Incremental syntax state, owned by the caller's parsing worker.

use rv_core::{Edit, Pos, Snapshot};
use std::ops::ControlFlow;

mod highlight;
use tree_sitter::{InputEdit, ParseOptions, Parser, Point, Query, Tree};

struct Parsed {
    snapshot: Snapshot,
    tree: Tree,
}

/// A grammar the syntax worker can parse, chosen by file extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Tsx,
    Go,
    Markdown,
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
            _ => return None,
        })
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
        };
        (language, queries.join("\n"))
    }
}

/// A parser and its last completed tree for one document.
pub struct SyntaxParser {
    language: Language,
    parser: Parser,
    query: Query,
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
        Ok(Self {
            language,
            parser,
            query,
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

        let mut read = |byte, _| {
            if byte >= snapshot.len_bytes() {
                return &[][..];
            }
            let (chunk, start) = snapshot.chunk_at_byte(byte).expect("byte in snapshot");
            &chunk.as_bytes()[byte - start..]
        };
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
        {
            self.state = Some(Parsed {
                snapshot: snapshot.clone(),
                tree,
            });
            true
        } else {
            self.parser.reset();
            false
        }
    }
}

fn point(position: Pos) -> Point {
    Point::new(position.line, position.byte)
}

fn same_text(left: &Snapshot, right: &Snapshot) -> bool {
    left.version() == right.version() && left.shares_text(right)
}

#[cfg(test)]
mod tests;
