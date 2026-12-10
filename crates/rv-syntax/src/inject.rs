use crate::{Language, read_at};
use rv_core::Snapshot;
use std::collections::HashMap;
use std::ops::{ControlFlow, Range};
use tree_sitter::{
    ParseOptions, Parser, Query, QueryCursor, QueryCursorOptions, QueryCursorState,
    StreamingIterator, Tree,
};

const FENCES: &str =
    "(fenced_code_block (info_string (language) @language) (code_fence_content) @content)";

/// A fenced code block parsed with the grammar its info string names.
pub(crate) struct Injected {
    pub(crate) language: Language,
    pub(crate) tree: Tree,
    pub(crate) content: Range<usize>,
}

pub(crate) struct Injector {
    fences: Option<Query>,
    grammars: HashMap<Language, (Parser, Query)>,
}

impl Injector {
    pub(crate) fn new(language: Language, grammar: &tree_sitter::Language) -> Result<Self, String> {
        let fences = (language == Language::Markdown)
            .then(|| Query::new(grammar, FENCES))
            .transpose()
            .map_err(|error| error.to_string())?;
        Ok(Self {
            fences,
            grammars: HashMap::new(),
        })
    }

    pub(crate) fn query(&self, language: Language) -> &Query {
        &self.grammars[&language].1
    }

    /// `None` when cancelled before every block was parsed.
    pub(crate) fn parse(
        &mut self,
        tree: &Tree,
        snapshot: &Snapshot,
        cancelled: &impl Fn() -> bool,
    ) -> Option<Vec<Injected>> {
        let Some(fences) = &self.fences else {
            return Some(Vec::new());
        };
        let mut blocks = Vec::new();
        let mut cursor = QueryCursor::new();
        let mut progress = |_: &QueryCursorState| {
            if cancelled() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        let options = QueryCursorOptions::new().progress_callback(&mut progress);
        let mut matches = cursor.matches_with_options(
            fences,
            tree.root_node(),
            |node: tree_sitter::Node<'_>| std::iter::once(text(snapshot, node.byte_range())),
            options,
        );
        while let Some(matched) = matches.next() {
            let [name, content] = matched.captures() else {
                continue;
            };
            let name = String::from_utf8_lossy(&text(snapshot, name.node.byte_range()))
                .to_ascii_lowercase();
            if let Some(language) = Language::from_name(&name)
                && language != Language::Markdown
            {
                blocks.push((language, content.node.range()));
            }
        }
        if cancelled() {
            return None;
        }

        let mut injected = Vec::with_capacity(blocks.len());
        for (language, range) in blocks {
            let Some((parser, _)) = self.grammar(language) else {
                continue;
            };
            parser
                .set_included_ranges(std::slice::from_ref(&range))
                .expect("one code block is an ordered range");
            let mut read = |byte, _| read_at(snapshot, byte);
            let mut progress = |_: &tree_sitter::ParseState| {
                if cancelled() {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            };
            let Some(tree) = parser.parse_with_options(
                &mut read,
                None,
                Some(ParseOptions::new().progress_callback(&mut progress)),
            ) else {
                parser.reset();
                return None;
            };
            injected.push(Injected {
                language,
                tree,
                content: range.start_byte..range.end_byte,
            });
        }
        Some(injected)
    }

    fn grammar(&mut self, language: Language) -> Option<&mut (Parser, Query)> {
        use std::collections::hash_map::Entry;
        match self.grammars.entry(language) {
            Entry::Occupied(entry) => Some(entry.into_mut()),
            Entry::Vacant(entry) => {
                let (grammar, query) = language.grammar();
                let mut parser = Parser::new();
                parser.set_language(&grammar).ok()?;
                let query = Query::new(&grammar, &query).ok()?;
                Some(entry.insert((parser, query)))
            }
        }
    }
}

fn text(snapshot: &Snapshot, bytes: Range<usize>) -> Vec<u8> {
    let mut text = Vec::with_capacity(bytes.len());
    let mut at = bytes.start;
    while at < bytes.end {
        let chunk = read_at(snapshot, at);
        let take = chunk.len().min(bytes.end - at);
        text.extend_from_slice(&chunk[..take]);
        at += take;
    }
    text
}
