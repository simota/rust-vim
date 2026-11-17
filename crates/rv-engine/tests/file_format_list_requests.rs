use rv_engine::{Editor, Effect, FileFormat, FileIoOptions, OptionValue};
use std::ffi::OsStr;

#[test]
fn a_custom_format_list_is_owned_by_the_load_request() {
    let mut editor = Editor::default();
    editor
        .set_option("ffs", OptionValue::Str("mac,unix".into()))
        .unwrap();
    let effects = editor.open_file("body".into());
    let [Effect::LoadFileConfigured { options, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    assert_ne!(*options, FileIoOptions::default());
    let policy = options.formats.unwrap();
    assert_eq!(policy.first(), FileFormat::Mac);
    assert!(policy.allows(FileFormat::Mac) && policy.allows(FileFormat::Unix));
    assert!(!policy.allows(FileFormat::Dos));
    let captured = options.clone();
    editor
        .set_option("ffs", OptionValue::Str("dos".into()))
        .unwrap();
    assert_eq!(*options, captured);
    assert_eq!(options.formats.unwrap().first(), FileFormat::Mac);
}

#[test]
fn a_direct_filter_also_owns_the_custom_format_policy() {
    let mut editor = Editor::with_text("base".into());
    editor
        .set_option("ffs", OptionValue::Str("mac".into()))
        .unwrap();
    let effects = editor.execute_filter_os(OsStr::new("cat"), 0..1).unwrap();
    let [Effect::PrepareFilter { filter, .. }] = &effects[..] else {
        panic!("{effects:?}")
    };
    let Effect::RunFilter { shell_io, .. } = filter.as_ref() else {
        panic!("{filter:?}")
    };
    assert_ne!(shell_io.file_options, FileIoOptions::default());
    assert_eq!(
        shell_io.file_options.formats.unwrap().first(),
        FileFormat::Mac
    );
}

#[test]
fn enew_uses_the_first_format_without_changing_the_global_fileformat() {
    let mut editor = Editor::default();
    editor
        .set_option("ffs", OptionValue::Str("mac,unix".into()))
        .unwrap();
    editor.execute_empty_file(true).unwrap();
    assert_eq!(editor.file_options().format, FileFormat::Mac);
    assert_eq!(editor.option("ff"), Some(&OptionValue::Str("mac".into())));
    assert_eq!(
        editor.global_option("ff"),
        Some(&OptionValue::Str("unix".into()))
    );
}

#[test]
fn an_empty_list_uses_local_format_for_reads_and_global_format_for_new_files() {
    use rv_engine::{FileCommand, OptionTarget};
    for read in [false, true] {
        let mut editor = Editor::with_text("base".into());
        editor
            .set_option("ffs", OptionValue::Str("".into()))
            .unwrap();
        editor
            .set_option_with_target("ff", OptionValue::Str("mac".into()), OptionTarget::Local)
            .unwrap();
        editor
            .set_option_with_target("ff", OptionValue::Str("dos".into()), OptionTarget::Global)
            .unwrap();
        let command = if read {
            FileCommand::Read {
                path: Some("body".into()),
                after: 1,
            }
        } else {
            FileCommand::Edit {
                path: Some("body".into()),
                force: true,
            }
        };
        let effects = editor.execute_file_command(command).unwrap();
        let [Effect::LoadFileConfigured { options, .. }] = &effects[..] else {
            panic!("{effects:?}")
        };
        let expected = if read {
            FileFormat::Mac
        } else {
            FileFormat::Dos
        };
        assert_eq!(options.formats.unwrap().first(), expected);
        assert!(options.formats.unwrap().is_fixed());
        assert_eq!(options.read_default_format(), expected);
    }
}

#[test]
fn the_default_formats_fold_to_the_existing_load_request() {
    let mut editor = Editor::default();
    editor
        .set_option("ffs", OptionValue::Str("unix,unix,dos,".into()))
        .unwrap();
    assert!(matches!(
        editor.open_file("body".into()).as_slice(),
        [Effect::LoadFile { .. }]
    ));
}

#[test]
fn default_metadata_keeps_its_format_in_binary_and_explicit_format_wins() {
    use rv_engine::FileFormats;
    let mut options = FileIoOptions {
        formats: Some(FileFormats::Mac),
        ..Default::default()
    };
    assert_eq!(options.read_default_format(), FileFormat::Mac);
    options.default_binary = true;
    assert_eq!(options.read_default_format(), FileFormat::Mac);
    options.format = Some(FileFormat::Dos);
    assert_eq!(options.read_default_format(), FileFormat::Dos);
}
