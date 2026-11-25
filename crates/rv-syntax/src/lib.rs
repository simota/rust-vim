//! Incremental syntax state, owned by the caller's parsing worker.

use rv_core::{Edit, Pos, Snapshot};
use std::ops::ControlFlow;
use tree_sitter::{InputEdit, LanguageError, ParseOptions, Parser, Point, Tree};

struct Parsed {
    snapshot: Snapshot,
    tree: Tree,
}

/// A parser and its last completed tree for one document.
pub struct SyntaxParser {
    parser: Parser,
    state: Option<Parsed>,
}

impl SyntaxParser {
    pub fn rust() -> Result<Self, LanguageError> {
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
        Ok(Self {
            parser,
            state: None,
        })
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
