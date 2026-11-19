use rv_engine::{Editor, Event, Key, OptionValue};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\r' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
}

#[test]
fn scroll_reports_local_and_global_values_and_recovers_from_invalid_sizes() {
    let mut editor = editor();
    for (command, local, global) in [
        ("set scroll?", 11, 0),
        ("set scr=4", 4, 4),
        ("setlocal scr+=2", 6, 4),
        ("setglobal scr=-1", 6, -1),
        ("setlocal scr<", 11, -1),
        ("set scr=0", 11, 11),
        ("setglobal scr&", 11, 0),
    ] {
        editor.execute_ex(command);
        assert_eq!(
            editor.option("scroll"),
            Some(&OptionValue::Int(local)),
            "{command}"
        );
        assert_eq!(
            editor.global_option("scroll"),
            Some(&OptionValue::Int(global)),
            "{command}"
        );
        if command == "setlocal scr<" {
            assert_eq!(editor.message(), Some("E49: Invalid scroll size: scr<"));
        }
    }

    editor.execute_ex("setlocal scroll=4");
    editor.handle(Event::Resize {
        cols: 100,
        rows: 24,
    });
    assert_eq!(editor.option("scroll"), Some(&OptionValue::Int(4)));
    editor.handle(Event::Resize {
        cols: 100,
        rows: 12,
    });
    assert_eq!(editor.option("scroll"), Some(&OptionValue::Int(5)));
    editor.execute_ex("set laststatus=2 scroll=4");
    editor.execute_ex("set laststatus=0");
    assert_eq!(editor.option("scroll"), Some(&OptionValue::Int(5)));
    assert_eq!(editor.global_option("scroll"), Some(&OptionValue::Int(4)));
}

#[test]
fn changed_option_list_packs_short_options_in_columns() {
    for (cols, expected) in [
        (
            80,
            "--- Options ---\n  ignorecase          scroll=11           textwidth=20\n  number              shiftwidth=6\n  wildignore=abcd1234567890",
        ),
        (
            40,
            "--- Options ---\n  ignorecase          shiftwidth=6\n  number              textwidth=20\n  scroll=11\n  wildignore=abcd1234567890",
        ),
    ] {
        let mut editor = editor();
        editor.handle(Event::Resize { cols, rows: 24 });
        editor.execute_ex(
            "set number shiftwidth=6 textwidth=20 ignorecase wildignore=abcd1234567890",
        );
        editor.execute_ex("set");
        assert_eq!(editor.presentation_message(), Some(expected));
        editor.execute_ex("set!");
        assert_eq!(
            editor.presentation_message(),
            Some(
                "--- Options ---\n  ignorecase\n  number\n  scroll=11\n  shiftwidth=6\n  textwidth=20\n  wildignore=abcd1234567890"
            )
        );
    }
}

#[test]
fn scoped_lists_choose_their_values_and_exclude_global_only_options() {
    let mut editor = editor();
    editor.execute_ex("set ignorecase | setlocal shiftwidth=7 | setglobal shiftwidth=5");
    editor.execute_ex("setlocal!");
    assert_eq!(
        editor.message(),
        Some("--- Local option values ---\n  scroll=11\n  shiftwidth=7")
    );
    editor.execute_ex("setglobal!");
    assert_eq!(
        editor.message(),
        Some("--- Global option values ---\n  shiftwidth=5")
    );
    editor.execute_ex("setlocal shiftwidth=8");
    editor.execute_ex("setlocal");
    assert_eq!(
        editor.message(),
        Some("--- Local option values ---\n  scroll=11")
    );
}

#[test]
fn single_column_all_reports_each_scoped_option_once() {
    let mut editor = editor();
    editor.execute_ex("set! number shiftwidth=6");
    editor.execute_ex("set! number? shiftwidth?");
    assert_eq!(editor.message(), Some("  number\n  shiftwidth=6"));
    for (command, title, local) in [
        ("set! all", "--- Options ---", false),
        ("setlocal! all", "--- Local option values ---", true),
        ("setglobal! all", "--- Global option values ---", true),
    ] {
        editor.execute_ex(command);
        let lines: Vec<_> = editor.presentation_message().unwrap().lines().collect();
        assert_eq!(lines[0], title);
        let expected = rv_engine::OPTION_DEFS
            .iter()
            .filter(|def| !local || def.scope != rv_engine::OptionScope::Global)
            .count();
        assert_eq!(lines.len(), expected + 1);
        assert!(lines.contains(&"  shiftwidth=6"));
        assert!(lines.contains(&"  number"));
        assert_eq!(lines.contains(&"noignorecase"), !local);
    }
}

#[test]
fn a_listing_redraws_the_last_command_chunk_when_returning_to_the_top() {
    let mut editor = editor();
    input(&mut editor, ":set! termcap\r");
    let output = editor.history_output().unwrap();
    assert_eq!(output.lines()[0], ":set! termcap");
    input(&mut editor, " ");
    editor.handle(Event::Resize { cols: 40, rows: 24 });
    input(&mut editor, "g");
    let output = editor.history_output().unwrap();
    assert_eq!(output.lines()[0], "            p");
    assert_eq!(output.raw_lines()[0], ":set! termcap");
    assert!(output.screen_changes().iter().any(|change| matches!(
        change, rv_engine::HistoryScreenChange::Backward { lines, moved: true, .. }
        if lines.first().is_some_and(|line| line == "            p")
    )));
}

#[test]
fn wrapped_listing_keeps_the_painted_rows_until_they_are_redrawn() {
    for (cols, repetitions, initial, title, replay) in [
        (
            34,
            15,
            ":set! termcap t_zz=xxxxxxxxxxxxxxx",
            "--- Terminal codes ---",
            "                                 x",
        ),
        (
            34,
            38,
            ":set! termcap t_zz=xxxxxxxxxxxxxxx",
            "--- Terminal codes ---x",
            "                      x",
        ),
        (14, 50, ":set! termcap ", "odes ---xxxxxx", "            x"),
    ] {
        let mut editor = editor();
        editor.handle(Event::Resize { cols, rows: 24 });
        input(
            &mut editor,
            &format!(":set! termcap t_zz={}\r", "x".repeat(repetitions)),
        );
        let output = editor.history_output().unwrap();
        let title_row = if cols == 14 { 2 } else { 1 };
        assert_eq!(output.lines()[0], initial);
        assert_eq!(output.lines()[title_row], title);
        assert_eq!(
            output.highlights_on_line(title_row)[0].display.end,
            if cols == 14 { 8 } else { 22 }
        );
        input(&mut editor, " g");
        let output = editor.history_output().unwrap();
        assert_eq!(output.lines()[0], replay);
        assert_eq!(
            output.lines()[title_row],
            if cols == 14 {
                "odes ---"
            } else {
                "--- Terminal codes ---"
            }
        );
    }
}

#[test]
fn option_listing_uses_paging_before_resuming_a_bar_command() {
    for (answer, number) in [("q", false), ("G", true)] {
        let mut editor = editor();
        input(&mut editor, ":set! all | set nu\r");
        let output = editor.history_output().unwrap();
        assert_eq!(
            &output.raw_lines()[..2],
            [":set! all | set nu", "--- Options ---"]
        );
        assert!(output.more());
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
        input(&mut editor, answer);
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(number)));
    }
}

#[test]
fn changed_listing_separates_format_changes_from_the_modified_flag() {
    let mut editor = editor();
    editor.execute_ex("set ff=dos");
    editor.execute_ex("set!");
    assert_eq!(
        editor.message(),
        Some("--- Options ---\n  fileformat=dos\n  scroll=11")
    );
    editor.execute_ex("set modified?");
    assert_eq!(editor.message(), Some("  modified"));
    editor.execute_ex("set modified");
    editor.execute_ex("set!");
    assert_eq!(
        editor.message(),
        Some("--- Options ---\n  fileformat=dos\n  modified\n  scroll=11")
    );
}

#[test]
fn expansion_keeps_bang_for_all_and_avoids_a_spurious_changed_list() {
    use rv_engine::Effect;

    let mut editor = editor();
    for (command, listed) in [("set! sh? sh=$SHELL", false), ("set! sh=$SHELL all", true)] {
        let effects = editor.execute_ex(command);
        let [Effect::ExpandOption { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        editor.handle(Event::OptionExpanded {
            request: *request,
            result: Ok("/bin/sh".into()),
        });
        let message = editor.presentation_message().unwrap();
        if listed {
            assert!(
                message.starts_with("--- Options ---\n")
                    && message.lines().any(|line| line == "  shell=/bin/sh")
            );
            assert_eq!(message.lines().count(), rv_engine::OPTION_DEFS.len() + 1);
        } else {
            assert_eq!(message, "  shell=/bin/sh");
        }
    }
}
#[test]
fn multiple_queries_keep_logical_capture_and_publish_interactive_rows() {
    let mut editor = editor();
    editor.execute_ex("set sw? nu?");
    assert_eq!(editor.message(), Some("  shiftwidth=8\nnonumber"));
    assert!(editor.history_output().is_none());
    input(&mut editor, ":set sw? nu?\r");
    assert_eq!(
        editor.history_output().unwrap().raw_lines(),
        ["  shiftwidth=8", "nonumber"]
    );
    assert!(editor.message().is_none());
    input(&mut editor, "\r");
    assert!(editor.history_output().is_none());
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn more_cancels_the_bar_tail_but_keeps_same_command_option_updates() {
    for (tail, number) in [("nu", true), ("| set nu", false)] {
        let mut editor = editor();
        input(&mut editor, &format!(":set {}{tail}\r", "sw? ".repeat(30)));
        assert!(editor.history_output().unwrap().more());
        input(&mut editor, "q");
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(number)));
        assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    }
}
#[test]
fn completing_more_resumes_the_bar_tail() {
    let mut editor = editor();
    input(
        &mut editor,
        &format!(":set {}| set nu\r", "sw? ".repeat(30)),
    );
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(false)));
    input(&mut editor, "G");
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
}

#[test]
fn bar_queries_accumulate_without_repeating_prior_lines() {
    for command in [
        "set sw? | set nu? | set ic?",
        "set sw? nu? | set ic?",
        "set sw? | set nu? ic?",
    ] {
        let mut direct = editor();
        direct.execute_ex(command);
        assert_eq!(
            direct.message(),
            Some("  shiftwidth=8\nnonumber\nnoignorecase")
        );
        let mut typed = editor();
        input(&mut typed, &format!(":{command}\r"));
        assert_eq!(
            typed.history_output().unwrap().raw_lines(),
            ["  shiftwidth=8", "nonumber", "noignorecase"]
        );
    }
}
#[test]
fn finishing_bar_queries_keeps_the_complete_output_and_tail() {
    let command = format!("{} | set nu", vec!["set sw?"; 30].join(" | "));
    for (answer, number) in [("q", false), ("G", true)] {
        let mut editor = editor();
        input(&mut editor, &format!(":{command}\r"));
        assert!(editor.history_output().unwrap().more());
        input(&mut editor, answer);
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(number)));
        if number {
            assert_eq!(
                editor.history_output().unwrap().raw_lines(),
                vec!["  shiftwidth=8"; 30]
            );
            assert!(!editor.history_output().unwrap().more());
        }
    }
}

#[test]
fn terminal_listing_uses_live_codes_and_native_key_columns() {
    let mut editor = editor();
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    editor.set_terminal_code_profile(
        [(*b"k1", b"old".as_slice()), (*b"k2", b"hidden")],
        [(*b"k1", b"reset".as_slice())],
    );
    editor.set_terminal_output_profile([(*b"ZR", b"old".as_slice())]);
    editor.execute_ex("set t_k1=new t_k2= t_ZZ=unique t_zz=abcdefghijklmnopqrst t_ZR=changed");
    editor.execute_ex("set termcap");
    let message = editor.presentation_message().unwrap();
    assert!(message.starts_with("--- Terminal codes ---\n"));
    assert!(message.lines().any(|line| line.ends_with("t_ZR=changed")));
    assert_eq!(
        message.split_once("--- Terminal keys ---\n").unwrap().1,
        "t_ZZ             unique    t_k1 <F1>        new\nt_zz             abcdefghijklmnopqrst"
    );

    editor.execute_ex("set t_k1& t_ZR&");
    editor.execute_ex("set! termcap");
    let message = editor.presentation_message().unwrap();
    assert!(message.lines().any(|line| line == "  t_ZR=old"));
    assert_eq!(
        message.split_once("--- Terminal keys ---\n").unwrap().1,
        "t_ZZ             unique\nt_k1 <F1>        reset\nt_zz             abcdefghijklmnopqrst"
    );
}

#[test]
fn scoped_terminal_listing_shares_key_codes_and_omits_output_values() {
    let mut editor = editor();
    editor.execute_ex("setglobal t_ZR=changed | setlocal t_k1=sequence");
    for command in ["setlocal termcap", "setglobal! termcap"] {
        editor.execute_ex(command);
        assert_eq!(
            editor.presentation_message(),
            Some("--- Terminal codes ---\n--- Terminal keys ---\nt_k1 <F1>        sequence")
        );
    }
    editor.execute_ex("set t_k1=");
    editor.execute_ex("setlocal termcap");
    assert_eq!(
        editor.presentation_message(),
        Some("--- Terminal codes ---")
    );
}

#[test]
fn terminal_listing_uses_separate_column_widths_for_medium_and_long_keys() {
    let mut editor = editor();
    for (name, length) in [(b"ZA", 8), (b"ZB", 9), (b"ZC", 21), (b"ZD", 22)] {
        editor.set_terminal_code(*name, vec![b'a'; length]);
    }
    for cols in [40, 80] {
        editor.handle(Event::Resize { cols, rows: 24 });
        editor.execute_ex("setlocal termcap");
        let message = editor.presentation_message().unwrap();
        let (_, keys) = message.split_once("--- Terminal keys ---\n").unwrap();
        let lines: Vec<_> = keys.lines().collect();
        assert_eq!(lines.len(), if cols == 40 { 4 } else { 3 });
        assert_eq!(lines[0], "t_ZA             aaaaaaaa");
        assert_eq!(lines[1].find("t_ZC"), (cols == 80).then_some(40));
        assert_eq!(
            lines.last(),
            Some(&"t_ZD             aaaaaaaaaaaaaaaaaaaaaa")
        );
    }
}
