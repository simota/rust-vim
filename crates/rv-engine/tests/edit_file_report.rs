use rv_core::{FileFormat, FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand};
fn edit(loaded: Loaded) -> Editor {
    edit_width(loaded, "current", 80)
}
fn edit_width(loaded: Loaded, path: &str, cols: u16) -> Editor {
    let mut editor = Editor::with_text("old".into());
    editor.handle(Event::Resize { cols, rows: 24 });
    let effects = editor
        .execute_file_command(FileCommand::Edit {
            path: Some(path.into()),
            force: true,
        })
        .unwrap();
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded),
    });
    editor
}
fn loaded(text: &str, bytes: u64) -> Loaded {
    Loaded {
        text: text.into(),
        readonly: false,
        options: FileOptions::default(),
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: bytes,
            modified: None,
        }),
    }
}
#[test]
fn a_successful_edit_reports_filename_lines_and_source_bytes_at_the_text_cursor() {
    let editor = edit(loaded("abcdef\nlast", 12));
    assert_eq!(editor.message(), Some("\"current\" 2L, 12B"));
    assert!(editor.message_keeps_text_cursor());
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn a_dos_edit_counts_encoded_source_bytes_instead_of_normalized_text() {
    let mut input = loaded("abcdef\nlast", 14);
    input.options.format = FileFormat::Dos;
    assert_eq!(edit(input).message(), Some("\"current\" [dos] 2L, 14B"));
}
#[test]
fn a_nonempty_edit_reports_an_incomplete_last_line() {
    let mut input = loaded("abcdef\nlast", 11);
    input.options.endofline = false;
    assert_eq!(edit(input).message(), Some("\"current\" [noeol] 2L, 11B"));
}
#[test]
fn an_empty_file_reports_zero_lines() {
    assert_eq!(edit(loaded("", 0)).message(), Some("\"current\" 0L, 0B"));
}
#[test]
fn a_readonly_edit_reports_access_without_losing_the_local_option() {
    let mut input = loaded("abc", 4);
    input.readonly = true;
    let editor = edit(input);
    assert!(editor.readonly());
    assert_eq!(editor.message(), Some("\"current\" [readonly] 1L, 4B"));
}
#[test]
fn a_roundtrip_diagnostic_has_priority_over_the_normal_file_report() {
    let mut input = loaded("abc", 4);
    input.roundtrip_warning = true;
    assert!(edit(input).message().unwrap().contains("往復変換"));
}

#[test]
fn a_missing_edit_target_uses_the_default_short_new_file_label() {
    let mut input = loaded("", 0);
    input.meta = None;
    assert_eq!(edit(input).message(), Some("\"current\" [New]"));
}

#[test]
fn a_geometry_redraw_clears_the_unkept_edit_report_without_changing_text() {
    let mut editor = edit(loaded("abcdef\nlast", 12));
    editor.handle(Event::Resize { cols: 40, rows: 24 });
    assert!(editor.message().is_none());
    assert_eq!(editor.buffer().text(), "abcdef\nlast");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn a_narrow_edit_report_keeps_the_filename_tail_and_source_counts() {
    let editor = edit_width(loaded("abcdef\nlast", 12), &"a".repeat(70), 40);
    assert_eq!(
        editor.message(),
        Some("<aaaaaaaaaaaaaaaaaaaaaaaaaaaaa\" 2L, 12B")
    );
}

#[test]
fn a_later_data_message_with_identical_text_is_not_classified_as_file_io() {
    for text_cursor in [true, false] {
        let mut editor = edit(loaded("abcdef\nlast", 12));
        let report = editor.message().unwrap().to_owned();
        if text_cursor {
            editor.report_text_cursor_message(report.clone());
        } else {
            editor.report_message(report.clone());
        }
        assert_eq!(editor.message(), Some(report.as_str()));
        assert!(!editor.edit_file_report_visible());
    }
}
