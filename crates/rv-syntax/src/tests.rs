use super::*;
use rv_core::Buffer;
use tree_sitter::Point;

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
    let edit = InputEdit {
        start_byte: at,
        old_end_byte: at + 3,
        new_end_byte: at + replacement.len(),
        start_position: Point::new(1, 16),
        old_end_position: Point::new(1, 19),
        new_end_position: Point::new(1, 16 + replacement.len()),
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
