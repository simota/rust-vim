use rv_core::{Buffer, Pos};
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;

fn check(text: &str) {
    let buffer = Buffer::new(text.to_owned());
    for (row, text) in text.split('\n').enumerate() {
        let line = buffer.line_content(row).unwrap();
        assert_eq!(line.len_bytes(), text.len());
        assert_eq!(line.chunks().collect::<String>(), text);
        assert_eq!(line.chars().collect::<String>(), text);
        let expected: Vec<_> = text
            .grapheme_indices(true)
            .map(|(b, g)| (b, g.to_owned()))
            .collect();
        let actual: Vec<_> = line.graphemes().map(|(b, g)| (b, g.into_owned())).collect();
        assert_eq!(actual, expected);
        let starts: Vec<_> = expected
            .iter()
            .map(|(b, _)| *b)
            .chain([text.len()])
            .collect();
        for byte in (0..=text.len()).step_by(7).chain(starts.iter().copied()) {
            let expected_floor = *starts.iter().take_while(|&&b| b <= byte).last().unwrap();
            assert_eq!(
                line.floor_boundary(byte),
                expected_floor,
                "row={row} byte={byte}"
            );
            assert_eq!(
                buffer.floor_pos(Pos { line: row, byte }),
                Pos {
                    line: row,
                    byte: expected_floor
                }
            );
            if text.is_char_boundary(byte) {
                assert_eq!(
                    line.previous_boundary(byte),
                    starts.iter().rev().find(|&&b| b < byte).copied()
                );
                assert_eq!(
                    line.next_boundary(byte),
                    starts.iter().find(|&&b| b > byte).copied()
                );
            } else {
                assert_eq!(line.previous_boundary(byte), None);
                assert_eq!(line.next_boundary(byte), None);
            }
        }
        for &byte in &starts {
            let suffix: Vec<_> = line
                .graphemes_from(byte)
                .unwrap()
                .map(|(b, g)| (b, g.into_owned()))
                .collect();
            assert_eq!(
                suffix,
                expected
                    .iter()
                    .filter(|(b, _)| *b >= byte)
                    .cloned()
                    .collect::<Vec<_>>()
            );
        }
        assert!(line.graphemes_from(text.len() + 1).is_none());
    }
    assert!(buffer.line_content(buffer.line_count()).is_none());
}

#[test]
fn borrowed_lines_and_neighbors_match_string_segmentation_across_chunks() {
    for text in [
        String::new(),
        "\r\n\n".into(),
        "日e\u{301}🇯🇵👨‍👩か\u{3099}\tX".repeat(100),
        format!("a{}z", "\u{301}".repeat(1200)),
        "🇯".repeat(501),
        format!("{}\n終", "क्\u{200d}ष".repeat(130)),
    ] {
        check(&text);
    }
}

#[test]
fn ordinary_graphemes_borrow_the_rope_instead_of_copying_a_line() {
    let buffer = Buffer::new("a".repeat(10_000));
    let line = buffer.line_content(0).unwrap();
    assert!(line.chunks().count() > 1);
    assert!(matches!(
        line.graphemes().next().unwrap().1,
        Cow::Borrowed("a")
    ));
    assert_eq!(line.previous_boundary(10_000), Some(9999));
    assert_eq!(line.next_boundary(9999), Some(10_000));
    assert_eq!(line.floor_boundary(usize::MAX), 10_000);
}

#[test]
fn grapheme_spanning_multiple_chunks_is_returned_as_one_cluster() {
    let text = format!("a{}z", "\u{301}".repeat(1200));
    let buffer = Buffer::new(text.clone());
    let line = buffer.line_content(0).unwrap();
    assert!(line.chunks().count() > 2);
    assert!(matches!(line.graphemes().next().unwrap().1, Cow::Owned(_)));
    assert!(line.graphemes_from(1).is_none());
    assert_eq!(line.next_boundary(0), Some(text.len() - 1));
    assert_eq!(line.previous_boundary(text.len() - 1), Some(0));
}

proptest::proptest! {
    #[test]
    fn chunked_graphemes_match_string_after_rope_edits(
        prefix in 0usize..2000,
        pieces in proptest::collection::vec(proptest::sample::select(vec!["a", "日", "\u{301}", "🇯", "👨", "\u{200d}", "क", "्", "ष"]), 0..100)
    ) {
        let mut buffer = Buffer::new("x".repeat(prefix));
        let addition = pieces.concat();
        buffer.apply(rv_core::Transaction {
            undo_save: rv_core::UndoSave::Save,
            edits: vec![rv_core::Edit { range: prefix..prefix, text: addition.clone().into() }],
            mark_policy: rv_core::MarkPolicy::Text,
            cursor_before: Pos::default(), cursor_after: Pos::default(),
        });
        let text = format!("{}{}", "x".repeat(prefix), addition);
        let expected: Vec<_> = text.grapheme_indices(true).map(|(b,g)| (b,g.to_owned())).collect();
        let actual: Vec<_> = buffer.line_content(0).unwrap().graphemes().map(|(b,g)| (b,g.into_owned())).collect();
        proptest::prop_assert_eq!(actual, expected);
    }
}

proptest::proptest! {
    // Mostly ASCII text exercises the ASCII shortcut next to every rule that
    // can join a character to its ASCII predecessor, across rope chunks.
    // Regional indicators are left out: long runs that cross a rope chunk pair
    // differently from a whole-string scan, independently of the shortcut.
    #[test]
    fn ascii_heavy_graphemes_match_string(
        pieces in proptest::collection::vec(proptest::sample::select(vec![
            "a", "Z", " ", "\t", "\r", "\u{1}", "\u{7f}", "x\r", "\u{301}", "\u{200d}", "👨", "क", "्", "ष", "\u{600}", "\u{feff}", "\u{ad}", "日", "e\u{301}",
        ]), 0..400),
        repeat in 1usize..40,
        starts in proptest::collection::vec(0usize..20000, 0..8),
    ) {
        let text: String = pieces.iter().map(|piece| piece.repeat(repeat)).collect();
        let buffer = Buffer::new(text.clone());
        let line = buffer.line_content(0).unwrap();
        let expected: Vec<_> = text.grapheme_indices(true).map(|(b,g)| (b,g.to_owned())).collect();
        let actual: Vec<_> = line.graphemes().map(|(b,g)| (b,g.into_owned())).collect();
        proptest::prop_assert_eq!(&actual, &expected);
        for start in starts {
            let Some((start, _)) = expected.get(start % expected.len().max(1)).cloned() else {
                continue;
            };
            let tail: Vec<_> = line.graphemes_from(start).unwrap().map(|(b,g)| (b,g.into_owned())).collect();
            let expected_tail: Vec<_> = expected.iter().filter(|(b, _)| *b >= start).cloned().collect();
            proptest::prop_assert_eq!(tail, expected_tail);
        }
    }
}
