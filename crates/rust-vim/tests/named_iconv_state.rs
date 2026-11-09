use rust_vim::fileio::encode_output;
use rv_core::{Encoding, FileOptions};

#[test]
fn named_stateful_encoder_keeps_the_checking_pass_shift_state() {
    for (name, expected) in [
        ("iso-2022-jp", b"F|K\\".as_slice()),
        ("utf-7", b"GXlZy".as_slice()),
    ] {
        let options = FileOptions {
            encoding: Encoding::Named(name.into()),
            endofline: false,
            ..Default::default()
        };
        assert_eq!(
            encode_output("日本", options, false).unwrap(),
            expected,
            "{name}"
        );
    }
}
