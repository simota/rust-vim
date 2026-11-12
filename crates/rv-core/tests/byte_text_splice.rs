use rv_core::ByteText;
#[test]
fn splicing_moves_raw_positions_and_keeps_literal_proxy_characters_distinct() {
    let mut text = ByteText::from_bytes(b"a\xff");
    text.push('ÿ');
    text.push_bytes(b"\x80Z");
    text.replace_range(0..1, &ByteText::from("日"));
    assert_eq!(
        text.to_bytes(),
        ["日".as_bytes(), b"\xff", "ÿ".as_bytes(), b"\x80Z"].concat()
    );
    text.replace_range(3..5, &ByteText::from(""));
    assert_eq!(text.to_bytes(), ["日ÿ".as_bytes(), b"\x80Z"].concat());
    text.truncate(5);
    assert_eq!(text.to_bytes(), "日ÿ".as_bytes());
    text.insert_text(3, &ByteText::from_bytes(b"\xfe"));
    assert_eq!(
        text.to_bytes(),
        ["日".as_bytes(), b"\xfe", "ÿ".as_bytes()].concat()
    );
}
