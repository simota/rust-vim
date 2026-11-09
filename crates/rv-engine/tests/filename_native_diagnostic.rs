use rv_engine::Editor;
#[test]
fn unmatched_groups_keep_the_original_diagnostic_and_native_display_separately() {
    let e = Editor::with_text("body".into());
    for (pattern, expected) in [
        (r"\(", r"E54: Unmatched \("),
        (r"\%(", r"E53: Unmatched \%("),
        (r"\v(", "E54: Unmatched ("),
        (r"\v%(", "E53: Unmatched %("),
    ] {
        let result = e
            .substitute_filename_with_diagnostic(b"source", pattern, "X", false)
            .unwrap();
        assert_eq!(result.value, b"source");
        assert!(
            result
                .diagnostic
                .unwrap()
                .starts_with("括弧が閉じられていません")
        );
        assert_eq!(
            result.native_diagnostic.as_deref(),
            Some(expected),
            "{pattern}"
        );
    }
}
