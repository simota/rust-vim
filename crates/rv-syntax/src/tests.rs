use super::*;
use rv_core::Buffer;

const SOURCE: &str = "fn kept() {}\nfn replaced() { old(); }\nfn tail() {}\n";

#[test]
fn edits_reuse_an_unchanged_subtree() {
    let mut syntax = SyntaxParser::rust().unwrap();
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

    let mut fresh = SyntaxParser::rust().unwrap();
    assert!(fresh.reparse(&edited, None, || false));
    assert_eq!(
        changed_node.to_sexp(),
        fresh.state.as_ref().unwrap().tree.root_node().to_sexp()
    );
}

#[test]
fn a_replacement_with_an_unrelated_baseline_is_parsed_from_scratch() {
    let mut syntax = SyntaxParser::rust().unwrap();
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

    let mut syntax = SyntaxParser::rust().unwrap();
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
    let mut incremental = SyntaxParser::rust().unwrap();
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

    let mut full = SyntaxParser::rust().unwrap();
    assert!(full.reparse(&after, None, || false));
    let tree = |parser: &SyntaxParser| {
        let root = parser.state.as_ref().unwrap().tree.root_node();
        assert!(!root.has_error());
        (root.to_sexp(), root.end_position())
    };
    assert_eq!(tree(&incremental), tree(&full));
}
