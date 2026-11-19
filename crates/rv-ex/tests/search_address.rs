use rv_engine::{Editor, Event, Key, RegisterName};
use std::rc::Rc;
fn editor() -> Editor {
    let mut editor = Editor::with_text("hit\na\nb\na/b\nHIT\nhit".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    editor.handle(Event::Key(Key::Char('j')));
    editor.handle(Event::Key(Key::Char('j')));
    editor
}
fn register(editor: &Editor, name: char) -> String {
    editor
        .register(RegisterName::new(name).unwrap())
        .unwrap()
        .text
        .as_str()
        .into()
}
#[test]
fn search_addresses_select_lines_without_moving_yank_cursor() {
    let mut e = editor();
    e.execute_ex("/hit/y a | ?hit?y b");
    assert_eq!(register(&e, 'a'), "hit\n");
    assert_eq!(register(&e, 'b'), "hit\n");
    assert!(!e.search_forward());
    assert_eq!(register(&e, '/'), "hit");
    assert_eq!(e.cursor(), (2, 0));
    e.execute_ex("/HIT/d");
    assert_eq!(e.buffer().text(), "hit\na\nb\na/b\nhit");
}
#[test]
fn empty_pattern_reuses_search_and_failure_keeps_new_pattern() {
    let mut e = editor();
    e.execute_ex("/a\\/b/y a | //y b");
    assert_eq!(register(&e, 'a'), "a/b\n");
    assert_eq!(register(&e, 'b'), "a/b\n");
    e.execute_ex(r"/\(/y");
    assert_eq!(register(&e, '/'), r"\(");
    assert_eq!(e.cursor(), (2, 0));
    assert!(e.message().is_some());
}
#[test]
fn comma_and_semicolon_use_the_correct_search_origin() {
    let mut e = editor();
    e.execute_ex("1;?hit?y a");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(register(&e, 'a'), "hit\na\nb\na/b\nHIT\nhit\n");
}
#[test]
fn wrapscan_and_case_options_control_address_search() {
    let mut e = editor();
    e.execute_ex("set ic scs | /Hit/y a");
    assert!(e.message().is_some());
    e.execute_ex("set noscs | /Hit/y a");
    assert_eq!(register(&e, 'a'), "HIT\n");
    e.execute_ex("set nows | ?a/b?y b");
    assert!(e.register(RegisterName::new('b').unwrap()).is_none());
    e.execute_ex("set ws | ?a/b?y b");
    assert_eq!(register(&e, 'b'), "a/b\n");
}
#[test]
fn move_and_copy_destinations_resolve_search_patterns() {
    let mut e = editor();
    e.execute_ex("/HIT/t?hit?");
    assert_eq!(e.buffer().text(), "hit\nHIT\na\nb\na/b\nHIT\nhit");
    assert_eq!(e.cursor(), (1, 0));
}
#[test]
fn multiline_reported_boundaries_determine_the_address() {
    let mut e = editor();
    e.execute_ex(r"/a\n\zsb/y a");
    assert_eq!(register(&e, 'a'), "b\n");
    e.execute_ex(r"?a\n\zsb?y b");
    assert!(e.register(RegisterName::new('b').unwrap()).is_none());
}

#[test]
fn file_ranges_resolve_before_filename_work_and_are_not_researched_on_resume() {
    use rv_engine::Effect;
    let mut e = editor();
    let effects = e.execute_ex("?hit?;/hit/w $SEARCH_OUT");
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(register(&e, '/'), "hit");
    let effects = e.handle(Event::FilenameResolved {
        request: *request,
        result: Ok("out".into()),
    });
    let [Effect::SaveFile { snapshot, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(snapshot.text(), "hit\na\nb\na/b\nHIT\nhit");
    assert_eq!(e.cursor(), (0, 0));
}
#[test]
fn failed_address_search_does_not_start_filename_resolution() {
    let mut e = editor();
    assert!(e.execute_ex("/missing/w $SEARCH_OUT").is_empty());
    assert_eq!(register(&e, '/'), "missing");
    assert_eq!(e.cursor(), (2, 0));
}
#[test]
fn read_uses_the_search_address_for_the_insertion_point() {
    use rv_engine::Effect;
    let mut e = editor();
    let effects = e.execute_ex(r"/a\/b/r source");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "inserted".into(),
            options: Default::default(),
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: 9,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(e.buffer().text(), "hit\na\nb\na/b\ninserted\nHIT\nhit");
}

#[test]
fn forward_search_from_zero_includes_the_first_line_without_wrapping() {
    let mut e = editor();
    e.execute_ex("set nows | 0;/hit/y a");
    assert_eq!(register(&e, 'a'), "hit\n");
    assert_eq!(e.mark('[').unwrap().line, 0);
}

#[test]
fn backward_delimiter_is_unquoted_only_outside_character_classes() {
    let mut e = Editor::with_text("a?b\nab\na?b".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for _ in 0..2 {
        e.handle(Event::Key(Key::Char('j')));
    }
    e.execute_ex(r"?a\?b?y a");
    assert_eq!(register(&e, '/'), "a?b");
    assert_eq!(register(&e, 'a'), "a?b\n");
    e.execute_ex(r"?[\?]?y b");
    assert_eq!(register(&e, '/'), r"[\?]");
    assert_eq!(register(&e, 'b'), "a?b\n");
}
#[test]
fn native_command_prepass_rejects_unquoted_delimiters_inside_classes_after_search() {
    let mut e = editor();
    e.execute_ex("/[/]/y a");
    assert!(e.register(RegisterName::new('a').unwrap()).is_none());
    assert_eq!(register(&e, '/'), "[/]");
    assert!(e.message().is_some());
    e.execute_ex(r"/[\/]/y a");
    assert_eq!(register(&e, 'a'), "a/b\n");
    let mut e = Editor::with_text("a?b\nx\na?b".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("?[?]?y a");
    assert!(e.register(RegisterName::new('a').unwrap()).is_none());
    assert_eq!(register(&e, '/'), "[?]");
}

#[test]
fn multiline_boundaries_after_an_earlier_same_line_match_are_searched() {
    let mut e = Editor::with_text("a b\nc\nend".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex(r"/a\|b\n\zsc/y a");
    assert_eq!(register(&e, 'a'), "c\n");
    e.handle(Event::Key(Key::Char('G')));
    e.execute_ex(r"?a\|b\n\zsc?y b");
    assert_eq!(register(&e, 'b'), "c\n");
}

#[test]
fn command_errors_after_a_valid_search_keep_the_search_state() {
    let mut e = editor();
    e.execute_ex("/hit/unsupported");
    assert_eq!(register(&e, '/'), "hit");
    assert!(e.message().is_some());
}

#[test]
fn the_first_adjacent_search_offset_clamps_before_later_offsets() {
    let mut e = editor();
    e.execute_ex("/hit/+1y a");
    assert_eq!(register(&e, 'a'), "hit\n");
    assert_eq!(e.mark('[').unwrap().line, 5);
    e.execute_ex("/hit/-100y b");
    assert_eq!(register(&e, 'b'), "hit\n");
    assert_eq!(e.mark('[').unwrap().line, 0);
    e.execute_ex("/hit/+100-100y c");
    assert!(e.register(RegisterName::new('c').unwrap()).is_none());
    e.execute_ex("/hit/ +100y c");
    assert!(e.register(RegisterName::new('c').unwrap()).is_none());
}

#[test]
fn ex_search_offset_is_reused_by_normal_mode_search_repeats() {
    let mut e =
        Editor::with_text("hit\nother\nhit\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("/hit/+1y a");
    assert_eq!(register(&e, 'a'), "last\n");
    e.handle(Event::Key(Key::Char('n')));
    assert_eq!(e.cursor(), (3, 0));
}

#[test]
fn magic_applies_to_new_ex_search_addresses() {
    let initial = "origin\na1b\na2b\na.b\na3b\na.b\nend";
    let mut editor = Editor::with_text(initial.into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set nomagic");
    assert_eq!(editor.message(), None);
    editor.execute_ex("/a.b/");
    assert_eq!(editor.cursor(), (3, 0));
}

#[test]
fn nomagic_addresses_treat_bare_brackets_as_literals() {
    let mut editor =
        Editor::with_text("origin\na[b\na/b\nend".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set nomagic | /a[b/y a");
    assert_eq!(register(&editor, 'a'), "a[b\n");
    editor.execute_ex(r"/a\[/]b/y b");
    assert!(editor.register(RegisterName::new('b').unwrap()).is_none());
    editor.execute_ex(r"/a\[\/]b/y b");
    assert_eq!(register(&editor, 'b'), "a/b\n");
}
