use rv_core::{DiagnosticSeverity, LspDiagnostic, LspMessage, LspRequest, Pos};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_view::{Frame, Style};

fn frame(editor: &Editor) -> Frame {
    let mut frame = Frame::new(0, 0);
    rv_view::render(editor, &mut frame);
    frame
}

fn diagnostic(
    line: usize,
    start: usize,
    end: usize,
    severity: DiagnosticSeverity,
) -> LspDiagnostic {
    LspDiagnostic {
        range: Pos { line, byte: start }..Pos { line, byte: end },
        severity,
        message: "problem".into(),
        source: None,
        earlier: None,
    }
}

/// `/w/a.rs` loaded with LSP enabled and `diagnostics` published for it.
fn editor(text: &str, diagnostics: Vec<LspDiagnostic>) -> Editor {
    let mut editor = Editor::with_text(String::new());
    editor.handle(Event::Resize { cols: 20, rows: 8 });
    let opened = editor.open_file("/w/a.rs".into());
    let [Effect::LoadFile { request, .. }] = opened.as_slice() else {
        panic!("{opened:?}")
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
    let version = editor
        .refresh_lsp()
        .iter()
        .find_map(|effect| match effect {
            Effect::Lsp(LspRequest::Track(document)) => Some(document.snapshot.version()),
            _ => None,
        })
        .expect("tracked");
    editor.handle(Event::Lsp(LspMessage::Diagnostics {
        uri: "file:///w/a.rs".into(),
        version: Some(version),
        diagnostics,
    }));
    editor
}

#[test]
fn diagnostics_are_painted_over_cursorline_and_the_most_severe_wins() {
    let mut editor = editor(
        "let 日本 = 1;\nok\n",
        vec![
            diagnostic(0, 4, 13, DiagnosticSeverity::Warning),
            diagnostic(0, 7, 10, DiagnosticSeverity::Error),
            // An empty range marks the character it points at.
            diagnostic(1, 1, 1, DiagnosticSeverity::Hint),
        ],
    );
    editor.set_option("cul", OptionValue::Bool(true)).unwrap();
    let styled = frame(&editor);
    let style = |col, row| styled.cell(col, row).unwrap().style;
    assert_eq!(style(0, 0), Style::CursorLine);
    assert_eq!(style(4, 0), Style::Diagnostic(DiagnosticSeverity::Warning));
    assert_eq!(style(6, 0), Style::Diagnostic(DiagnosticSeverity::Error));
    assert_eq!(style(8, 0), Style::Diagnostic(DiagnosticSeverity::Warning));
    assert_eq!(style(10, 0), Style::Diagnostic(DiagnosticSeverity::Warning));
    assert_eq!(style(11, 0), Style::CursorLine);
    assert_eq!(style(0, 1), Style::Normal);
    assert_eq!(style(1, 1), Style::Diagnostic(DiagnosticSeverity::Hint));
}

#[test]
fn search_matches_are_painted_over_diagnostics_and_edits_move_them() {
    let mut editor = editor(
        "foo bar\n",
        vec![diagnostic(0, 0, 7, DiagnosticSeverity::Error)],
    );
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern("bar".into());
    for effect in editor.handle(Event::Resize { cols: 20, rows: 8 }) {
        if let Effect::SearchHighlights(request) = effect {
            editor.handle(Event::SearchHighlighted {
                request: request.id,
                result: request.run(|| false).map(Option::unwrap),
            });
        }
    }
    let styled = frame(&editor);
    assert_eq!(
        styled.cell(0, 0).unwrap().style,
        Style::Diagnostic(DiagnosticSeverity::Error)
    );
    assert_eq!(styled.cell(4, 0).unwrap().style, Style::Search);
    for key in "O\u{1b}".chars() {
        editor.handle(Event::Key(if key == '\u{1b}' {
            Key::Escape
        } else {
            Key::Char(key)
        }));
    }
    // Before the next refresh the diagnostics belong to the previous text and
    // are not drawn at stale offsets.
    assert_eq!(frame(&editor).cell(0, 1).unwrap().style, Style::Normal);
    editor.refresh_lsp();
    let styled = frame(&editor);
    assert_eq!(styled.cell(0, 0).unwrap().style, Style::Normal);
    assert_eq!(
        styled.cell(0, 1).unwrap().style,
        Style::Diagnostic(DiagnosticSeverity::Error)
    );
}
