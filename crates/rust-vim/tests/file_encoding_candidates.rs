use rust_vim::fileio::{Encoding, decode_configured};
use rv_engine::{BadCharBehavior, FileIoOptions};

fn options(encodings: Vec<Encoding>) -> FileIoOptions {
    FileIoOptions {
        encodings: Some(encodings.into_boxed_slice()),
        ..FileIoOptions::default()
    }
}

#[test]
fn candidate_order_controls_the_selected_encoding() {
    let decoded = decode_configured(
        "café\n".as_bytes(),
        options(vec![Encoding::Latin1, Encoding::Utf8]),
    );
    assert_eq!(decoded.options.encoding, Encoding::Latin1);
    assert_eq!(decoded.text.as_str(), "cafÃ©");
}

#[test]
fn exhausted_candidates_use_internal_encoding_and_the_requested_bad_policy() {
    for (bad, expected) in [
        (None, b"A?B".as_slice()),
        (Some(BadCharBehavior::Keep), b"A\xffB"),
        (Some(BadCharBehavior::Drop), b"AB"),
        (Some(BadCharBehavior::Replace(b'X')), b"AXB"),
    ] {
        let mut options = options(vec![Encoding::Utf8]);
        options.bad_char = bad;
        let decoded = decode_configured(b"A\xffB\n", options);
        assert_eq!(decoded.options.encoding, Encoding::Internal);
        assert_eq!(decoded.text.to_bytes(), expected);
    }
}

#[test]
fn an_empty_candidate_selects_internal_without_trying_later_candidates() {
    let decoded = decode_configured(
        b"\x82\xa0\n",
        options(vec![Encoding::Internal, Encoding::Cp932]),
    );
    assert_eq!(decoded.options.encoding, Encoding::Internal);
    assert_eq!(decoded.text.as_str(), "??");
}

#[test]
fn bom_candidate_uses_the_detected_codec_and_failed_candidates_restore_original_bytes() {
    let candidates = vec![
        Encoding::Named("not-a-codec".into()),
        Encoding::Named("ucs-bom".into()),
        Encoding::Latin1,
    ];
    let decoded = decode_configured(b"\xff\xfeA\0\n\0", options(candidates.clone()));
    assert_eq!(decoded.options.encoding, Encoding::Named("utf-16le".into()));
    assert!(decoded.options.bom);
    assert_eq!(decoded.text.as_str(), "A");
    let decoded = decode_configured(b"\xff\xfeA\0B", options(candidates));
    assert_eq!(decoded.options.encoding, Encoding::Latin1);
    assert!(!decoded.options.bom);
    assert_eq!(decoded.text.to_bytes(), "ÿþA\0B".as_bytes());
}

#[test]
fn bad_policy_does_not_short_circuit_later_candidates() {
    for bad in [
        BadCharBehavior::Keep,
        BadCharBehavior::Drop,
        BadCharBehavior::Replace(b'X'),
    ] {
        let mut options = options(vec![Encoding::Utf8, Encoding::Latin1]);
        options.bad_char = Some(bad);
        let decoded = decode_configured(b"\xef\xbb\xbfA\xffB\n", options);
        assert_eq!(decoded.options.encoding, Encoding::Latin1);
        assert!(!decoded.options.bom);
        assert_eq!(decoded.text.as_str(), "ï»¿AÿB");
    }
}

#[test]
fn explicit_encoding_and_binary_keep_their_priority() {
    let mut explicit = options(vec![Encoding::Latin1]);
    explicit.encoding = Some(Encoding::Utf8);
    assert_eq!(
        decode_configured("café".as_bytes(), explicit).text.as_str(),
        "café"
    );
    let mut binary = options(vec![Encoding::Latin1]);
    binary.binary = Some(true);
    let decoded = decode_configured(b"\xff\n", binary);
    assert_eq!(decoded.options.encoding, Encoding::Internal);
    assert_eq!(decoded.text.to_bytes(), b"\xff");
}

#[test]
fn automatic_reads_that_produce_no_lines_keep_default_endofline() {
    let dir = tempfile::tempdir().unwrap();
    for source in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\xff\xfe\0\0",
        b"\0\0\xfe\xff",
        b"\xff",
        b"\xef\xbb\xbf\xff",
    ] {
        let path = dir.path().join("body");
        std::fs::write(&path, source).unwrap();
        let mut options = options(vec![Encoding::Named("ucs-bom".into()), Encoding::Utf8]);
        options.bad_char = Some(BadCharBehavior::Drop);
        let (loaded, empty) = rust_vim::fileio::load_file_configured_state(&path, options).unwrap();
        assert!(empty && loaded.text.is_empty(), "{source:?}");
        assert!(loaded.options.endofline, "{source:?}");
        assert_eq!(std::fs::read(path).unwrap(), source);
    }
}
