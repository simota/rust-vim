use rv_core::{LspCompletionItem, LspMessage, LspRequest, LspTextEdit, Pos};
use rv_engine::{Editor, Effect, Event, Key};
use std::path::Path;

#[test]
fn hover_is_bound_to_the_request_and_current_document_version() {
    let mut editor = Editor::with_text("name".into());
    editor = editor.with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    let opened = editor.open_file("/tmp/test source.rs".into());
    let [Effect::LoadFile { request, .. }] = opened.as_slice() else {
        panic!("{opened:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "name".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor.enable_lsp();
    let effects = editor.execute_ex("lsphover");
    let (request, uri, version) = effects
        .iter()
        .find_map(|effect| {
            let Effect::Lsp(LspRequest::Hover {
                request, document, ..
            }) = effect
            else {
                return None;
            };
            Some((*request, document.uri.clone(), document.snapshot.version()))
        })
        .expect("hover effect");
    assert_eq!(uri, "file:///tmp/test%20source.rs");

    editor.handle(Event::Key(Key::Char('x')));
    editor.handle(Event::Lsp(LspMessage::Hover {
        request,
        uri,
        version,
        text: Some("stale response".into()),
        range: None,
    }));
    assert_ne!(editor.presentation_message(), Some("stale response"));
    assert_eq!(editor.buffer().text(), "ame");
}

#[test]
fn filenames_are_encoded_as_file_uris_without_dropping_native_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let path = Path::new(std::ffi::OsStr::from_bytes(b"/work/a #\xff.rs"));
    assert_eq!(
        rv_core::file_uri(path).as_deref(),
        Some("file:///work/a%20%23%FF.rs")
    );
    assert!(rv_core::file_uri(Path::new("relative")).is_none());
}

#[test]
fn document_outline_requests_symbols_without_moving_the_cursor() {
    let mut editor = loaded_editor("/work/outline.rs", "fn main() {}");
    keys(&mut editor, ":lspsy\t");
    assert_eq!(editor.command_line(), Some("lspsymbols"));
    keys(&mut editor, "\x1b");
    let effects = editor.execute_ex("lspsymbols");
    let (request, query) = symbols_request(&effects);
    assert!(matches!(query, rv_core::LspSymbolQuery::Document(document)
        if document.uri == "file:///work/outline.rs"));
    assert_eq!(editor.cursor(), (0, 0));
    assert_eq!(editor.window_areas().len(), 1);
    let hit = symbol("file:///work/outline.rs", "main", 3);
    let alias = symbol("file:///work/outline.rs", "entry", 3);
    editor.handle(Event::Lsp(LspMessage::Symbols {
        request,
        result: Ok(vec![hit.clone(), alias, hit]),
    }));
    assert_eq!(editor.quickfix_len(), 2);
    assert!(editor.buffer().text().contains("[function] parent / main"));
    assert!(editor.buffer().text().contains("[function] parent / entry"));
    keys(&mut editor, "\r");
    assert_eq!(editor.cursor(), (0, 3));
}

fn symbols_request(effects: &[Effect]) -> (u64, &rv_core::LspSymbolQuery) {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::Symbols { request, query }) => Some((*request, query)),
            _ => None,
        })
        .expect("symbol request")
}

fn symbol(uri: &str, name: &str, character: u32) -> rv_core::LspSymbol {
    rv_core::LspSymbol {
        location: rv_core::LspLocation {
            uri: uri.into(),
            line: 0,
            character,
            utf16: true,
        },
        name: name.into(),
        container: Some("parent".into()),
        kind: "function",
    }
}

#[test]
fn a_workspace_query_from_an_unnamed_buffer_filters_then_loads_the_selected_file() {
    let mut editor =
        Editor::with_text(String::new()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor.enable_lsp();
    assert!(editor.execute_ex("lspworkspace").is_empty());
    assert_eq!(editor.message(), Some("E471: Argument required"));
    let effects = editor.execute_ex("lspworkspace target name");
    let (request, query) = symbols_request(&effects);
    assert!(matches!(query, rv_core::LspSymbolQuery::Workspace(text) if text == "target name"));
    let effects = editor.handle(Event::Lsp(LspMessage::Symbols {
        request,
        result: Ok(vec![
            symbol("file:///work/other.rs", "target_first", 0),
            symbol("file:///work/with%20space.rs", "target_second", 3),
            symbol("untitled:target", "target_virtual", 0),
        ]),
    }));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::LoadFile { .. }))
    );
    assert_eq!(editor.quickfix_len(), 2);
    editor.execute_ex("Cfilter /target_second/");
    assert_eq!(editor.quickfix_len(), 1);
    let effects = editor.execute_ex("cc");
    let [Effect::LoadFile { request, path }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(path, Path::new("/work/with space.rs"));
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "猫😀target_second".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(editor.cursor(), (0, 7));
    editor.execute_ex("colder");
    assert_eq!(editor.quickfix_len(), 2);
}

#[test]
fn stale_empty_and_cancelled_symbol_searches_do_not_replace_quickfix() {
    let mut editor = loaded_editor("/work/outline.rs", "fn main() {}");
    let first = symbols_request(&editor.execute_ex("lspsymbols")).0;
    let second = symbols_request(&editor.execute_ex("lspworkspace main")).0;
    let hit = symbol("file:///work/outline.rs", "main", 3);
    editor.handle(Event::Lsp(LspMessage::Symbols {
        request: first,
        result: Ok(vec![hit.clone()]),
    }));
    assert_eq!(editor.quickfix_len(), 0);
    editor.handle(Event::Lsp(LspMessage::Symbols {
        request: second,
        result: Ok(vec![hit.clone()]),
    }));
    assert_eq!(editor.quickfix_len(), 1);
    editor.execute_ex("cclose");
    for result in [
        Ok(Vec::new()),
        Err("server does not support document symbols".into()),
    ] {
        let request = symbols_request(&editor.execute_ex("lspsymbols")).0;
        editor.handle(Event::Lsp(LspMessage::Symbols { request, result }));
        assert_eq!(editor.quickfix_len(), 1);
        assert_eq!(editor.window_areas().len(), 1);
    }
    let request = symbols_request(&editor.execute_ex("lspsymbols")).0;
    editor.handle(Event::Key(Key::Control('c')));
    editor.handle(Event::Lsp(LspMessage::Symbols {
        request,
        result: Ok(vec![hit.clone()]),
    }));
    assert_eq!(editor.window_areas().len(), 1);
    let request = symbols_request(&editor.execute_ex("lspsymbols")).0;
    keys(&mut editor, "x");
    editor.handle(Event::Lsp(LspMessage::Symbols {
        request,
        result: Ok(vec![hit]),
    }));
    assert_eq!(editor.window_areas().len(), 1);
    assert_eq!(editor.quickfix_len(), 1);
}

#[test]
fn formatting_requests_leave_text_unchanged_until_the_reply() {
    let mut editor = loaded_editor("/work/format.rs", "fn main( ) {}");
    let effects = editor.execute_ex("lspformat");
    let (request, uri, version) = formatting_request(&effects, None, 8, false);
    assert_eq!(editor.buffer().text(), "fn main( ) {}");
    assert!(!editor.is_modified());
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![
            format_edit(0, 12, 13, "}\r\n"),
            format_edit(0, 8, 9, ""),
        ]),
    }));
    assert_eq!(editor.buffer().text(), "fn main() {}");
    assert!(editor.is_modified());
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "fn main( ) {}");
    assert!(!editor.is_modified());
    editor.handle(Event::Key(Key::Control('r')));
    assert_eq!(editor.buffer().text(), "fn main() {}");
}

fn rename_request(editor: &mut Editor) -> u64 {
    editor
        .execute_ex("lsprename updated")
        .into_iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::Rename {
                request, new_name, ..
            }) => {
                assert_eq!(new_name, "updated");
                Some(request)
            }
            _ => None,
        })
        .expect("rename request")
}

fn rename_target(uri: &str, start: u32, end: u32) -> rv_core::LspDocumentEdits {
    let point = |character| rv_core::LspPoint { line: 0, character };
    rv_core::LspDocumentEdits {
        uri: uri.into(),
        version: None,
        edits: vec![rv_core::LspEncodedEdit {
            range: point(start)..point(end),
            text: "updated".into(),
        }],
    }
}

fn reply_to_rename(
    editor: &mut Editor,
    request: u64,
    documents: Vec<rv_core::LspDocumentEdits>,
) -> Vec<Effect> {
    editor.handle(Event::Lsp(LspMessage::WorkspaceEdit {
        request,
        result: Ok(rv_core::LspWorkspaceEdit {
            documents,
            utf16: true,
        }),
        followup: rv_core::LspEditFollowup::None,
    }))
}

fn read_rename_target(editor: &mut Editor, request: rv_engine::RequestId) {
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(rv_core::Loaded {
            text: "😀old".into(),
            options: Default::default(),
            readonly: false,
            meta: Some(rv_core::FileMeta {
                len: 8,
                modified: None,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}

#[test]
fn rename_keeps_an_unopened_file_in_a_modified_buffer_and_allows_undo() {
    let mut editor = loaded_editor("/work/main.rs", "old");
    let request = rename_request(&mut editor);
    let effects = reply_to_rename(
        &mut editor,
        request,
        vec![
            rename_target("file:///work/main.rs", 0, 3),
            rename_target("file:///work/space%20here.rs", 2, 5),
        ],
    );
    let [Effect::LoadFile { request, path }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert_eq!(path, Path::new("/work/space here.rs"));
    assert_eq!(editor.buffer().text(), "old");
    read_rename_target(&mut editor, *request);
    assert_eq!(editor.buffer().text(), "updated");
    editor.execute_ex("set hidden");
    assert!(editor.execute_ex("bnext").is_empty());
    assert_eq!(editor.buffer().text(), "😀updated");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "😀old");
    editor.execute_ex("bprevious");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "old");
}

#[test]
fn rename_with_an_invalid_utf16_position_leaves_every_buffer_intact() {
    let mut editor = loaded_editor("/work/main.rs", "old");
    let request = rename_request(&mut editor);
    let effects = reply_to_rename(
        &mut editor,
        request,
        vec![
            rename_target("file:///work/main.rs", 0, 3),
            rename_target("file:///work/other.rs", 1, 5),
        ],
    );
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    read_rename_target(&mut editor, *request);
    assert_eq!(editor.buffer().text(), "old");
    assert!(editor.message().unwrap().contains("編集範囲が無効"));
}

#[test]
fn ranged_code_actions_show_disabled_entries_and_apply_only_a_selected_current_action() {
    let mut editor = loaded_editor("/work/file.rs", "old\nsecond\nthird");
    let effects = editor.execute_ex("1,2lspactions");
    let (request, range) = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::CodeActions { request, range, .. }) => Some((*request, range)),
            _ => None,
        })
        .expect("code action request");
    assert_eq!(range.start, Pos { line: 0, byte: 0 });
    assert_eq!(range.end, Pos { line: 1, byte: 6 });
    editor.handle(Event::Lsp(LspMessage::CodeActions {
        request,
        result: Ok(vec![
            rv_core::LspCodeAction {
                title: "Preferred repair".into(),
                kind: Some("quickfix".into()),
                preferred: true,
                disabled: None,
            },
            rv_core::LspCodeAction {
                title: "Another repair".into(),
                kind: None,
                preferred: false,
                disabled: Some("Dependency required".into()),
            },
        ]),
    }));
    let output = editor
        .history_output()
        .expect("code action list")
        .raw_lines();
    assert!(
        output
            .iter()
            .any(|line| line.contains("* [quickfix] Preferred repair"))
    );
    assert!(
        output
            .iter()
            .any(|line| line.contains("Dependency required"))
    );
    keys(&mut editor, "\r");
    assert!(editor.execute_ex("lspaction 2").is_empty());
    assert!(editor.message().unwrap().contains("Dependency required"));
    let effects = editor.execute_ex("lspaction 1");
    let [
        Effect::Lsp(LspRequest::SelectCodeAction {
            request, index: 0, ..
        }),
    ] = effects.as_slice()
    else {
        panic!("{effects:?}");
    };
    keys(&mut editor, "x");
    reply_to_rename(
        &mut editor,
        *request,
        vec![rename_target("file:///work/file.rs", 0, 3)],
    );
    assert_eq!(editor.buffer().text(), "ld\nsecond\nthird");
}

fn formatting_request(
    effects: &[Effect],
    scope: Option<std::ops::Range<Pos>>,
    width: u32,
    spaces: bool,
) -> (u64, String, u64) {
    effects
        .iter()
        .find_map(|effect| {
            let Effect::Lsp(LspRequest::Format {
                document,
                request,
                range,
                tab_size,
                insert_spaces,
            }) = effect
            else {
                return None;
            };
            assert_eq!(range, &scope);
            assert_eq!(*tab_size, width);
            assert_eq!(*insert_spaces, spaces);
            Some((*request, document.uri.clone(), document.snapshot.version()))
        })
        .expect("format request")
}

fn format_edit(line: usize, from: usize, to: usize, text: &str) -> LspTextEdit {
    LspTextEdit {
        range: Pos { line, byte: from }..Pos { line, byte: to },
        text: text.into(),
    }
}

#[test]
fn range_formatting_sends_local_options_and_rejects_edits_outside_the_selection() {
    let mut editor = loaded_editor("/work/format.rs", "unformatted\n😀  selected\nunformatted");
    editor.execute_ex("setlocal shiftwidth=3 expandtab");
    let scope = Pos { line: 1, byte: 0 }..Pos { line: 1, byte: 14 };
    let (request, uri, version) = formatting_request(
        &editor.execute_ex("2lspformat"),
        Some(scope.clone()),
        3,
        true,
    );
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![format_edit(1, 4, 6, " "), format_edit(2, 0, 2, "X")]),
    }));
    assert_eq!(editor.message(), Some("LSP: 無効な整形編集を受信しました"));
    assert_eq!(
        editor.buffer().text(),
        "unformatted\n😀  selected\nunformatted"
    );
    assert!(!editor.is_modified());
    let (request, uri, version) = formatting_request(
        &editor.execute_ex("2lspformat"),
        Some(scope.clone()),
        3,
        true,
    );
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![format_edit(2, 0, 0, "X")]),
    }));
    assert_eq!(
        editor.buffer().text(),
        "unformatted\n😀  selected\nunformatted"
    );
    assert!(!editor.is_modified());
    let (request, uri, version) =
        formatting_request(&editor.execute_ex("2lspformat"), Some(scope), 3, true);
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![format_edit(1, 4, 6, " ")]),
    }));
    assert_eq!(
        editor.buffer().text(),
        "unformatted\n😀 selected\nunformatted"
    );
}

#[test]
fn checking_a_nonmodifiable_buffer_reports_changes_without_affecting_undo() {
    let mut editor = loaded_editor("/work/format.rs", "bad");
    editor.execute_ex("setlocal nomodifiable");
    let effects = editor.execute_ex("lspformat");
    assert!(effects.is_empty());
    assert!(editor.message().unwrap().starts_with("E21:"));
    let version_before = editor.buffer().version();
    for (text, message) in [
        ("good", "LSP: 整形が必要です"),
        ("bad", "LSP: 整形済みです"),
    ] {
        let (request, uri, version) =
            formatting_request(&editor.execute_ex("lspformatcheck"), None, 8, false);
        editor.handle(Event::Lsp(LspMessage::Format {
            request,
            uri,
            version,
            result: Ok(vec![format_edit(0, 0, 3, text)]),
        }));
        assert_eq!(editor.message(), Some(message));
        assert_eq!(editor.buffer().text(), "bad");
        assert_eq!(editor.buffer().version(), version_before);
        assert!(!editor.is_modified());
    }
}

#[test]
fn overlapping_format_edits_are_rejected_but_ordered_insertions_at_one_position_work() {
    let mut editor = loaded_editor("/work/format.rs", "abc");
    let (request, uri, version) =
        formatting_request(&editor.execute_ex("lspformat"), None, 8, false);
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![format_edit(0, 0, 2, "X"), format_edit(0, 1, 3, "Y")]),
    }));
    assert!(!editor.is_modified());
    assert_eq!(editor.buffer().text(), "abc");

    let (request, uri, version) =
        formatting_request(&editor.execute_ex("lspformat"), None, 8, false);
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![
            format_edit(0, 1, 1, "X"),
            format_edit(0, 1, 1, "Y"),
            format_edit(0, 1, 2, "Z"),
        ]),
    }));
    assert_eq!(editor.buffer().text(), "aXYZc");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abc");
}

#[test]
fn formatting_replies_cannot_overwrite_edits_or_resume_after_interrupt() {
    let mut editor = loaded_editor("/work/format.rs", "abc");
    let (request, uri, version) =
        formatting_request(&editor.execute_ex("lspformat"), None, 8, false);
    keys(&mut editor, "x");
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![format_edit(0, 1, 2, "X")]),
    }));
    assert_eq!(editor.buffer().text(), "bc");
    let (request, uri, version) =
        formatting_request(&editor.execute_ex("lspformat"), None, 8, false);
    editor.handle(Event::Key(Key::Control('c')));
    editor.handle(Event::Lsp(LspMessage::Format {
        request,
        uri,
        version,
        result: Ok(vec![format_edit(0, 0, 1, "Y")]),
    }));
    assert_eq!(editor.buffer().text(), "bc");
}

fn loaded_editor(path: &str, text: &str) -> Editor {
    let mut editor = Editor::with_text(String::new());
    editor = editor.with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    let opened = editor.open_file(path.into());
    let [Effect::LoadFile { request, .. }] = opened.as_slice() else {
        panic!("{opened:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: text.into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor.enable_lsp();
    editor
}

fn tracked_version(effects: &[Effect]) -> Option<u64> {
    effects.iter().find_map(|effect| match effect {
        Effect::Lsp(LspRequest::Track(document)) => Some(document.snapshot.version()),
        _ => None,
    })
}

fn request_completion(editor: &mut Editor, expected: Pos) -> (u64, String, u64) {
    keys(editor, "\x18");
    completion_request(editor.handle(Event::Key(Key::Char('\x0f'))), expected)
}

fn completion_request(effects: Vec<Effect>, expected: Pos) -> (u64, String, u64) {
    effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::Completion {
                request,
                document,
                position,
            }) => {
                assert_eq!(position, expected);
                Some((request, document.uri, document.snapshot.version()))
            }
            _ => None,
        })
        .expect("completion request")
}

fn complete(
    editor: &mut Editor,
    (request, uri, version): (u64, String, u64),
    result: Result<Vec<LspCompletionItem>, String>,
) {
    editor.handle(Event::Lsp(LspMessage::Completion {
        request,
        uri,
        version,
        result,
    }));
}

#[test]
fn completion_edits_and_imports_are_committed_and_undone_together() {
    let source = "// 日本\n    path::;\nend\n";
    let mut editor = loaded_editor("/work/main.rs", source);
    keys(&mut editor, "2G$iit");
    let start = Pos { line: 1, byte: 10 };
    let cursor = Pos { line: 1, byte: 12 };
    let item = LspCompletionItem {
        label: "iter".into(),
        text: "iter()\r\n        .walk()".into(),
        range: Some(start..cursor),
        additional_edits: vec![
            LspTextEdit {
                range: Pos::default()..Pos::default(),
                text: "use helpers;\n".into(),
            },
            LspTextEdit {
                range: Pos { line: 2, byte: 0 }..Pos { line: 2, byte: 0 },
                text: "// next\n".into(),
            },
        ],
    };
    let mut invalid = item.clone();
    invalid.label = "overlapping".into();
    invalid.additional_edits.push(LspTextEdit {
        range: start..start,
        text: "wrong".into(),
    });
    let request = request_completion(&mut editor, cursor);
    complete(&mut editor, request, Ok(vec![invalid, item.clone()]));
    let menu = editor
        .insert_completion_menu()
        .expect("one usable candidate");
    assert_eq!(menu.start, start);
    assert_eq!(menu.items, ["iter"]);
    keys(&mut editor, "\x05");
    assert!(editor.insert_completion_menu().is_none());
    assert_eq!(editor.buffer().text(), "// 日本\n    path::it;\nend\n");

    let request = request_completion(&mut editor, cursor);
    complete(&mut editor, request, Ok(vec![item]));
    keys(&mut editor, "\x19");
    let completed = "use helpers;\n// 日本\n    path::iter()\n        .walk();\n// next\nend\n";
    assert_eq!(editor.buffer().text(), completed);
    assert_eq!(editor.cursor(), (3, 15));
    keys(&mut editor, "\x1bu");
    assert_eq!(editor.buffer().text(), source);
    keys(&mut editor, "\x12");
    assert_eq!(editor.buffer().text(), completed);
}

#[test]
fn completion_ignores_replies_after_cursor_moves_and_repeats_the_selected_text() {
    let mut editor = loaded_editor("/work/main.rs", "😀 foo\nnext\n");
    keys(&mut editor, "A");
    let pos = Pos { line: 0, byte: 8 };
    let moved = request_completion(&mut editor, pos);
    editor.handle(Event::Key(Key::Left));
    editor.handle(Event::Key(Key::Right));
    let older = request_completion(&mut editor, pos);
    let current = request_completion(&mut editor, pos);
    let item = LspCompletionItem {
        label: "foomatic".into(),
        text: "foomatic".into(),
        range: None,
        additional_edits: Vec::new(),
    };
    complete(&mut editor, moved, Ok(vec![item.clone()]));
    complete(&mut editor, older, Err("obsolete".into()));
    assert!(editor.insert_completion_menu().is_none());
    assert_ne!(editor.presentation_message(), Some("LSP: obsolete"));
    complete(&mut editor, current, Ok(vec![item.clone()]));
    keys(&mut editor, "\x19\x1b");
    assert_eq!(editor.buffer().text(), "😀 foomatic\nnext\n");

    keys(&mut editor, "jA foo");
    let request = request_completion(&mut editor, Pos { line: 1, byte: 8 });
    complete(&mut editor, request, Ok(vec![item]));
    keys(&mut editor, "\x19\x1bgg.");
    assert_eq!(
        editor.buffer().text(),
        "😀 foomatic foomatic\nnext foomatic\n"
    );
}

#[test]
fn cancelling_a_pending_completion_does_not_copy_text_from_below() {
    let mut editor = loaded_editor("/work/main.rs", "fo\nabcde\n");
    keys(&mut editor, "A");
    let request = request_completion(&mut editor, Pos { line: 0, byte: 2 });
    keys(&mut editor, "\x05");
    complete(
        &mut editor,
        request,
        Ok(vec![LspCompletionItem {
            label: "foo".into(),
            text: "foo".into(),
            range: None,
            additional_edits: Vec::new(),
        }]),
    );
    assert!(editor.insert_completion_menu().is_none());
    assert_eq!(editor.buffer().text(), "fo\nabcde\n");
}

#[test]
fn editing_the_prefix_refreshes_completion_through_an_empty_result() {
    let mut editor = loaded_editor("/work/main.rs", "😀 f\n");
    keys(&mut editor, "A");
    let initial = request_completion(&mut editor, Pos { line: 0, byte: 6 });
    let candidate = |label: &str| LspCompletionItem {
        label: label.into(),
        text: label.into(),
        range: None,
        additional_edits: Vec::new(),
    };
    complete(
        &mut editor,
        initial,
        Ok(vec![candidate("file"), candidate("format")]),
    );
    editor.handle(Event::Key(Key::Down));
    assert_eq!(editor.insert_completion_menu().unwrap().selected, Some(1));
    let older = completion_request(
        editor.handle(Event::Key(Key::Char('o'))),
        Pos { line: 0, byte: 7 },
    );
    let latest = completion_request(
        editor.handle(Event::Key(Key::Char('x'))),
        Pos { line: 0, byte: 8 },
    );
    assert_eq!(editor.buffer().text(), "😀 fox\n");
    complete(&mut editor, older, Ok(vec![candidate("obsolete")]));
    assert!(editor.insert_completion_menu().is_none());
    complete(&mut editor, latest, Ok(Vec::new()));
    assert!(editor.insert_completion_menu().is_none());

    let corrected = completion_request(
        editor.handle(Event::Key(Key::Backspace)),
        Pos { line: 0, byte: 7 },
    );
    complete(&mut editor, corrected, Ok(vec![candidate("format")]));
    assert_eq!(editor.insert_completion_menu().unwrap().items, ["format"]);
    keys(&mut editor, "\x19\x1b");
    assert_eq!(editor.buffer().text(), "😀 format\n");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "😀 f\n");
}

#[test]
fn repeating_a_multiline_completion_keeps_its_indentation() {
    let mut editor = loaded_editor("/work/main.rs", "    path::;\n    next::;\n");
    editor.execute_ex("set autoindent");
    keys(&mut editor, "$iit");
    let request = request_completion(&mut editor, Pos { line: 0, byte: 12 });
    complete(
        &mut editor,
        request,
        Ok(vec![LspCompletionItem {
            label: "iter".into(),
            text: "iter()\n  tail".into(),
            range: None,
            additional_edits: Vec::new(),
        }]),
    );
    keys(&mut editor, "\x19\x1bj$.");
    assert_eq!(
        editor.buffer().text(),
        "    path::iter()\n  tail;\n    next::iter()\n  tail;\n"
    );
}

fn diagnostic(line: usize, start: usize, end: usize, message: &str) -> rv_core::LspDiagnostic {
    rv_core::LspDiagnostic {
        range: rv_core::Pos { line, byte: start }..rv_core::Pos { line, byte: end },
        severity: rv_core::DiagnosticSeverity::Error,
        message: message.into(),
        source: None,
        earlier: None,
    }
}

#[test]
fn published_diagnostics_are_drawn_for_the_current_version() {
    let mut editor = loaded_editor(
        "/work/main.rs",
        "fn main() {\n    let x: u32 = \"日本\";\n}\n",
    );
    let version = tracked_version(&editor.refresh_lsp()).expect("tracked");
    editor.handle(Event::Lsp(LspMessage::Diagnostics {
        uri: "file:///work/main.rs".into(),
        version: Some(version),
        diagnostics: vec![diagnostic(1, 17, 25, "mismatched types")],
    }));
    assert_eq!(editor.current_diagnostics().len(), 1);
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    let spans = editor.diagnostic_spans(id, editor.buffer()).expect("spans");
    assert_eq!(
        (spans[0].start, spans[0].end),
        (
            rv_core::Pos { line: 1, byte: 17 },
            rv_core::Pos { line: 1, byte: 25 }
        )
    );
}

fn keys(editor: &mut Editor, input: &str) {
    for c in input.chars() {
        editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            '\x0f' => Key::Control('o'),
            c => Key::Char(c),
        }));
    }
}

const MAIN: &str = "/work/main.rs";
const MAIN_URI: &str = "file:///work/main.rs";
const SOURCE: &str =
    "mod util;\n\nfn main() {\n    let x: u32 = \"日本\";\n    util::helper();\n}\n";

fn publish(editor: &mut Editor, version: u64, diagnostics: Vec<rv_core::LspDiagnostic>) {
    editor.handle(Event::Lsp(LspMessage::Diagnostics {
        uri: MAIN_URI.into(),
        version: Some(version),
        diagnostics,
    }));
}

fn starts(editor: &Editor) -> Vec<(usize, usize)> {
    editor
        .current_diagnostics()
        .iter()
        .map(|diagnostic| (diagnostic.range.start.line, diagnostic.range.start.byte))
        .collect()
}

fn span_text(editor: &Editor) -> Vec<String> {
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    let text = editor.buffer().text();
    editor
        .diagnostic_spans(id, editor.buffer())
        .unwrap_or_default()
        .iter()
        .map(|span| {
            let at = |pos: rv_core::Pos| editor.buffer().pos_to_byte(pos).unwrap();
            text[at(span.start)..at(span.end)].to_owned()
        })
        .collect()
}

/// A loaded main.rs whose open document was sent, with the error published.
fn with_error() -> (Editor, u64) {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let version = tracked_version(&editor.refresh_lsp()).expect("tracked");
    publish(
        &mut editor,
        version,
        vec![diagnostic(
            3,
            17,
            25,
            "mismatched types\nexpected `u32`, found `&str`",
        )],
    );
    (editor, version)
}

#[test]
fn diagnostics_follow_inserted_lines_and_drop_on_edited_lines() {
    let (mut editor, _) = with_error();
    assert_eq!(span_text(&editor), ["\"日本\""]);
    keys(&mut editor, "ggO// one\r// two\x1b");
    editor.refresh_lsp();
    assert_eq!(starts(&editor), [(5, 17)]);
    assert_eq!(span_text(&editor), ["\"日本\""]);
    keys(&mut editor, "ggx");
    editor.refresh_lsp();
    assert_eq!(
        starts(&editor),
        [(5, 17)],
        "an edit on another line keeps it"
    );
    keys(&mut editor, "6G$x");
    editor.refresh_lsp();
    assert!(starts(&editor).is_empty(), "editing its line drops it");
    assert!(span_text(&editor).is_empty());
}

#[test]
fn a_late_publication_is_carried_from_its_version_or_ignored() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let opened = tracked_version(&editor.refresh_lsp()).expect("tracked");
    keys(&mut editor, "ggO// one\x1b");
    let edited = tracked_version(&editor.refresh_lsp()).expect("change sent");
    assert_ne!(opened, edited);
    publish(&mut editor, opened, vec![diagnostic(3, 17, 25, "late")]);
    assert_eq!(starts(&editor), [(4, 17)]);
    assert_eq!(span_text(&editor), ["\"日本\""]);
    // A version the editor never sent has no recorded path to the text.
    publish(
        &mut editor,
        edited + 100,
        vec![diagnostic(0, 0, 1, "unknown")],
    );
    assert_eq!(starts(&editor), [(4, 17)]);
}

#[test]
fn an_earlier_position_is_preferred_only_while_it_can_be_carried() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let opened = tracked_version(&editor.refresh_lsp()).expect("tracked");
    keys(&mut editor, "ggO// one\r// two\x1b");
    let edited = tracked_version(&editor.refresh_lsp()).expect("change sent");
    let resent = |range: std::ops::Range<rv_core::Pos>| rv_core::LspDiagnostic {
        earlier: Some((
            opened,
            rv_core::Pos { line: 3, byte: 17 }..rv_core::Pos { line: 3, byte: 25 },
        )),
        ..diagnostic(
            range.start.line,
            range.start.byte,
            range.end.byte,
            "re-sent",
        )
    };
    let clamped = rv_core::Pos { line: 3, byte: 0 }..rv_core::Pos { line: 3, byte: 0 };
    publish(&mut editor, edited, vec![resent(clamped.clone())]);
    assert_eq!(starts(&editor), [(5, 17)]);
    // Once the line itself was edited, the earlier copy cannot be carried and
    // this publication's own range is used.
    keys(&mut editor, "6G$x");
    let changed = tracked_version(&editor.refresh_lsp()).expect("change sent");
    publish(&mut editor, changed, vec![resent(clamped)]);
    assert_eq!(starts(&editor), [(3, 0)]);
}

#[test]
fn diagnostics_are_listed_and_stepped_through_with_wrapscan() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let version = tracked_version(&editor.refresh_lsp()).expect("tracked");
    publish(
        &mut editor,
        version,
        vec![
            diagnostic(3, 17, 25, "mismatched types\nexpected `u32`, found `&str`"),
            rv_core::LspDiagnostic {
                severity: rv_core::DiagnosticSeverity::Warning,
                source: Some("rustc".into()),
                ..diagnostic(0, 4, 8, "unused")
            },
        ],
    );
    editor.execute_ex("lspdiagnostics");
    assert_eq!(
        editor.history_output().expect("list").lines(),
        [
            "1:5 warning: unused [rustc]",
            "4:18 error: mismatched types",
            "    expected `u32`, found `&str`",
        ]
    );
    keys(&mut editor, "\r");
    keys(&mut editor, "gg");
    editor.execute_ex("lspdiagnext");
    assert_eq!(editor.cursor(), (0, 4));
    assert_eq!(
        editor.presentation_message(),
        Some("(1/2) warning: unused [rustc]")
    );
    editor.execute_ex("lspdiagnext");
    assert_eq!(editor.cursor(), (3, 17));
    assert_eq!(
        editor.presentation_message(),
        Some("(2/2) error: mismatched types expected `u32`, found `&str`")
    );
    editor.execute_ex("lspdiagnext");
    assert_eq!(editor.cursor(), (0, 4), "wraps with 'wrapscan'");
    editor.execute_ex("lspdiagprev");
    assert_eq!(editor.cursor(), (3, 17), "wraps backwards");
    editor.execute_ex("set nowrapscan");
    editor.execute_ex("lspdiagnext");
    assert_eq!(editor.cursor(), (3, 17));
    assert_eq!(editor.message(), Some("LSP: 次の診断はありません"));
}

#[test]
fn listing_without_diagnostics_or_server_reports_it() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.refresh_lsp();
    editor.execute_ex("lspdiagnostics");
    assert_eq!(editor.presentation_message(), Some("LSP: 診断はありません"));
    editor.execute_ex("lspdiagnext");
    assert_eq!(editor.message(), Some("LSP: 診断はありません"));
    let mut plain =
        Editor::with_text("x".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    plain.execute_ex("lspdefinition");
    assert_eq!(plain.message(), Some("LSPサーバが設定されていません"));
}

#[test]
fn lsp_quickfix_filters_and_jumps_across_loaded_files() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.execute_ex("set hidden");
    let main_version = tracked_version(&editor.refresh_lsp()).unwrap();
    publish(
        &mut editor,
        main_version,
        vec![
            diagnostic(3, 17, 25, "main issue"),
            rv_core::LspDiagnostic {
                severity: rv_core::DiagnosticSeverity::Hint,
                ..diagnostic(4, 4, 8, "main hint")
            },
        ],
    );
    let effects = editor.execute_ex("edit /work/util.rs");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "猫 bad".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let version = tracked_version(&editor.refresh_lsp()).unwrap();
    editor.handle(Event::Lsp(LspMessage::Diagnostics {
        uri: "file:///work/util.rs".into(),
        version: Some(version),
        diagnostics: vec![rv_core::LspDiagnostic {
            severity: rv_core::DiagnosticSeverity::Warning,
            source: Some("server".into()),
            ..diagnostic(0, 4, 7, "utility issue\nmore detail")
        }],
    }));
    editor.execute_ex("lspquickfix warning | copen");
    assert_eq!(editor.quickfix_len(), 2);
    assert_eq!(editor.window_areas().len(), 2);
    assert!(
        editor
            .buffer()
            .text()
            .contains("warning: utility issue more detail [server]")
    );
    keys(&mut editor, "\r");
    assert_eq!(editor.ex_filename('%'), Some(Path::new(MAIN)));
    assert_eq!(editor.cursor(), (3, 17));
    editor.execute_ex("cnext");
    assert_eq!(editor.ex_filename('%'), Some(Path::new("/work/util.rs")));
    assert_eq!(editor.cursor(), (0, 4));
    editor.execute_ex("lspquickfix!");
    assert_eq!(editor.quickfix_len(), 1);
    editor.execute_ex("colder");
    assert_eq!(editor.quickfix_len(), 2);
    assert_eq!(editor.quickfix_index(), 2);
}

#[test]
fn lsp_quickfix_append_keeps_build_results_and_selection() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let version = tracked_version(&editor.refresh_lsp()).unwrap();
    publish(
        &mut editor,
        version,
        vec![diagnostic(3, 17, 25, "live issue")],
    );
    let effects = editor.execute_ex("cgetfile build.log");
    let [Effect::ReadQuickfix { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    editor.handle(Event::QuickfixRead {
        request: *request,
        result: Ok(vec![rv_engine::quickfix::QuickfixEntry {
            filename: Some(MAIN.into()),
            lnum: 5,
            col: 5,
            text: "build issue".into(),
            valid: true,
            ..Default::default()
        }]),
    });
    editor.execute_ex("cc");
    editor.execute_ex("lspquickfixadd error");
    assert_eq!(editor.quickfix_len(), 2);
    assert_eq!(editor.quickfix_index(), 1);
    assert_eq!(editor.cursor(), (4, 4));
    editor.execute_ex("cnext");
    assert_eq!(editor.cursor(), (3, 17));
    assert!(editor.message().unwrap().contains("live issue"));
}

#[test]
fn lsp_quickfix_refresh_carries_lines_and_clears_resolved_diagnostics() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let version = tracked_version(&editor.refresh_lsp()).unwrap();
    publish(
        &mut editor,
        version,
        vec![diagnostic(3, 17, 25, "live issue")],
    );
    keys(&mut editor, "ggO// unsaved\x1b");
    editor.execute_ex("lspquickfix | cc");
    assert_eq!(editor.cursor(), (4, 17));
    editor.execute_ex("lspquickfix status");
    assert!(editor.message().unwrap().starts_with("E474:"));
    assert_eq!(editor.quickfix_len(), 1);
    keys(&mut editor, "dd");
    editor.execute_ex("lspquickfix | cwindow");
    assert_eq!(editor.quickfix_len(), 0);
    assert_eq!(editor.window_areas().len(), 1);
    editor.execute_ex("colder");
    assert_eq!(editor.quickfix_len(), 1);
}

#[test]
fn lsp_quickfix_keeps_both_ends_of_a_range_after_an_insertion() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let version = tracked_version(&editor.refresh_lsp()).unwrap();
    publish(
        &mut editor,
        version,
        vec![diagnostic(3, 17, 25, "live issue")],
    );
    editor.execute_ex("lspquickfix");
    keys(&mut editor, "ggO// inserted\x1b");
    let mut lines = Vec::new();
    editor.list_quickfix("", false, &mut lines).unwrap();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].display().contains(":5 col 18-26:"), "{lines:?}");
}

#[test]
fn lsp_quickfix_completes_commands_and_severity() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    keys(&mut editor, ":lspq\t");
    assert_eq!(editor.command_line(), Some("lspquickfix"));
    keys(&mut editor, "\x1b:lspquickfixadd! wa\t");
    assert_eq!(editor.command_line(), Some("lspquickfixadd! warning"));
}

fn definition_request(effects: &[Effect]) -> (u64, String, u64) {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::Definition {
                request, document, ..
            }) => Some((*request, document.uri.clone(), document.snapshot.version())),
            _ => None,
        })
        .expect("definition request")
}

#[test]
fn definition_bang_lists_all_file_candidates_and_preserves_quickfix_history() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.execute_ex("lspquickfix");
    let effects = editor.execute_ex("lspdefinition!");
    let (request, uri, version) = definition_request(&effects);
    let first = rv_core::LspLocation {
        uri: uri.clone(),
        line: 3,
        character: 14,
        utf16: false,
    };
    editor.handle(Event::Lsp(LspMessage::Definition {
        request,
        uri,
        version,
        locations: vec![
            first.clone(),
            first,
            rv_core::LspLocation {
                uri: "file:///work/alternate.rs".into(),
                line: 2,
                character: 0,
                utf16: false,
            },
            rv_core::LspLocation {
                uri: "untitled:virtual".into(),
                line: 0,
                character: 0,
                utf16: false,
            },
        ],
    }));
    assert_eq!(editor.quickfix_len(), 2);
    assert_eq!(editor.window_areas().len(), 2);
    keys(&mut editor, "\r");
    assert_eq!(editor.cursor(), (3, 14));
    editor.execute_ex("colder");
    assert_eq!(editor.quickfix_len(), 0);
    editor.execute_ex("cnewer");
    assert_eq!(editor.quickfix_len(), 2);
}

fn references_request(effects: &[Effect], include: bool) -> (u64, String, u64) {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::References {
                request,
                document,
                include_declaration,
                ..
            }) => {
                assert_eq!(*include_declaration, include);
                Some((*request, document.uri.clone(), document.snapshot.version()))
            }
            _ => None,
        })
        .expect("references request")
}

#[test]
fn references_navigate_to_utf16_columns_in_loaded_and_unloaded_files() {
    let mut editor = loaded_editor(MAIN, "😀 xx ref\n");
    editor.execute_ex("set hidden");
    keys(&mut editor, ":lspref\t");
    assert_eq!(editor.command_line(), Some("lspreferences"));
    keys(&mut editor, "\x1b");
    keys(&mut editor, "l");
    let (request, uri, version) = references_request(&editor.execute_ex("lspreferences"), false);
    let effects = editor.handle(Event::Lsp(LspMessage::References {
        request,
        uri: uri.clone(),
        version,
        result: Ok(vec![
            rv_core::LspLocation {
                uri,
                line: 0,
                character: 3,
                utf16: true,
            },
            rv_core::LspLocation {
                uri: "file:///work/other%20file.rs".into(),
                line: 0,
                character: 3,
                utf16: true,
            },
        ]),
    }));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::LoadFile { .. }))
    );
    assert_eq!(editor.quickfix_len(), 2);
    assert!(editor.buffer().text().contains("col 4 (UTF-16)"));
    editor.execute_ex("cclose");
    assert_eq!(editor.cursor(), (0, 4));
    editor.execute_ex("cafter");
    assert_eq!(editor.cursor(), (0, 5));
    let effects = editor.execute_ex("cnext");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "猫😀ref\n".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(
        editor.ex_filename('%'),
        Some(Path::new("/work/other file.rs"))
    );
    assert_eq!(editor.cursor(), (0, 7));
}

#[test]
fn reference_failures_and_empty_results_keep_the_previous_list() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    let version = tracked_version(&editor.refresh_lsp()).unwrap();
    publish(
        &mut editor,
        version,
        vec![diagnostic(3, 17, 25, "original")],
    );
    editor.execute_ex("lspquickfix");
    for (result, message) in [
        (
            Err("server does not support references".into()),
            "LSP: server does not support references",
        ),
        (Ok(vec![]), "LSP: ファイル内の位置が見つかりません"),
    ] {
        let (request, uri, version) =
            references_request(&editor.execute_ex("lspreferences!"), true);
        editor.handle(Event::Lsp(LspMessage::References {
            request,
            uri,
            version,
            result,
        }));
        assert_eq!(editor.message(), Some(message));
        assert_eq!(editor.quickfix_len(), 1);
        assert_eq!(editor.window_areas().len(), 1);
    }
}

#[test]
fn reference_replies_do_not_replace_quickfix_after_interrupt_edit_or_another_search() {
    for intervention in ["interrupt", "edit", "list", "cursor", "new request"] {
        let mut editor = loaded_editor(MAIN, SOURCE);
        let (request, uri, version) = references_request(&editor.execute_ex("lspref"), false);
        match intervention {
            "interrupt" => {
                editor.handle(Event::Key(Key::Control('c')));
            }
            "edit" => keys(&mut editor, "x"),
            "list" => {
                editor.execute_ex("lspquickfix");
            }
            "cursor" => keys(&mut editor, "j"),
            "new request" => {
                references_request(&editor.execute_ex("lspref!"), true);
            }
            _ => unreachable!(),
        }
        editor.handle(Event::Lsp(LspMessage::References {
            request,
            uri: uri.clone(),
            version,
            result: Ok(vec![rv_core::LspLocation {
                uri,
                line: 3,
                character: 17,
                utf16: false,
            }]),
        }));
        assert_eq!(editor.quickfix_len(), 0, "{intervention}");
        assert_eq!(editor.window_areas().len(), 1, "{intervention}");
    }
}

#[test]
fn a_same_file_definition_moves_the_cursor_and_records_a_jump() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.refresh_lsp();
    keys(&mut editor, "5G010l");
    let (request, uri, version) = definition_request(&editor.execute_ex("lspdefinition"));
    editor.handle(Event::Lsp(LspMessage::Definition {
        request,
        uri: uri.clone(),
        version,
        locations: vec![rv_core::LspLocation {
            uri,
            line: 3,
            character: 20,
            utf16: true,
        }],
    }));
    // `"日本"` starts at column 17; each kanji is one UTF-16 unit and 3 bytes.
    assert_eq!(editor.cursor(), (3, 24));
    keys(&mut editor, "\x0f");
    assert_eq!(editor.cursor(), (4, 10));
}

#[test]
fn another_file_definition_loads_it_and_ctrl_o_returns() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.execute_ex("set hidden");
    editor.refresh_lsp();
    keys(&mut editor, "5G010l");
    let (request, uri, version) = definition_request(&editor.execute_ex("lspdefinition"));
    let effects = editor.handle(Event::Lsp(LspMessage::Definition {
        request,
        uri,
        version,
        locations: vec![rv_core::LspLocation {
            uri: "file:///work/util.rs".into(),
            line: 1,
            character: 9,
            utf16: true,
        }],
    }));
    let [Effect::LoadFile { request, path, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(path, std::path::Path::new("/work/util.rs"));
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "// 日本\npub fn helper() {}\n".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(editor.buffer().text(), "// 日本\npub fn helper() {}\n");
    assert_eq!(editor.cursor(), (1, 9));
    // With 'hidden' both buffers stay loaded, so both stay open in the server.
    let effects = editor.refresh_lsp();
    assert!(
        effects
            .iter()
            .all(|effect| !matches!(effect, Effect::Lsp(LspRequest::Close { .. }))),
        "{effects:?}"
    );
    assert_eq!(effects.len(), 1, "util.rs is opened: {effects:?}");
    let effects = editor.handle(Event::Key(Key::Control('o')));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(editor.buffer().text(), SOURCE);
    assert_eq!(editor.cursor(), (4, 10));
}

#[test]
fn leaving_a_modified_buffer_for_a_definition_needs_hidden() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.refresh_lsp();
    keys(&mut editor, "ggx5G010l");
    let (request, uri, version) = definition_request(&editor.execute_ex("lspdefinition"));
    let effects = editor.handle(Event::Lsp(LspMessage::Definition {
        request,
        uri,
        version,
        locations: vec![rv_core::LspLocation {
            uri: "file:///work/util.rs".into(),
            line: 0,
            character: 0,
            utf16: false,
        }],
    }));
    assert!(effects.is_empty(), "{effects:?}");
    assert!(editor.message().unwrap().starts_with("E37: "));
    assert_eq!(editor.cursor(), (4, 10));
}

#[test]
fn a_definition_reply_for_an_older_text_is_ignored() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.refresh_lsp();
    let (request, uri, version) = definition_request(&editor.execute_ex("lspdefinition"));
    keys(&mut editor, "x");
    editor.refresh_lsp();
    let effects = editor.handle(Event::Lsp(LspMessage::Definition {
        request,
        uri: uri.clone(),
        version,
        locations: vec![rv_core::LspLocation {
            uri,
            line: 4,
            character: 0,
            utf16: false,
        }],
    }));
    assert!(effects.is_empty());
    assert_eq!(editor.cursor(), (0, 0));
}

#[test]
fn a_whole_buffer_save_reports_the_text_written() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.refresh_lsp();
    keys(&mut editor, "x");
    editor.refresh_lsp();
    // The continuation edits the buffer before the next refresh; the server
    // must still learn which text is on disk.
    let effects = editor.execute_ex("write | 1delete");
    let Some((request, snapshot)) = effects.iter().find_map(|effect| match effect {
        Effect::SaveFile {
            request, snapshot, ..
        } => Some((*request, snapshot.clone())),
        _ => None,
    }) else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileWriteInitialized { request });
    editor.handle(Event::FileSaved {
        request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: snapshot.len_bytes() as u64,
            },
        }),
    });
    assert_eq!(
        editor.buffer().text(),
        "\nfn main() {\n    let x: u32 = \"日本\";\n    util::helper();\n}\n"
    );
    let effects = editor.refresh_lsp();
    let written = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::Saved { uri, written }) if uri == MAIN_URI => {
                Some(written.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{effects:?}"));
    assert_eq!(written.version(), snapshot.version());
    assert!(written.shares_text(&snapshot));
    assert_ne!(written.version(), editor.buffer().version());
    assert!(editor.refresh_lsp().is_empty(), "reported once");
}

#[test]
fn abandoning_an_unmodified_buffer_closes_its_document() {
    let mut editor = loaded_editor(MAIN, SOURCE);
    editor.refresh_lsp();
    let effects = editor.execute_ex("edit /work/util.rs");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            text: "pub fn helper() {}\n".into(),
            options: Default::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    let effects = editor.refresh_lsp();
    assert!(
        matches!(effects.as_slice(), [
            Effect::Lsp(LspRequest::Close { uri }),
            Effect::Lsp(LspRequest::Track(document)),
        ] if uri == MAIN_URI && document.uri == "file:///work/util.rs"),
        "{effects:?}"
    );
}
