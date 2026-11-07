use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

#[test]
fn virtual_final_newline_is_explicit_and_captures_include_it() {
    for text in ["", "a", "日本", "a\nb"] {
        let snapshot = Buffer::new(text.into()).snapshot();
        let regex = Regex::compile(r"\(\n\)", CompileOptions::default()).unwrap();
        assert!(regex.may_match_newline());
        assert!(regex.find(&snapshot, text.len(), None).unwrap().is_none());
        let found = regex
            .find_in_buffer(&snapshot, text.len(), None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, text.len()..text.len() + 1);
        assert!(found.capture(&snapshot, 0).is_none());
        for group in [0, 1] {
            assert_eq!(
                found
                    .capture_in_buffer(&snapshot, group)
                    .unwrap()
                    .to_bytes(),
                b"\n"
            );
        }
        assert!(found.capture_in_buffer(&snapshot, 2).is_none());
    }
}

#[test]
fn capture_spanning_real_text_and_virtual_newline_preserves_both() {
    let snapshot = Buffer::new("a\n日".into()).snapshot();
    let regex = Regex::compile(r"\(\_.*\)", CompileOptions::default()).unwrap();
    let found = regex.find_in_buffer(&snapshot, 0, None).unwrap().unwrap();
    assert_eq!(
        found.capture_in_buffer(&snapshot, 1).unwrap().to_bytes(),
        "a\n日\n".as_bytes()
    );
    assert!(
        !Regex::compile("a", CompileOptions::default())
            .unwrap()
            .may_match_newline()
    );
}
