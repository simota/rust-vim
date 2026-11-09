use rust_vim::fileio::{Encoding, decode_configured, encode};
use rv_engine::FileIoOptions;
fn forced(bytes: &[u8], encoding: Encoding) -> rust_vim::fileio::Decoded {
    decode_configured(
        bytes,
        FileIoOptions {
            encoding: Some(encoding.clone()),
            ..Default::default()
        },
    )
}
#[test]
fn forced_codecs_replace_one_invalid_byte_and_keep_the_next_unit() {
    for (encoding, input, text) in [
        (Encoding::Utf8, b"A\xffB\n".as_slice(), "A?B"),
        (Encoding::Utf8, b"A\xe3\x81", "A??"),
        (Encoding::Cp932, b"A\xc0\x80B\n", "Aﾀ?B"),
        (Encoding::EucJp, b"A\xe3\x81", "A?\u{81}"),
        (Encoding::Latin1, b"A\xffB\n", "AÿB"),
    ] {
        let value = forced(input, encoding.clone());
        assert_eq!(value.text, text.into());
        assert_eq!(value.options.encoding, encoding);
        assert_eq!(value.roundtrip_warning, encoding != Encoding::Latin1);
    }
}
#[test]
fn only_forced_utf8_strips_the_utf8_bom() {
    let bytes = b"\xef\xbb\xbfA\n";
    let utf8 = forced(bytes, Encoding::Utf8);
    assert_eq!(utf8.text, "A".into());
    assert!(utf8.options.bom);
    let latin = forced(bytes, Encoding::Latin1);
    assert_eq!(latin.text, "ï»¿A".into());
    assert!(!latin.options.bom);
    assert_eq!(encode(&latin.text, latin.options).unwrap(), bytes);
}
#[test]
fn complete_native_utf8_sequences_keep_original_bytes() {
    for bytes in [
        b"\xc0\x80".as_slice(),
        b"\xe0\x80\x80",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xf8\x88\x80\x80\x80",
        b"\xfc\x84\x80\x80\x80\x80",
    ] {
        let value = forced(bytes, Encoding::Utf8);
        assert_eq!(value.text.to_bytes(), bytes);
        assert!(!value.roundtrip_warning);
        assert_eq!(encode(&value.text, value.options).unwrap(), bytes);
    }
}

#[test]
fn incomplete_iconv_suffixes_do_not_create_a_line_or_a_replacement() {
    for (encoding, input, expected, eol) in [
        (Encoding::Cp932, b"\x81".as_slice(), b"".as_slice(), true),
        (Encoding::Cp932, b"A\x81", b"A", false),
        (Encoding::EucJp, b"\xa0", b"", true),
        (Encoding::EucJp, b"\x8f\xa2", b"", true),
        (Encoding::EucJp, b"\x8f\xa1", b"?", false),
        (Encoding::EucJp, b"A\xe3", b"A", false),
    ] {
        let decoded = forced(input, encoding.clone());
        assert_eq!(decoded.text.to_bytes(), expected, "{encoding:?} {input:?}");
        assert_eq!(decoded.options.endofline, eol, "{encoding:?} {input:?}");
        assert!(decoded.roundtrip_warning);
    }
}

#[test]
fn a_conversion_to_empty_keeps_physical_metadata_and_saves_zero_bytes() {
    use rv_engine::{Editor, Effect, Event};
    let source = std::env::temp_dir().join(format!("rust-vim-forced-empty-{}", std::process::id()));
    std::fs::write(&source, [0x81]).unwrap();
    let overrides = FileIoOptions {
        encoding: Some(Encoding::Cp932),
        ..Default::default()
    };
    let (loaded, empty) =
        rust_vim::fileio::load_file_configured_state(&source, overrides.clone()).unwrap();
    assert!(empty);
    assert_eq!(loaded.meta.as_ref().unwrap().len, 1);
    assert!(loaded.options.endofline);
    let mut e = Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    let [Effect::LoadFile { request, .. }] = &e.open_file(source.clone())[..] else {
        panic!()
    };
    e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded),
        empty_buffer: empty,
    });
    assert!(e.buffer().is_empty_buffer());
    let effects = e.execute_ex("write!");
    let [
        Effect::SaveFile {
            snapshot, options, ..
        },
    ] = &effects[..]
    else {
        panic!("{effects:?}")
    };
    assert!(snapshot.is_empty_buffer());
    assert!(
        encode(snapshot.byte_text(), options.format.clone())
            .unwrap()
            .is_empty()
    );
    let mut e = Editor::with_text("base".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    let effects = e.execute_ex(&format!("read ++enc=cp932 {}", source.display()));
    let [Effect::LoadFileConfigured { request, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    let (loaded, empty) =
        rust_vim::fileio::load_file_configured_state(&source, overrides.clone()).unwrap();
    e.handle(Event::FileLoadedConfigured {
        request: *request,
        result: Ok(loaded),
        empty_buffer: empty,
    });
    assert_eq!(e.buffer().text(), "base");
    assert_eq!(std::fs::read(&source).unwrap(), [0x81]);
    std::fs::remove_file(source).unwrap();
}

#[test]
fn shell_output_that_decodes_to_no_lines_is_not_one_empty_line() {
    for (encoding, script) in [
        (Encoding::Utf8, "printf '\\357\\273\\277'"),
        (Encoding::Cp932, "printf '\\201'"),
    ] {
        let buffer = rv_core::Buffer::new("base".into());
        let snapshot = buffer.snapshot();
        let options = rv_engine::ShellIoOptions {
            file_options: FileIoOptions {
                encoding: Some(encoding.clone()),
                ..Default::default()
            },
            ..Default::default()
        };
        let result = rust_vim::shell::run_shell_io_snapshot_configured(
            rust_vim::fileio::ExpansionShell::from(std::path::Path::new("/bin/sh")),
            std::ffi::OsStr::new(""),
            std::ffi::OsStr::new(script),
            rust_vim::shell::FilterInput {
                snapshot: &snapshot,
                lines: 0..1,
                options: Default::default(),
            },
            std::path::Path::new("/tmp"),
            rust_vim::fileio::ShellIoConfig {
                mode: rv_engine::ShellIoMode::Read,
                options: &options,
            },
        )
        .unwrap();
        assert!(result.output.is_none(), "{encoding:?}");
    }
}
