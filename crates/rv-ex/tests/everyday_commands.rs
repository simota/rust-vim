//! Everyday Ex commands: :sort, :join, :>, :<, :retab, :nohlsearch,
//! :registers, :marks, :delmarks, :mark, :ls, :bnext and friends,
//! :bdelete, :xit, :update, :qall, :close, :only, :new, :tabclose.

use rv_core::{FileOptions, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use rv_ex::Executor;
use std::path::Path;
use std::rc::Rc;

fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(Executor))
}

fn keys(editor: &mut Editor, input: &str) -> Vec<Effect> {
    input
        .chars()
        .flat_map(|key| {
            let key = if key == '\x1b' {
                Key::Escape
            } else {
                Key::Char(key)
            };
            editor.handle(Event::Key(key))
        })
        .collect()
}

fn load(editor: &mut Editor, effects: &[Effect], path: &str, body: &str) {
    let Some(Effect::LoadFile {
        request,
        path: requested,
    }) = effects
        .iter()
        .find(|effect| matches!(effect, Effect::LoadFile { .. }))
    else {
        panic!("expected a load of {path}, got {effects:?}");
    };
    assert_eq!(requested, Path::new(path));
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: body.into(),
            options: FileOptions::default(),
            readonly: false,
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}

/// An editor with files `one`, `two` and `three` loaded as buffers 1-3,
/// `one` current.
fn three_buffers() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    editor
        .set_option("hidden", OptionValue::Bool(true))
        .unwrap();
    for (name, body) in [("one", "first"), ("two", "second"), ("three", "third")] {
        let effects = editor.execute_ex(&format!("edit {name}"));
        load(&mut editor, &effects, name, body);
    }
    editor.execute_ex("buffer 1");
    assert_eq!(editor.buffer().text(), "first");
    editor
}

fn output(editor: &Editor) -> Vec<String> {
    editor
        .history_output()
        .map(|output| output.lines().iter().map(ToString::to_string).collect())
        .unwrap_or_default()
}

// ---- :sort -------------------------------------------------------------

#[test]
fn sort_orders_the_whole_buffer_and_undoes_in_one_step() {
    let mut e = editor("pear\napple\nfig\nBanana");
    e.execute_ex("sort");
    assert_eq!(e.buffer().text(), "Banana\napple\nfig\npear");
    assert_eq!(e.cursor(), (0, 0));
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "pear\napple\nfig\nBanana");
}

#[test]
fn sort_supports_reverse_ignorecase_and_unique() {
    let mut e = editor("b\nA\na\nB\nb");
    e.execute_ex("sort i");
    assert_eq!(e.buffer().text(), "A\na\nb\nB\nb");
    let mut e = editor("b\na\nb\nc\na");
    e.execute_ex("sort! u");
    assert_eq!(e.buffer().text(), "c\nb\na");
    assert_eq!(e.message(), None, "2 fewer lines stays under 'report'");
    let mut e = editor("x\nx\nx\nx\ny\ny");
    e.execute_ex("sort u");
    assert_eq!(e.buffer().text(), "x\ny");
    assert_eq!(e.message(), Some("4 fewer lines"));
}

#[test]
fn sort_numeric_uses_the_first_number_and_puts_lines_without_one_first() {
    let mut e = editor("item 10\nitem -3\nnone\nitem 2\nitem 0x1F");
    e.execute_ex("sort n");
    assert_eq!(
        e.buffer().text(),
        "none\nitem -3\nitem 0x1F\nitem 2\nitem 10"
    );
    let mut e = editor("v 0x1F\nv 0xA\nv 3");
    e.execute_ex("sort x");
    assert_eq!(e.buffer().text(), "v 3\nv 0xA\nv 0x1F");
    let mut e = editor("1.5\n-2e1\n\n1e-3");
    e.execute_ex("sort f");
    assert_eq!(e.buffer().text(), "\n-2e1\n1e-3\n1.5");
}

#[test]
fn sort_with_a_pattern_sorts_on_what_follows_or_on_the_match() {
    let mut e = editor("a3 z\nb1 y\nc2 x");
    e.execute_ex(r"sort /\a\d /");
    assert_eq!(e.buffer().text(), "c2 x\nb1 y\na3 z");
    e.execute_ex(r"sort /\d/ r");
    assert_eq!(e.buffer().text(), "b1 y\nc2 x\na3 z");
    // Lines without a match keep their order before the sorted ones.
    let mut e = editor("key=b\nplain\nkey=a\nother");
    e.execute_ex("sort /key=/");
    assert_eq!(e.buffer().text(), "plain\nother\nkey=a\nkey=b");
}

#[test]
fn sort_honours_a_range_and_keeps_other_lines() {
    let mut e = editor("head\nc\nb\na\ntail");
    e.execute_ex("2,4sort");
    assert_eq!(e.buffer().text(), "head\na\nb\nc\ntail");
    assert_eq!(e.cursor(), (1, 0));
}

#[test]
fn sort_reports_invalid_arguments() {
    let mut e = editor("b\na");
    e.execute_ex("sort q");
    assert!(
        e.message().unwrap().starts_with("E474"),
        "{:?}",
        e.message()
    );
    e.execute_ex("sort /abc");
    assert!(e.message().unwrap().starts_with("E682"));
    assert_eq!(e.buffer().text(), "b\na");
    e.execute_ex("silent! sort q");
    assert_eq!(e.buffer().text(), "b\na");
}

#[test]
fn sort_of_sorted_lines_changes_nothing() {
    let mut e = editor("a\nb\nc");
    e.execute_ex("sort");
    assert!(!e.is_modified());
}

#[test]
fn sort_with_an_empty_pattern_uses_the_last_search() {
    let mut e = editor("x9 b\nx1 a");
    keys(&mut e, "/x\\d\r");
    e.execute_ex("sort // r");
    assert_eq!(e.buffer().text(), "x1 a\nx9 b");
}

// ---- :join -------------------------------------------------------------

#[test]
fn join_without_range_joins_with_the_next_line() {
    let mut e = editor("one\n  two\nthree");
    e.execute_ex("join");
    assert_eq!(e.buffer().text(), "one two\nthree");
    assert_eq!(e.cursor(), (0, 0));
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "one\n  two\nthree");
}

#[test]
fn join_handles_ranges_counts_and_bang() {
    let mut e = editor("a\nb\nc\nd\ne");
    e.execute_ex("2,4j");
    assert_eq!(e.buffer().text(), "a\nb c d\ne");
    let mut e = editor("a\nb\nc\nd");
    e.execute_ex("j 3");
    assert_eq!(e.buffer().text(), "a b c\nd");
    let mut e = editor("a\n  b");
    e.execute_ex("j!");
    assert_eq!(e.buffer().text(), "a  b");
    let mut e = editor("only");
    e.execute_ex("j");
    assert_eq!(e.buffer().text(), "only");
    e.execute_ex("j 0");
    assert!(e.message().unwrap().starts_with("E939"));
}

// ---- :> and :< ---------------------------------------------------------

#[test]
fn shift_commands_indent_ranges_by_shiftwidth() {
    let mut e = editor("a\nb\nc");
    e.set_option("shiftwidth", OptionValue::Int(2)).unwrap();
    e.execute_ex("1,2>");
    assert_eq!(e.buffer().text(), "  a\n  b\nc");
    assert_eq!(e.cursor(), (1, 2));
    e.execute_ex("1>>");
    assert_eq!(e.buffer().text(), "      a\n  b\nc");
    e.execute_ex("%<");
    assert_eq!(e.buffer().text(), "    a\nb\nc");
    // A typed key separates the undo steps of consecutive command lines.
    keys(&mut e, "\x1b");
    e.execute_ex("1< 2");
    assert_eq!(e.buffer().text(), "  a\nb\nc");
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "    a\nb\nc");
}

// ---- :retab ------------------------------------------------------------

#[test]
fn retab_expands_tabs_with_expandtab() {
    let mut e = editor("\tone\n\t\ttwo\nx\ty");
    e.set_option("expandtab", OptionValue::Bool(true)).unwrap();
    e.set_option("tabstop", OptionValue::Int(4)).unwrap();
    e.execute_ex("retab");
    assert_eq!(e.buffer().text(), "    one\n        two\nx   y");
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "\tone\n\t\ttwo\nx\ty");
}

#[test]
fn retab_with_a_new_tabstop_and_bang_converts_spaces_too() {
    let mut e = editor("\tone\n        two");
    e.execute_ex("retab! 4");
    assert_eq!(e.buffer().text(), "\t\tone\n\t\ttwo");
    assert_eq!(e.option("tabstop"), Some(&OptionValue::Int(4)));
    e.execute_ex("retab x");
    assert!(e.message().unwrap().starts_with("E475"));
}

// ---- :nohlsearch --------------------------------------------------------

#[test]
fn nohlsearch_hides_highlights_until_the_next_search() {
    let mut e = editor("foo bar foo");
    e.set_option("hlsearch", OptionValue::Bool(true)).unwrap();
    keys(&mut e, "/foo\r");
    e.execute_ex("noh");
    assert!(e.search_highlights_suppressed());
    keys(&mut e, "n");
    assert!(!e.search_highlights_suppressed());
    e.execute_ex("nohlsearch");
    e.set_option("hlsearch", OptionValue::Bool(true)).unwrap();
    assert!(!e.search_highlights_suppressed());
    e.execute_ex("noh x");
    assert!(e.message().unwrap().starts_with("E488"));
}

// ---- :registers, :marks, :delmarks, :mark --------------------------------

#[test]
fn registers_lists_types_and_contents() {
    let mut e = editor("alpha\nbeta");
    keys(&mut e, "\"ayy");
    keys(&mut e, "j\"byw");
    e.execute_ex("registers");
    assert_eq!(output(&e)[0], "Type Name Content");
    let lines = output(&e);
    assert!(
        lines.contains(&"  l  \"a   alpha^J".to_owned()),
        "{lines:?}"
    );
    assert!(lines.contains(&"  c  \"b   beta".to_owned()), "{lines:?}");
    keys(&mut e, "\r");
    e.execute_ex("display a");
    assert_eq!(output(&e), ["Type Name Content", "  l  \"a   alpha^J"]);
}

#[test]
fn marks_lists_set_marks_and_delmarks_removes_them() {
    let mut e = editor("first line\n  second line\nthird");
    keys(&mut e, "jwma");
    keys(&mut e, "jmb");
    e.execute_ex("marks ab");
    assert_eq!(
        output(&e),
        [
            "mark line  col file/text",
            " a      2    2 second line",
            " b      3    2 third",
        ]
    );
    keys(&mut e, "\r");
    e.execute_ex("delmarks a");
    assert_eq!(e.mark('a'), None);
    assert!(e.mark('b').is_some());
    e.execute_ex("marks a");
    assert_eq!(e.message(), Some("E283: No marks matching \"a\""));
    e.execute_ex("1mark c");
    assert_eq!(e.mark('c'), Some(Pos { line: 0, byte: 0 }));
    e.execute_ex("2kd");
    assert_eq!(
        e.mark('d'),
        Some(Pos { line: 1, byte: 2 }),
        "first non-blank, as in Vim"
    );
    e.execute_ex("delmarks b-d");
    assert_eq!((e.mark('b'), e.mark('c'), e.mark('d')), (None, None, None));
    e.execute_ex("mark 1");
    assert!(e.message().unwrap().starts_with("E191"));
    keys(&mut e, "ma");
    e.execute_ex("delmarks!");
    assert_eq!(e.mark('a'), None);
    e.execute_ex("delmarks");
    assert!(e.message().unwrap().starts_with("E471"));
}

// ---- buffer list ---------------------------------------------------------

#[test]
fn ls_lists_buffers_with_their_flags() {
    let mut e = three_buffers();
    keys(&mut e, "x");
    e.execute_ex("ls");
    let lines = output(&e);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].starts_with("  1 %a + \"one\""), "{lines:?}");
    assert!(lines[0].ends_with("line 1"), "{lines:?}");
    assert!(lines[1].starts_with("  2  h   \"two\""), "{lines:?}");
    assert!(lines[2].starts_with("  3 #h   \"three\""), "{lines:?}");
}

#[test]
fn bnext_bprevious_bfirst_blast_cycle_through_listed_buffers() {
    let mut e = three_buffers();
    e.execute_ex("bnext");
    assert_eq!(e.buffer().text(), "second");
    e.execute_ex("bn 2");
    assert_eq!(e.buffer().text(), "first");
    e.execute_ex("bprevious");
    assert_eq!(e.buffer().text(), "third");
    e.execute_ex("bfirst");
    assert_eq!(e.buffer().text(), "first");
    e.execute_ex("blast");
    assert_eq!(e.buffer().text(), "third");
    e.execute_ex("bN");
    assert_eq!(e.buffer().text(), "second");
}

#[test]
fn bnext_refuses_to_abandon_changes_without_hidden() {
    let mut e = three_buffers();
    e.set_option("hidden", OptionValue::Bool(false)).unwrap();
    keys(&mut e, "x");
    e.execute_ex("bnext");
    assert_eq!(e.buffer().text(), "irst");
    assert!(e.message().unwrap().starts_with("E37"), "{:?}", e.message());
}

#[test]
fn bdelete_unlists_the_buffer_and_shows_another() {
    let mut e = three_buffers();
    e.execute_ex("bdelete");
    assert_eq!(e.buffer().text(), "third", "the alternate buffer is shown");
    assert_eq!(e.listed_buffer_numbers(), [2, 3]);
    e.execute_ex("bnext");
    assert_eq!(e.buffer().text(), "second");
    e.execute_ex("bnext");
    assert_eq!(e.buffer().text(), "third");
    e.execute_ex("ls!");
    let lines = output(&e);
    assert!(lines[0].starts_with("  1u"), "{lines:?}");
    keys(&mut e, "\r");
    e.execute_ex("ls u");
    let lines = output(&e);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("  1u"), "{lines:?}");
    keys(&mut e, "\r");
    // :buffer N lists a deleted buffer again.
    let effects = e.execute_ex("buffer 1");
    if !effects.is_empty() {
        load(&mut e, &effects, "one", "first");
    }
    assert_eq!(e.buffer().text(), "first");
    assert_eq!(e.listed_buffer_numbers(), [1, 2, 3]);
}

#[test]
fn bdelete_refuses_modified_buffers_without_bang() {
    let mut e = three_buffers();
    keys(&mut e, "x");
    e.execute_ex("bd");
    assert!(e.message().unwrap().starts_with("E89"), "{:?}", e.message());
    assert_eq!(e.listed_buffer_numbers(), [1, 2, 3]);
    e.execute_ex("bd!");
    assert_eq!(e.listed_buffer_numbers(), [2, 3]);
    assert_ne!(e.buffer().text(), "irst");
    // Another buffer by number.
    e.execute_ex("bd 2");
    assert_eq!(e.listed_buffer_numbers(), [3]);
    e.execute_ex("bd 9");
    assert!(e.message().unwrap().starts_with("E86"), "{:?}", e.message());
}

#[test]
fn bdelete_of_the_last_buffer_leaves_an_empty_one() {
    let mut e = editor("text");
    e.execute_ex("bdelete");
    assert_eq!(e.buffer().text(), "");
    assert_eq!(e.listed_buffer_numbers().len(), 1);
}

// ---- writing and quitting ------------------------------------------------

#[test]
fn xit_quits_unmodified_buffers_and_writes_modified_ones() {
    let mut e = three_buffers();
    assert_eq!(e.execute_ex("xit"), [Effect::Quit]);
    let mut e = three_buffers();
    keys(&mut e, "x");
    let effects = e.execute_ex("x");
    assert!(
        matches!(effects.as_slice(), [Effect::SaveFile { path, .. }] if path == Path::new("one")),
        "{effects:?}"
    );
}

#[test]
fn update_writes_only_when_modified() {
    let mut e = three_buffers();
    assert!(e.execute_ex("update").is_empty());
    keys(&mut e, "x");
    let effects = e.execute_ex("up");
    assert!(
        matches!(effects.as_slice(), [Effect::SaveFile { .. }]),
        "{effects:?}"
    );
}

#[test]
fn qall_checks_every_buffer_and_qall_bang_quits() {
    let mut e = three_buffers();
    e.execute_ex("buffer 2");
    keys(&mut e, "x");
    e.execute_ex("buffer 1");
    assert!(e.execute_ex("qa").is_empty());
    assert_eq!(
        e.message(),
        Some("E162: No write since last change for buffer \"two\"")
    );
    assert_eq!(e.execute_ex("qall!"), [Effect::Quit]);
    let mut e = three_buffers();
    assert_eq!(e.execute_ex("quitall"), [Effect::Quit]);
}

// ---- windows and tabs -------------------------------------------------------

#[test]
fn close_and_only_manage_windows() {
    let mut e = three_buffers();
    e.execute_ex("close");
    assert!(e.message().unwrap().starts_with("E444"));
    e.execute_ex("split");
    e.execute_ex("vsplit");
    assert_eq!(e.window_areas().len(), 3);
    e.execute_ex("close");
    assert_eq!(e.window_areas().len(), 2);
    e.execute_ex("split");
    e.execute_ex("only");
    assert_eq!(e.window_areas().len(), 1);
}

#[test]
fn only_keeps_windows_with_unsaved_changes_unless_forced() {
    let mut e = three_buffers();
    e.set_option("hidden", OptionValue::Bool(false)).unwrap();
    e.execute_ex("new");
    assert_eq!(e.window_areas().len(), 2);
    assert_eq!(e.buffer().text(), "");
    keys(&mut e, "ihello\x1b");
    e.execute_ex("wincmd j");
    e.execute_ex("only");
    assert_eq!(e.window_areas().len(), 2);
    assert!(e.message().unwrap().starts_with("E445"));
    e.execute_ex("only!");
    assert_eq!(e.window_areas().len(), 1);
    assert_eq!(e.buffer().text(), "first");
}

#[test]
fn new_and_vnew_open_empty_windows() {
    let mut e = editor("text");
    e.execute_ex("vnew");
    assert_eq!(e.window_areas().len(), 2);
    assert_eq!(e.buffer().text(), "");
    e.execute_ex("close");
    assert_eq!(e.buffer().text(), "text");
}

#[test]
fn tabclose_and_tabonly_close_tab_pages() {
    let mut e = editor("text");
    e.execute_ex("tabclose");
    assert!(e.message().unwrap().starts_with("E784"));
    e.execute_ex("tabnew");
    e.execute_ex("tabnew");
    assert_eq!(e.tab_count(), 3);
    e.execute_ex("tabclose");
    assert_eq!(e.tab_count(), 2);
    e.execute_ex("tabonly");
    assert_eq!(e.tab_count(), 1);
}

#[test]
fn tabclose_refuses_unsaved_changes_unless_forced() {
    let mut e = editor("text");
    e.execute_ex("tabnew");
    keys(&mut e, "ichanged\x1b");
    e.execute_ex("tabclose");
    assert_eq!(e.tab_count(), 2);
    assert!(e.message().unwrap().starts_with("E37"), "{:?}", e.message());
    e.execute_ex("tabclose!");
    assert_eq!(e.tab_count(), 1);
    assert_eq!(e.buffer().text(), "text");
}

#[test]
fn commands_chain_with_bar() {
    let mut e = editor("c\nb\na");
    e.execute_ex("sort | 1,2j");
    assert_eq!(e.buffer().text(), "a b\nc");
}

#[test]
fn retab_counts_combining_marks_with_their_base_character() {
    let mut e = editor("e\u{301}\tX");
    e.set_option("expandtab", OptionValue::Bool(true)).unwrap();
    e.execute_ex("retab");
    assert_eq!(e.buffer().text(), "e\u{301}       X");
    // A mark on a space belongs to the blank run, as in Vim.
    let mut e = editor("e\u{301} \u{301}\tX");
    e.execute_ex("retab! 4");
    assert_eq!(e.buffer().text(), "e\u{301}\t\tX");
}

#[test]
fn bdelete_of_the_initial_empty_buffer_keeps_a_listed_buffer() {
    let mut e = Editor::default().with_ex_handler(Rc::new(Executor));
    e.execute_ex("bdelete");
    assert_eq!(e.listed_buffer_numbers().len(), 1);
    keys(&mut e, "ihello\x1b");
    e.execute_ex("bnext");
    assert_eq!(e.message(), None);
    assert_eq!(e.buffer().text(), "hello");
}

#[test]
fn alignment_formats_a_range_by_display_cells_and_undoes_it_together() {
    let mut e = editor("outside\n old  \n界\n a\tb\n   \nabcdefghijklm");
    e.execute_ex("set expandtab tabstop=4 textwidth=12");
    e.execute_ex("2,6ce");
    assert_eq!(
        e.buffer().text(),
        "outside\n    old  \n     界\n    a\tb\n   \nabcdefghijklm"
    );
    e.execute_ex("undo");
    assert_eq!(
        e.buffer().text(),
        "outside\n old  \n界\n a\tb\n   \nabcdefghijklm"
    );
    e.execute_ex("2,6ri 12");
    assert_eq!(
        e.buffer().text(),
        "outside\n         old  \n          界\n      a\tb\n   \nabcdefghijklm"
    );
}

#[test]
fn alignment_supports_chains_single_lines_blank_lines_and_tab_indents() {
    let mut e = editor("a\n\nz");
    e.execute_ex("set tabstop=4 noexpandtab");
    e.execute_ex("%le 5 | 2left | 3right 9");
    assert_eq!(e.buffer().text(), "\t a\n\n\t\tz");
    e.execute_ex("left");
    assert_eq!(e.buffer().text(), "a\n\n\t\tz");
    e.execute_ex("set expandtab | center");
    assert_eq!(
        e.buffer().text().lines().next().unwrap(),
        format!("{}a", " ".repeat(39))
    );
}

#[test]
fn alignment_rejects_invalid_width_and_protects_unmodifiable_buffers() {
    let mut e = editor("one\ntwo");
    e.execute_ex("right 999999999999999999999 | delete");
    assert!(e.message().unwrap().contains("E475"));
    e.execute_ex("set nomodifiable | %center 8");
    assert!(e.message().unwrap().contains("E21"));
    assert_eq!(e.buffer().text(), "one\ntwo");
    assert!(!e.is_modified());
}

#[test]
fn configured_paragraph_and_section_names_drive_counted_and_reverse_motions() {
    let mut e =
        editor("top\n.SH header\n.XP para\ntext\n.XY title\nmore\n.X one\n.XQ skip\n\ntail");
    e.execute_ex("set sect=XY para=XP");
    for (motion, line) in [("}", 2), ("2}", 4), ("]]", 4), ("G[[", 4)] {
        keys(&mut e, &format!("gg{motion}"));
        assert_eq!(e.cursor(), (line, 0), "{motion}");
    }
    e.execute_ex(r"set sect= para=X\ ");
    keys(&mut e, "gg}");
    assert_eq!(e.cursor(), (6, 0));
    keys(&mut e, "}");
    assert_eq!(e.cursor(), (8, 0));
    e.execute_ex("set sect& para&");
    keys(&mut e, "gg]]");
    assert_eq!(e.cursor(), (1, 0));
}

#[test]
fn custom_boundaries_limit_operator_and_visual_ranges_and_allow_undo() {
    let text = "top\n.SH header\n.XP para\ntext\n.XY title\nmore";
    let mut e = editor(text);
    e.execute_ex("set sections=XY paragraphs=XP");
    for (motion, result) in [
        ("3Gdip", "top\n.SH header\n.XY title\nmore"),
        ("4Gvipd", "top\n.SH header\n.XY title\nmore"),
        ("4Gdap", "top\n.SH header\n.XY title\nmore"),
        ("ggd]]", ".XY title\nmore"),
    ] {
        keys(&mut e, motion);
        assert_eq!(e.buffer().text(), result, "{motion}");
        keys(&mut e, "u");
        assert_eq!(e.buffer().text(), text);
    }
}

#[test]
fn section_names_can_extend_the_defaults_and_apply_across_buffers() {
    let mut e = editor(".SH\nfirst");
    e.execute_ex("set sect+=XY");
    e.execute_ex("new");
    keys(&mut e, "itop\n.XY\ntext\n.SH\nlast\x1b");
    keys(&mut e, "gg]]");
    assert_eq!(e.cursor(), (1, 0));
    keys(&mut e, "]]");
    assert_eq!(e.cursor(), (3, 0));
    e.execute_ex("set sect-=XY");
    keys(&mut e, "gg]]");
    assert_eq!(e.cursor(), (3, 0));
}
