use rust_vim::fileio::{FileFormat, encode, load_file};

#[test]
fn real_file_load_retains_format_metadata_and_final_newline() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("dos.txt");
    std::fs::write(&path, b"abc\r\ndef\r\n").unwrap();
    let loaded = load_file(&path).unwrap();
    assert_eq!(loaded.text, "abc\ndef".into());
    assert_eq!(loaded.options.format, FileFormat::Dos);
    assert!(loaded.options.endofline);
    assert_eq!(loaded.meta.unwrap().len, 10);
    assert_eq!(
        encode(&loaded.text, loaded.options).unwrap(),
        b"abc\r\ndef\r\n"
    );
}

#[test]
fn nonexistent_file_is_new_but_directory_is_an_error() {
    let directory = tempfile::tempdir().unwrap();
    let loaded = load_file(&directory.path().join("new")).unwrap();
    assert_eq!(loaded.text, "".into());
    assert!(loaded.meta.is_none());
    assert!(load_file(directory.path()).is_err());
}

#[test]
fn empty_file_keeps_default_endofline_for_later_insertions() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("empty");
    std::fs::write(&path, b"").unwrap();
    let decoded = rust_vim::fileio::load_file(&path).unwrap();
    assert_eq!(decoded.text, "".into());
    assert!(decoded.options.endofline);
    assert_eq!(
        rust_vim::fileio::encode("X", decoded.options).unwrap(),
        b"X\n"
    );
}

#[test]
fn encode_keeps_loaded_byte_origins_through_format_conversion() {
    let text = rv_core::ByteText::from_bytes(b"A\x80\nB\xc2\x80");
    let options = rv_core::FileOptions {
        format: FileFormat::Dos,
        ..Default::default()
    };
    assert_eq!(
        encode(&text, options.clone()).unwrap(),
        b"A\x80\r\nB\xc2\x80\r\n"
    );
    assert_eq!(
        encode(text.clone(), options).unwrap(),
        b"A\x80\r\nB\xc2\x80\r\n"
    );
    assert_eq!(text.to_bytes(), b"A\x80\nB\xc2\x80");
}

#[test]
fn bom_only_file_is_an_empty_buffer_and_save_keeps_only_the_header() {
    use rv_engine::{Editor, Effect, Event, FileCommand};
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bom-only");
    std::fs::write(&path, b"\xef\xbb\xbf").unwrap();
    let loaded = load_file(&path).unwrap();
    assert!(loaded.options.bom);
    assert!(loaded.options.endofline);
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file(path.clone())[0] else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded),
    });
    assert!(editor.buffer().is_empty_buffer());
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: None,
            force: false,
            quit: false,
        })
        .unwrap();
    let [
        Effect::SaveFile {
            snapshot, options, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    rust_vim::fileio::save_file(&path, snapshot, options).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), b"\xef\xbb\xbf");
}
