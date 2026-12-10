use super::*;
use rv_core::{Buffer, HighlightKind};

const SOURCE: &str = "fn kept() {}\nfn replaced() { old(); }\nfn tail() {}\n";

#[test]
fn edits_reuse_an_unchanged_subtree() {
    let mut syntax = SyntaxParser::new(Language::Rust).unwrap();
    let baseline = Buffer::new(SOURCE.into()).snapshot();
    assert!(syntax.reparse(&baseline, None, || false));
    let original_node = syntax.state.as_ref().unwrap().tree.root_node();
    assert!(!original_node.has_error());
    let kept = original_node.named_child(0).unwrap().id();

    let at = SOURCE.find("old").unwrap();
    let replacement = "renamed";
    let edit = Edit {
        range: at..at + 3,
        text: replacement.into(),
    };
    let edited = Buffer::new(SOURCE.replace("old", replacement)).snapshot();
    assert!(syntax.reparse(&edited, Some((&baseline, &[edit])), || false));
    let changed_node = syntax.state.as_ref().unwrap().tree.root_node();
    assert!(!changed_node.has_error());
    assert_eq!(changed_node.named_child(0).unwrap().id(), kept);
    assert_eq!(
        changed_node.end_byte(),
        SOURCE.len() + replacement.len() - 3
    );

    let mut fresh = SyntaxParser::new(Language::Rust).unwrap();
    assert!(fresh.reparse(&edited, None, || false));
    assert_eq!(
        changed_node.to_sexp(),
        fresh.state.as_ref().unwrap().tree.root_node().to_sexp()
    );
}

#[test]
fn a_replacement_with_an_unrelated_baseline_is_parsed_from_scratch() {
    let mut syntax = SyntaxParser::new(Language::Rust).unwrap();
    let baseline = Buffer::new(SOURCE.into()).snapshot();
    assert!(syntax.reparse(&baseline, None, || false));
    let unrelated = Buffer::new("fn unrelated() {}".into()).snapshot();
    let edited = Buffer::new("struct Other;".into()).snapshot();
    assert!(syntax.reparse(&edited, Some((&unrelated, &[])), || false));
    let root = syntax.state.as_ref().unwrap().tree.root_node();
    assert_eq!(root.named_child_count(), 1);
    assert_eq!(root.named_child(0).unwrap().kind(), "struct_item");
    assert_eq!(root.end_byte(), edited.len_bytes());
}

#[test]
fn cancellation_keeps_the_last_completed_tree_and_resets_the_parser() {
    use std::cell::Cell;

    let mut syntax = SyntaxParser::new(Language::Rust).unwrap();
    let baseline = Buffer::new(SOURCE.into()).snapshot();
    let edited = Buffer::new("const KEY: u8 = 0;\n".repeat(5_000)).snapshot();
    assert!(syntax.reparse(&baseline, None, || false));

    let checks = Cell::new(0);
    assert!(!syntax.reparse(&edited, None, || {
        let count = checks.get() + 1;
        checks.set(count);
        count >= 2
    }));
    assert!(checks.get() >= 2);
    assert!(
        syntax
            .state
            .as_ref()
            .unwrap()
            .snapshot
            .shares_text(&baseline)
    );

    let new = Buffer::new("struct Other;".into()).snapshot();
    assert!(syntax.reparse(&new, None, || false));
    assert_eq!(
        syntax.state.as_ref().unwrap().tree.root_node().to_sexp(),
        "(source_file (struct_item name: (type_identifier)))"
    );
}

#[test]
fn multiline_transaction_uses_the_same_points_as_a_full_parse() {
    use rv_core::{MarkPolicy, Transaction, UndoSave};

    let mut buffer =
        Buffer::new("fn kept() {}\nfn replaced() { let value = \"日本\"; }\nfn tail() {}\n".into());
    let before = buffer.snapshot();
    let start = before.text().find("日本").unwrap();
    let replacement = "日\n語";
    let edits = vec![
        Edit {
            range: start..start + "日本".len(),
            text: replacement.into(),
        },
        Edit {
            range: start + replacement.len() + 1..start + replacement.len() + 1,
            text: ".len()".into(),
        },
    ];
    let mut incremental = SyntaxParser::new(Language::Rust).unwrap();
    assert!(incremental.reparse(&before, None, || false));
    let notice = buffer.apply(Transaction {
        edits,
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    let after = buffer.snapshot();
    assert!(incremental.reparse(&after, Some((&before, &notice.edits)), || false));

    let mut full = SyntaxParser::new(Language::Rust).unwrap();
    assert!(full.reparse(&after, None, || false));
    let tree = |parser: &SyntaxParser| {
        let root = parser.state.as_ref().unwrap().tree.root_node();
        assert!(!root.has_error());
        (root.to_sexp(), root.end_position())
    };
    assert_eq!(tree(&incremental), tree(&full));
}

#[test]
fn highlights_only_requested_bytes_including_edges_inside_a_comment() {
    use rv_core::HighlightKind::{Comment, Constant, Function, Keyword, String};

    let source =
        "fn first() {}\n/* block comment */\nfn second() { let n = 23; let s = \"日本\"; }\n";
    let snapshot = Buffer::new(source.into()).snapshot();
    let mut parser = SyntaxParser::new(Language::Rust).unwrap();
    assert!(parser.reparse(&snapshot, None, || false));
    let block_text = source.find("block").unwrap();
    let start = source.find("fn second").unwrap();
    let query_ranges = vec![block_text..block_text + 5, start..source.len()];
    let highlights = parser.highlights(&query_ranges, || false).unwrap();
    let style = |fragment: &str| {
        let start = source.find(fragment).unwrap();
        highlights.intersecting(start..start + fragment.len())
    };
    assert_eq!(style("first"), None);
    assert_eq!(style("/*"), None);
    assert_eq!(style("block"), Some(Comment));
    assert_eq!(style("comment"), None);
    assert_eq!(highlights.intersecting(start..start + 2), Some(Keyword));
    assert_eq!(style("second"), Some(Function));
    assert_eq!(style("23"), Some(Constant));
    assert_eq!(style("日本"), Some(String));
}

#[test]
fn a_cancelled_highlight_query_publishes_no_partial_spans() {
    let snapshot = Buffer::new("fn kept() {}".into()).snapshot();
    let mut parser = SyntaxParser::new(Language::Rust).unwrap();
    assert!(parser.reparse(&snapshot, None, || false));
    let range = 0..snapshot.len_bytes();
    assert!(
        parser
            .highlights(std::slice::from_ref(&range), || true)
            .is_none()
    );
    assert!(
        parser
            .highlights(std::slice::from_ref(&range), || false)
            .is_some()
    );
}

fn assert_styles(language: Language, source: &str, want: &[(&str, Option<HighlightKind>)]) {
    let snapshot = Buffer::new(source.into()).snapshot();
    let mut parser = SyntaxParser::new(language).unwrap();
    assert!(parser.reparse(&snapshot, None, || false));
    let root = parser.state.as_ref().unwrap().tree.root_node();
    assert!(!root.has_error(), "{language:?}: {}", root.to_sexp());
    let range = 0..source.len();
    let highlights = parser
        .highlights(std::slice::from_ref(&range), || false)
        .unwrap();
    for &(fragment, kind) in want {
        let start = source.find(fragment).unwrap();
        assert_eq!(
            highlights.intersecting(start..start + fragment.len()),
            kind,
            "{language:?} {fragment:?}"
        );
    }
}

#[test]
fn every_language_parses_and_highlights_its_own_syntax() {
    use HighlightKind::{
        Boolean, Comment, Constant, Function, Keyword, Number, PreProc, Property, String, Tag,
        Title, Type,
    };

    assert_styles(
        Language::Python,
        "# note\ndef area(r):\n    return \"pi\"\n",
        &[
            ("note", Some(Comment)),
            ("def", Some(Keyword)),
            ("area", Some(Function)),
            ("\"pi\"", Some(String)),
        ],
    );
    assert_styles(
        Language::JavaScript,
        "// note\nfunction area(r) { return <b>{'pi'}</b>; }\n",
        &[
            ("note", Some(Comment)),
            ("function", Some(Keyword)),
            ("area", Some(Function)),
            ("'pi'", Some(String)),
        ],
    );
    assert_styles(
        Language::TypeScript,
        "// note\nfunction area(r: Shape): number { return 'pi'.length; }\n",
        &[
            ("note", Some(Comment)),
            ("function", Some(Keyword)),
            ("area", Some(Function)),
            ("Shape", Some(Type)),
            ("'pi'", Some(String)),
        ],
    );
    assert_styles(
        Language::Tsx,
        "const view = (s: Shape) => <b>{'pi'}</b>;\n",
        &[
            ("const", Some(Keyword)),
            ("Shape", Some(Type)),
            ("'pi'", Some(String)),
        ],
    );
    assert_styles(
        Language::Go,
        "package main\n// note\nfunc area(r Shape) string { return \"pi\" }\n",
        &[
            ("note", Some(Comment)),
            ("func", Some(Keyword)),
            ("area", Some(Function)),
            ("Shape", Some(Type)),
            ("\"pi\"", Some(String)),
        ],
    );
    assert_styles(
        Language::Markdown,
        "# Title\n\nBody\n\n```\ncode\n```\n",
        &[
            ("Title", Some(Title)),
            ("Body", None),
            ("code", Some(String)),
        ],
    );
    assert_styles(
        Language::Bash,
        "# note\nif [ -n \"$x\" ]; then echo 'hi'; fi\n",
        &[
            ("note", Some(Comment)),
            ("if", Some(Keyword)),
            ("echo", Some(Function)),
            ("'hi'", Some(String)),
        ],
    );
    assert_styles(
        Language::C,
        "#include <stdio.h>\n/* note */\nint area(int r) { return 42; }\n",
        &[
            ("#include", Some(Keyword)),
            ("note", Some(Comment)),
            ("int", Some(Type)),
            ("area", Some(Function)),
            ("42", Some(Number)),
        ],
    );
    assert_styles(
        Language::Css,
        "/* note */\n.box { color: red; width: 10px; }\n",
        &[
            ("note", Some(Comment)),
            ("color", Some(Property)),
            ("10", Some(Number)),
        ],
    );
    assert_styles(
        Language::Html,
        "<!-- note -->\n<p class=\"x\">hi</p>\n",
        &[
            ("note", Some(Comment)),
            ("p", Some(Tag)),
            ("class", Some(PreProc)),
            ("\"x\"", Some(String)),
            ("hi", None),
        ],
    );
    assert_styles(
        Language::Json,
        "{\"key\": [1, true, null, \"text\"]}\n",
        &[
            ("\"key\"", Some(Property)),
            ("1", Some(Number)),
            ("true", Some(Constant)),
            ("null", Some(Constant)),
            ("\"text\"", Some(String)),
        ],
    );
    assert_styles(
        Language::Toml,
        "# note\n[table]\nkey = \"text\"\nflag = true\n",
        &[
            ("note", Some(Comment)),
            ("table", Some(Type)),
            ("key", Some(Type)),
            ("\"text\"", Some(String)),
            ("true", Some(Boolean)),
        ],
    );
    assert_styles(
        Language::Yaml,
        "# note\nkey: text\ncount: 3\n",
        &[
            ("note", Some(Comment)),
            ("key", Some(Property)),
            ("3", Some(Number)),
        ],
    );
    assert_styles(
        Language::Rust,
        "#[derive(Debug)]\nfn f() { println!(\"a\\nb\"); }\n",
        &[
            ("derive", Some(PreProc)),
            ("println", Some(PreProc)),
            ("\"a", Some(String)),
            ("b\"", Some(String)),
        ],
    );
}

#[test]
fn each_grammar_keeps_the_pattern_precedence_its_query_is_written_for() {
    use HighlightKind::{Constant, Function, Identifier, Property, String, Type};

    assert_styles(
        Language::Rust,
        "fn f() { Some(1); }\n",
        &[("Some", Some(Type)), ("1", Some(Constant))],
    );
    assert_styles(
        Language::Go,
        "package main\nfunc f() { s.Close(); v := s.field }\n",
        &[
            ("Close", Some(Function)),
            ("field", Some(Property)),
            ("v :=", Some(Identifier)),
        ],
    );
    assert_styles(
        Language::Python,
        "def area(r):\n    return Shape(r)\n",
        &[
            ("area", Some(Function)),
            ("Shape", Some(Function)),
            ("r)", Some(Identifier)),
        ],
    );
    assert_styles(
        Language::Yaml,
        "key: value\n",
        &[("key", Some(Property)), ("value", Some(String))],
    );
}

#[test]
fn a_nested_capture_overrides_its_parent_only_where_it_lies() {
    use HighlightKind::{Special, String};

    assert_styles(
        Language::Rust,
        "fn f() { let s = \"a\\nb\"; }\n",
        &[
            ("\"a", Some(String)),
            ("\\n", Some(Special)),
            ("b\"", Some(String)),
        ],
    );
}

#[test]
fn a_fenced_code_block_is_highlighted_with_the_grammar_it_names() {
    use HighlightKind::{Comment, Constant, Function, Keyword, String};

    let source = "# Doc\n\n```rust\nfn main() { let n = 7; }\n```\n\n```PYTHON\n# note\n```\n\n```nope\nfn plain() {}\n```\n";
    assert_styles(
        Language::Markdown,
        source,
        &[
            ("fn main", Some(Keyword)),
            ("main", Some(Function)),
            ("7", Some(Constant)),
            ("note", Some(Comment)),
            ("fn plain", Some(String)),
        ],
    );

    let snapshot = Buffer::new(source.into()).snapshot();
    let mut parser = SyntaxParser::new(Language::Markdown).unwrap();
    assert!(parser.reparse(&snapshot, None, || false));
    let start = source.find("let n").unwrap();
    let range = start..start + 3;
    let highlights = parser
        .highlights(std::slice::from_ref(&range), || false)
        .unwrap();
    assert_eq!(highlights.intersecting(range), Some(Keyword));

    let gap = source.find(" main").unwrap();
    let whole = 0..source.len();
    let highlights = parser
        .highlights(std::slice::from_ref(&whole), || false)
        .unwrap();
    assert_eq!(highlights.intersecting(gap..gap + 1), None);
}

#[test]
fn file_extensions_choose_the_grammar() {
    for (extension, want) in [
        ("rs", Some(Language::Rust)),
        ("py", Some(Language::Python)),
        ("pyi", Some(Language::Python)),
        ("js", Some(Language::JavaScript)),
        ("mjs", Some(Language::JavaScript)),
        ("cjs", Some(Language::JavaScript)),
        ("jsx", Some(Language::JavaScript)),
        ("ts", Some(Language::TypeScript)),
        ("mts", Some(Language::TypeScript)),
        ("cts", Some(Language::TypeScript)),
        ("tsx", Some(Language::Tsx)),
        ("go", Some(Language::Go)),
        ("md", Some(Language::Markdown)),
        ("markdown", Some(Language::Markdown)),
        ("sh", Some(Language::Bash)),
        ("bash", Some(Language::Bash)),
        ("c", Some(Language::C)),
        ("h", Some(Language::C)),
        ("css", Some(Language::Css)),
        ("html", Some(Language::Html)),
        ("htm", Some(Language::Html)),
        ("json", Some(Language::Json)),
        ("jsonc", Some(Language::Json)),
        ("toml", Some(Language::Toml)),
        ("yaml", Some(Language::Yaml)),
        ("yml", Some(Language::Yaml)),
        ("txt", None),
        ("RS", None),
    ] {
        assert_eq!(Language::from_extension(extension), want, "{extension}");
    }
}

#[test]
fn file_names_and_shebangs_choose_the_grammar_when_the_extension_does_not() {
    use std::path::Path;

    for (path, first_line, want) in [
        ("dir/Cargo.lock", &b""[..], Some(Language::Toml)),
        (".bashrc", b"", Some(Language::Bash)),
        ("PKGBUILD", b"", Some(Language::Bash)),
        (".clang-format", b"", Some(Language::Yaml)),
        (".eslintrc", b"", Some(Language::Json)),
        ("script", b"#!/bin/sh", Some(Language::Bash)),
        ("script", b"#!/usr/bin/env bash", Some(Language::Bash)),
        (
            "script",
            b"#!/usr/bin/env -S python3.12 -u",
            Some(Language::Python),
        ),
        (
            "script",
            b"#!/usr/local/bin/python3",
            Some(Language::Python),
        ),
        (
            "script",
            b"#! /usr/bin/env node",
            Some(Language::JavaScript),
        ),
        ("script.rs", b"#!/bin/sh", Some(Language::Rust)),
        ("script", b"#!/usr/bin/env perl", None),
        ("script", b"echo hi", None),
        ("notes.txt", b"", None),
    ] {
        assert_eq!(
            Language::detect(Path::new(path), || first_line.to_vec()),
            want,
            "{path} {first_line:?}"
        );
    }
}

#[test]
fn filetype_names_choose_the_grammar() {
    for (name, want) in [
        ("rust", Some(Language::Rust)),
        ("sh", Some(Language::Bash)),
        ("bash", Some(Language::Bash)),
        ("typescriptreact", Some(Language::Tsx)),
        ("javascriptreact", Some(Language::JavaScript)),
        ("yaml", Some(Language::Yaml)),
        ("py", Some(Language::Python)),
        ("text", None),
    ] {
        assert_eq!(Language::from_name(name), want, "{name}");
    }
    for language in [
        Language::Rust,
        Language::Python,
        Language::JavaScript,
        Language::TypeScript,
        Language::Tsx,
        Language::Go,
        Language::Markdown,
        Language::Bash,
        Language::C,
        Language::Css,
        Language::Html,
        Language::Json,
        Language::Toml,
        Language::Yaml,
    ] {
        assert_eq!(Language::from_name(language.name()), Some(language));
    }
}
