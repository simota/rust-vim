use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;

fn loaded(text: &str) -> Loaded {
    Loaded {
        readonly: false,
        text: text.into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: text.len() as u64 + 1,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
fn settle(editor: &mut Editor, mut effects: Vec<Effect>, reads: &mut usize) {
    for _ in 0..3000 {
        if effects.is_empty() {
            return;
        }
        let mut next = Vec::new();
        for effect in effects {
            next.extend(match effect {
                Effect::ContinueInput => editor.handle(Event::ContinueInput),
                Effect::WarnReadonly { request } => editor.handle(Event::ReadonlyWarningDone {
                    request,
                    interrupted: false,
                }),
                Effect::LoadFile { request, .. } => {
                    *reads += 1;
                    editor.handle(Event::FileLoaded {
                        request,
                        result: Ok(loaded("added")),
                    })
                }
                _ => panic!("{effect:?}"),
            });
        }
        effects = next;
    }
    panic!("global did not settle");
}

#[test]
fn global_continuation_keeps_the_resized_screen_identity_and_display_operations() {
    let original = (0..40)
        .map(|i| format!("a{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut reads = 0;
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let opening = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = opening.as_slice() else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded(&original)),
    });
    let effects = e.execute_ex("g/^a/read other|p");
    settle(&mut e, effects, &mut reads);
    assert_eq!(reads, 23);
    e.handle(Event::Resize { cols: 80, rows: 30 });
    let identity = e.history_output().unwrap().display_identity();
    let effects = e.handle(Event::Key(Key::Char(' ')));
    settle(&mut e, effects, &mut reads);
    assert_eq!(reads, 40);
    let out = e.history_output().unwrap();
    assert!(identity.ptr_eq(&out.display_identity()));
    assert!(out.screen_changes().len() > 1);
    assert_eq!(out.lines().last().unwrap(), "40 more lines");
}

#[test]
fn range_print_keeps_the_presentation_cursor_until_more_finishes() {
    let original = (0..60)
        .map(|n| format!("L{n:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::with_text(original);
    e.set_cursor(rv_core::Pos { line: 0, byte: 1 });
    e.execute_print_range(0..60).unwrap();
    assert_eq!(e.cursor(), (59, 0));
    assert_eq!(e.presentation_cursor(), (0, 1));
    e.handle(Event::Key(Key::Char('G')));
    assert_eq!(e.presentation_cursor(), (59, 0));
}

#[test]
fn displayed_rows_keep_their_text_when_the_next_read_overwrites_the_raw_tail() {
    let original = (0..40)
        .map(|i| format!("a{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let opening = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = opening.as_slice() else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded(&original)),
    });
    let effects = e.execute_ex("g/^a/read other|p");
    let mut reads = 0;
    settle(&mut e, effects, &mut reads);
    e.handle(Event::Resize { cols: 80, rows: 12 });
    let effects = e.handle(Event::Key(Key::Char('j')));
    settle(&mut e, effects, &mut reads);
    assert_eq!(reads, 24);
    let out = e.history_output().unwrap();
    assert!(out.lines()[23].starts_with("\"other\""));
    assert!(out.screen_changes().iter().any(|change|matches!(change,rv_engine::HistoryScreenChange::Forward{lines,..} if lines==&["added"])));
}

#[test]
fn a_file_report_after_narrowing_more_keeps_the_native_tail_and_marker() {
    let original = (0..40)
        .map(|i| format!("a{i:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let opening = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = opening.as_slice() else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded(&original)),
    });
    let effects = e.execute_ex("g/^a/read /some/long/directory/subdirectory/other|p");
    let mut reads = 0;
    settle(&mut e, effects, &mut reads);
    assert_eq!(reads, 23);
    e.handle(Event::Resize { cols: 40, rows: 24 });
    let effects = e.handle(Event::Key(Key::Char('j')));
    settle(&mut e, effects, &mut reads);
    assert_eq!(reads, 24);
    assert_eq!(
        e.history_output().unwrap().lines()[23],
        "<g/directory/subdirectory/other\" 1L, 6B"
    );
}
