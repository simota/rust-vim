use rv_core::{Buffer, Pos};
use unicode_segmentation::UnicodeSegmentation;

#[test]
fn byte_character_and_line_positions_are_exact() {
    let buffer = Buffer::new("日a\n本".into());
    assert_eq!(buffer.byte_to_char(3), Some(1));
    assert_eq!(buffer.char_to_byte(3), Some(5));
    assert_eq!(buffer.byte_to_char(1), None);
    assert_eq!(buffer.byte_to_pos(4), Some(Pos { line: 0, byte: 4 }));
    assert_eq!(buffer.byte_to_pos(5), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(buffer.pos_to_byte(Pos { line: 0, byte: 5 }), None);
    assert_eq!(buffer.pos_to_byte(Pos { line: 1, byte: 3 }), Some(8));
    assert_eq!(buffer.byte_to_pos(9), None);
    assert_eq!(buffer.char_to_byte(5), None);
}

#[test]
fn grapheme_conversion_keeps_combining_flags_and_zwj_whole() {
    let text = "e\u{301}🇯🇵👨‍👩か\u{3099}";
    let buffer = Buffer::new(text.into());
    let mut starts: Vec<_> = text.grapheme_indices(true).map(|(i, _)| i).collect();
    starts.push(text.len());
    for (index, byte) in starts.into_iter().enumerate() {
        let pos = Pos { line: 0, byte };
        assert_eq!(buffer.grapheme_to_pos(0, index), Some(pos));
        assert_eq!(buffer.pos_to_grapheme(pos), Some(index));
        assert_eq!(buffer.floor_pos(pos), pos);
    }
    assert_eq!(buffer.pos_to_grapheme(Pos { line: 0, byte: 1 }), None);
    assert_eq!(buffer.floor_pos(Pos { line: 0, byte: 2 }), Pos::default());
}

#[test]
fn lf_only_lines_empty_lines_and_end_of_buffer() {
    let buffer = Buffer::new("\r\n\n".into());
    assert_eq!(buffer.grapheme_to_pos(0, 1), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(buffer.grapheme_to_pos(1, 0), Some(Pos { line: 1, byte: 0 }));
    assert_eq!(buffer.grapheme_to_pos(2, 0), Some(Pos { line: 2, byte: 0 }));
    assert_eq!(buffer.grapheme_to_pos(2, 1), None);
    assert_eq!(
        buffer.floor_pos(Pos {
            line: 99,
            byte: usize::MAX
        }),
        Pos { line: 2, byte: 0 }
    );
    assert_eq!(Buffer::default().byte_to_pos(0), Some(Pos::default()));
}

proptest::proptest! {
    #[test]
    fn position_roundtrips_match_string_indices(text in ".{0,200}") {
        let buffer = Buffer::new(text.clone());
        for (index, byte) in text.char_indices().map(|(i,_)| i).chain(std::iter::once(text.len())).enumerate() {
            proptest::prop_assert_eq!(buffer.byte_to_char(byte), Some(index));
            proptest::prop_assert_eq!(buffer.char_to_byte(index), Some(byte));
            let pos = buffer.byte_to_pos(byte).unwrap();
            proptest::prop_assert_eq!(buffer.pos_to_byte(pos), Some(byte));
        }
        for (line, text) in text.split('\n').enumerate() {
            // Native joins marks to C1 controls. A normal character of the same
            // UTF-8 width lets the independent segmenter retain byte columns.
            let expected: String = text.chars().map(|c| if ('\u{80}'..='\u{9f}').contains(&c) { '¡' } else { c }).collect();
            proptest::prop_assert_eq!(expected.len(), text.len());
            for (index, byte) in expected.grapheme_indices(true).map(|(i,_)| i).chain(std::iter::once(text.len())).enumerate() {
                let pos = Pos { line, byte };
                proptest::prop_assert_eq!(buffer.grapheme_to_pos(line, index), Some(pos));
                proptest::prop_assert_eq!(buffer.pos_to_grapheme(pos), Some(index));
            }
        }
    }
}

#[test]
fn native_c1_composing_boundary_keeps_scalar_and_grapheme_positions_distinct() {
    let buffer = Buffer::new("\u{80}\u{c81}X".into());
    assert_eq!(buffer.byte_to_char(2), Some(1));
    assert_eq!(buffer.char_to_byte(1), Some(2));
    assert_eq!(buffer.grapheme_to_pos(0, 1), Some(Pos { line: 0, byte: 5 }));
    assert_eq!(buffer.pos_to_grapheme(Pos { line: 0, byte: 2 }), None);
    assert_eq!(buffer.floor_pos(Pos { line: 0, byte: 2 }), Pos::default());
    assert_eq!(buffer.pos_to_grapheme(Pos { line: 0, byte: 5 }), Some(1));
}
