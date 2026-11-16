use rv_core::{ByteText, NativeCodepoint};

#[test]
fn native_character_domain_includes_non_scalars_but_stops_at_31_bits() {
    for value in [
        0, 0x7f, 0xff, 0xd800, 0xdfff, 0x10ffff, 0x110000, 0x200000, 0x7fffffff,
    ] {
        let character = NativeCodepoint::new(value).unwrap();
        assert_eq!(character.value(), value);
        assert_eq!(character.as_char(), char::from_u32(value));
    }
    for value in [0x80000000, u32::MAX] {
        assert!(NativeCodepoint::new(value).is_none());
        assert!(ByteText::from_native_codepoint(value).is_none());
    }
}

#[test]
fn native_encoding_preserves_the_values_observed_in_normal_insert_and_replace() {
    for (value, bytes) in [
        (0xff, b"\xc3\xbf".as_slice()),
        (0x2f, b"/"),
        (0xd800, b"\xed\xa0\x80"),
        (0x110000, b"\xf4\x90\x80\x80"),
        (0x200000, b"\xf8\x88\x80\x80\x80"),
        (0x7fffffff, b"\xfd\xbf\xbf\xbf\xbf\xbf"),
    ] {
        let character = NativeCodepoint::new(value).unwrap();
        assert_eq!(character.len_utf8(), bytes.len());
        assert_eq!(ByteText::from(character).to_bytes(), bytes);
        assert_eq!(
            ByteText::from_native_codepoint(value).unwrap().to_bytes(),
            bytes
        );
    }
    for character in ['\0', '\t', 'ÿ', '日', '🦀', '\u{10ffff}'] {
        let native = NativeCodepoint::from(character);
        assert_eq!(native.as_char(), Some(character));
        assert_eq!(ByteText::from(native).as_str(), character.to_string());
    }
}
