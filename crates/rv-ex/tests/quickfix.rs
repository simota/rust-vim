//! Quickfix navigation. Expected positions and messages were recorded from
//! Vim 9.1 (`vim -u NONE -N -es`) running the same commands on the same files.
use rv_core::{FileOptions, Loaded};
use rv_engine::quickfix::{
    ErrorFormat, QuickfixFs, QuickfixSource, parse_lines, split_error_lines,
};
use rv_engine::{Editor, Effect, Event, Key};
use rv_ex::Executor;
use std::{collections::HashMap, path::Path, rc::Rc};

struct Files(HashMap<&'static str, &'static str>);

impl QuickfixFs for Files {
    fn exists(&self, path: &Path) -> bool {
        self.0.contains_key(path.to_str().unwrap())
    }
    fn is_dir(&self, _: &Path) -> bool {
        false
    }
}

const ERRORS: &str = "a.c:2: first\njunk line\na.c:3:2: second\nb.c:1: third\nb.c:9: beyond\nmissing.c:1: nofile\na.c:4:1: back to a\n";

fn files() -> Files {
    Files(HashMap::from([
        ("a.c", "line1\n  line2 indented\nline3\nline4\n"),
        ("b.c", "b1\nb2\nb3\n"),
        ("err", ERRORS),
        ("none", "junk\nmore junk\n"),
    ]))
}

/// Answer the effects an Ex command produced, the way the application does.
fn run(editor: &mut Editor, files: &Files, mut effects: Vec<Effect>) {
    while let Some(effect) = effects.pop() {
        let event = match effect {
            Effect::ReadQuickfix {
                request,
                source,
                errorformat,
                ..
            } => {
                let format = ErrorFormat::new(&errorformat).unwrap();
                let result = match source {
                    QuickfixSource::File { path, .. } => {
                        match files.0.get(path.to_str().unwrap()) {
                            Some(text) => parse_lines(split_error_lines(text), &format, files),
                            None => Err(format!("E40: Can't open errorfile {}", path.display())),
                        }
                    }
                    QuickfixSource::Lines(lines) => {
                        parse_lines(lines.iter().map(String::as_str), &format, files)
                    }
                };
                Event::QuickfixRead { request, result }
            }
            Effect::LoadFile { request, path } => {
                let text = files.0.get(path.to_str().unwrap()).copied();
                Event::FileLoaded {
                    request,
                    result: Ok(Loaded {
                        text: text.unwrap_or("").strip_suffix('\n').unwrap_or("").into(),
                        options: FileOptions::default(),
                        readonly: false,
                        meta: text.map(|text| rv_core::FileMeta {
                            len: text.len() as u64,
                            modified: None,
                        }),
                        recovery: None,
                        roundtrip_warning: false,
                    }),
                }
            }
            Effect::ContinueInput => Event::ContinueInput,
            _ => continue,
        };
        effects.extend(editor.handle(event));
    }
}

fn ex(editor: &mut Editor, files: &Files, command: &str) {
    let effects = editor.execute_ex(command);
    run(editor, files, effects);
}

fn editor() -> (Editor, Files) {
    let files = files();
    let mut editor = Editor::default().with_ex_handler(Rc::new(Executor));
    ex(&mut editor, &files, "set efm=%f:%l:%c:%m,%f:%l:%m");
    (editor, files)
}

fn state(editor: &Editor) -> (String, usize, usize, String) {
    let name = editor
        .ex_filename('%')
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (line, byte) = editor.cursor();
    (
        name,
        line + 1,
        byte + 1,
        editor.message().unwrap_or_default().to_owned(),
    )
}

fn vimgrep_request(editor: &mut Editor, command: &str) -> rv_engine::RequestId {
    let effects = editor.execute_ex(command);
    let [Effect::SearchQuickfix { request, .. }] = effects.as_slice() else {
        panic!("expected a vimgrep request, got {effects:?}");
    };
    *request
}

#[test]
fn interrupted_vimgrep_keeps_the_list_and_discards_its_continuation() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cgetfile err");
    let original_len = editor.quickfix_len();
    let request = vimgrep_request(&mut editor, "vimgrep /anything/j a.c | copen");
    let effects = editor.handle(Event::Interrupt);
    assert!(effects.contains(&Effect::CancelFilename { request }));
    assert_eq!(editor.quickfix_read_request(), None);
    editor.handle(Event::QuickfixRead {
        request,
        result: Ok(Vec::new()),
    });
    assert_eq!(editor.quickfix_len(), original_len);
    assert_eq!(editor.window_areas().len(), 1);
    vimgrep_request(&mut editor, "vimgrep /anything/j a.c");
}

#[test]
fn vimgrep_no_match_clears_the_list_but_an_invalid_regex_keeps_it() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cgetfile err");
    let original_len = editor.quickfix_len();
    let request = vimgrep_request(&mut editor, r"vimgrep /\(/ a.c | copen");
    editor.handle(Event::QuickfixRead {
        request,
        result: Err(r"E54: Unmatched \(".into()),
    });
    assert_eq!(editor.quickfix_len(), original_len);
    let request = vimgrep_request(&mut editor, "vimgrep /missing/ a.c | copen");
    editor.handle(Event::QuickfixRead {
        request,
        result: Ok(Vec::new()),
    });
    assert_eq!(editor.message(), Some("E480: No match: missing"));
    assert_eq!(editor.quickfix_len(), 0);
    assert_eq!(editor.window_areas().len(), 1);
    ex(&mut editor, &files, "colder");
    assert_eq!(editor.quickfix_len(), original_len);
}

#[test]
fn vimgrep_parses_count_and_delimiter_before_the_command_separator() {
    use rv_engine::quickfix::VimgrepPath;
    let (mut editor, _) = editor();
    let effects = editor.execute_ex(r"2vim /alpha\|beta/gj named\ file *.c | copen");
    let [Effect::SearchQuickfix { query: search, .. }] = effects.as_slice() else {
        panic!("expected a search, got {effects:?}");
    };
    assert_eq!(search.pattern.as_str(), r"alpha\|beta");
    assert_eq!(search.limit, 2);
    assert!(search.all_matches);
    assert_eq!(
        search.paths,
        [
            VimgrepPath::Pattern(r"named\ file".into()),
            VimgrepPath::Pattern("*.c".into())
        ]
    );
}

#[test]
fn vimgrep_filename_completion_skips_the_pattern_and_flags() {
    use rv_engine::{CommandLineCompletion, ExHandler};
    let (editor, _) = editor();
    let prefix = r"vimgrep /first\|second/gj a.c dir/fi";
    assert_eq!(
        Executor.complete_command_line(&editor, prefix),
        CommandLineCompletion::Files {
            start: prefix.find("dir/fi").unwrap(),
            pattern: "dir/fi".into(),
        }
    );
}

#[test]
fn navigation_matches_vim() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cfile err");
    let mut seen = vec![("cfile".to_owned(), state(&editor))];
    for command in [
        "cn",
        "cn",
        "cn",
        "cn",
        "cn",
        "cn",
        "cn",
        "cp",
        "cc 2",
        "cc",
        "cc 99",
        "cc 0",
        "cfirst",
        "clast",
        "2cn",
        "cn 2",
        "cnfile",
        "cpfile",
        "cnfile",
        "cnfile",
        "crewind 3",
        "clast 2",
        "cN",
        "3cc",
    ] {
        editor.clear_message();
        ex(&mut editor, &files, command);
        seen.push((command.to_owned(), state(&editor)));
    }
    let expected = [
        ("cfile", "a.c", 2, 3, "(1 of 7): first"),
        ("cn", "a.c", 3, 2, "(3 of 7): second"),
        ("cn", "b.c", 1, 1, "(4 of 7): third"),
        ("cn", "b.c", 3, 1, "(5 of 7): beyond"),
        ("cn", "missing.c", 1, 1, "(6 of 7): nofile"),
        ("cn", "a.c", 4, 1, "(7 of 7): back to a"),
        ("cn", "a.c", 4, 1, "E553: No more items"),
        ("cn", "a.c", 4, 1, "E553: No more items"),
        ("cp", "missing.c", 1, 1, "(6 of 7): nofile"),
        ("cc 2", "missing.c", 1, 1, "(2 of 7): junk line"),
        ("cc", "missing.c", 1, 1, "(2 of 7): junk line"),
        ("cc 99", "a.c", 4, 1, "(7 of 7): back to a"),
        ("cc 0", "a.c", 4, 1, "E939: Positive count required"),
        ("cfirst", "a.c", 2, 3, "(1 of 7): first"),
        ("clast", "a.c", 4, 1, "(7 of 7): back to a"),
        ("2cn", "a.c", 4, 1, "E553: No more items"),
        ("cn 2", "a.c", 4, 1, "E553: No more items"),
        ("cnfile", "a.c", 4, 1, "E553: No more items"),
        ("cpfile", "missing.c", 1, 1, "(6 of 7): nofile"),
        ("cnfile", "a.c", 4, 1, "(7 of 7): back to a"),
        ("cnfile", "a.c", 4, 1, "E553: No more items"),
        ("crewind 3", "a.c", 3, 2, "(3 of 7): second"),
        ("clast 2", "a.c", 3, 1, "(2 of 7): junk line"),
        ("cN", "a.c", 2, 3, "(1 of 7): first"),
        ("3cc", "a.c", 3, 2, "(3 of 7): second"),
    ];
    for ((command, actual), (want_command, name, line, col, message)) in seen.iter().zip(expected) {
        assert_eq!(command, want_command);
        assert_eq!(
            actual,
            &(name.to_owned(), line, col, message.to_owned()),
            "after {command}"
        );
    }
}

#[test]
fn listing_matches_vim() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cgetfile err");
    let mut output = Vec::new();
    editor.list_quickfix("", false, &mut output).unwrap();
    let text: Vec<_> = output.iter().map(|line| line.text().to_owned()).collect();
    assert_eq!(
        text,
        [
            " 1 a.c:2: first",
            " 3 a.c:3 col 2: second",
            " 4 b.c:1: third",
            " 5 b.c:9: beyond",
            " 6 missing.c:1: nofile",
            " 7 a.c:4 col 1: back to a",
        ]
    );
    output.clear();
    editor.list_quickfix("", true, &mut output).unwrap();
    assert_eq!(output[1].text(), " 2: junk line");
    for (range, expected) in [
        ("2,4", vec![3, 4]),
        ("-2,", vec![6, 7]),
        ("5", vec![5]),
        ("+1", vec![1]),
    ] {
        output.clear();
        editor.list_quickfix(range, false, &mut output).unwrap();
        let numbers: Vec<usize> = output
            .iter()
            .map(|line| line.text()[..2].trim().parse().unwrap())
            .collect();
        assert_eq!(numbers, expected, "{range}");
    }
}

#[test]
fn modified_buffer_blocks_the_jump_unless_forced_which_discards_changes() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cgetfile err");
    ex(&mut editor, &files, "edit a.c");
    for key in [
        Key::Char('g'),
        Key::Char('g'),
        Key::Char('i'),
        Key::Char('Z'),
        Key::Escape,
    ] {
        editor.handle(Event::Key(key));
    }
    ex(&mut editor, &files, "cnext");
    assert_eq!(state(&editor).0, "a.c");
    assert_eq!(editor.quickfix_index(), 3);
    ex(&mut editor, &files, "cc 4");
    assert!(
        editor.message().unwrap().starts_with("E37:"),
        "{:?}",
        editor.message()
    );
    assert_eq!(editor.quickfix_index(), 3);
    ex(&mut editor, &files, "cc! 4");
    assert_eq!(state(&editor).0, "b.c");
    assert_eq!(editor.quickfix_index(), 4);
    ex(&mut editor, &files, "cc 1");
    assert_eq!(state(&editor).0, "a.c");
    assert_eq!(state(&editor).1, 2);
    assert!(
        !editor.is_modified(),
        "the forced jump discarded the change"
    );
}

#[test]
fn empty_lists_and_lists_without_valid_entries() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cnext");
    assert_eq!(editor.message(), Some("E42: No Errors"));
    ex(&mut editor, &files, "cfile none");
    assert_eq!(editor.message(), Some("(1 of 2): junk"));
    ex(&mut editor, &files, "cnext");
    assert_eq!(editor.quickfix_index(), 2);
    ex(&mut editor, &files, "cfile nonexist");
    assert_eq!(editor.message(), Some("E40: Can't open errorfile nonexist"));
}

#[test]
fn cbuffer_reads_the_current_buffer() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "edit err");
    ex(&mut editor, &files, "cbuffer");
    assert_eq!(state(&editor).0, "a.c");
    assert_eq!(editor.message(), Some("(1 of 7): first"));
    ex(&mut editor, &files, "b 1");
    ex(&mut editor, &files, "3,4cgetbuffer");
    assert_eq!(editor.quickfix_len(), 2);
}

#[test]
fn makeprg_is_global_local_like_vim() {
    use rv_engine::{OptionTarget, OptionValue};
    // Recorded from Vim 9.1: &l:mp / &g:mp / &mp after each step.
    let (mut editor, files) = editor();
    let values = |editor: &Editor| {
        let text = |value: Option<&OptionValue>| match value {
            Some(OptionValue::Str(text)) => text.to_string_lossy().into_owned(),
            other => panic!("{other:?}"),
        };
        (
            text(editor.option_for_target("mp", OptionTarget::Local)),
            text(editor.option_for_target("mp", OptionTarget::Global)),
            text(editor.option("mp")),
        )
    };
    let s = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    ex(&mut editor, &files, "setlocal mp=loc");
    assert_eq!(values(&editor), s("loc", "make", "loc"));
    ex(&mut editor, &files, "set mp=glob");
    assert_eq!(values(&editor), s("", "glob", "glob"));
    ex(&mut editor, &files, "setlocal mp=loc2");
    ex(&mut editor, &files, "new");
    assert_eq!(values(&editor), s("", "glob", "glob"));
    ex(&mut editor, &files, "wincmd p");
    ex(&mut editor, &files, "setglobal mp=g2");
    assert_eq!(values(&editor), s("loc2", "g2", "loc2"));
    ex(&mut editor, &files, "set mp<");
    assert_eq!(values(&editor), s("", "g2", "g2"));
    // The local 'errorformat' is the one :cbuffer reads with.
    ex(&mut editor, &files, "edit err");
    ex(&mut editor, &files, "setlocal efm=%f:%l:%c:%m");
    ex(&mut editor, &files, "cgetbuffer");
    assert_eq!(editor.quickfix_len(), 7);
    let mut output = Vec::new();
    editor.list_quickfix("", false, &mut output).unwrap();
    // Echo line excluded: only the two entries with a column are valid.
    let entries: Vec<_> = output.iter().map(|line| line.text().to_owned()).collect();
    assert_eq!(
        entries,
        [" 3 a.c:3 col 2: second", " 7 a.c:4 col 1: back to a"]
    );
}

#[test]
fn append_logs_preserves_selection_and_failed_reads_preserve_the_list() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "caddf none");
    ex(&mut editor, &files, "cc 2");
    ex(&mut editor, &files, "caddfile err");
    assert_eq!((editor.quickfix_index(), editor.quickfix_len()), (2, 9));
    ex(&mut editor, &files, "cn");
    assert_eq!((state(&editor).0.as_str(), state(&editor).1), ("a.c", 2));
    ex(&mut editor, &files, "caddfile missing | clast");
    assert!(editor.message().unwrap().starts_with("E40:"));
    assert_eq!((editor.quickfix_index(), editor.quickfix_len()), (3, 9));
    ex(&mut editor, &files, "cgetfile none");
    assert_eq!((editor.quickfix_index(), editor.quickfix_len()), (1, 2));
}

#[test]
fn append_buffer_range_and_then_jump_to_the_combined_last_entry() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "edit err");
    ex(&mut editor, &files, "1,2cad");
    ex(&mut editor, &files, "$-1,$caddbuffer | clast");
    assert_eq!((editor.quickfix_index(), editor.quickfix_len()), (4, 4));
    assert_eq!((state(&editor).0.as_str(), state(&editor).1), ("a.c", 4));
    ex(&mut editor, &files, "99cad");
    assert!(editor.message().unwrap().starts_with("E16:"));
    ex(&mut editor, &files, "cad!");
    assert!(editor.message().unwrap().starts_with("E477:"));
    assert_eq!(editor.quickfix_len(), 4);
}

#[test]
fn append_rejects_an_unloaded_numbered_buffer() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "badd err");
    ex(&mut editor, &files, "cad 2");
    assert_eq!(editor.message(), Some("E681: Buffer is not loaded"));
    assert_eq!(editor.quickfix_len(), 0);
}

#[test]
fn bottom_previews_the_last_row_until_enter_selects_it() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cfile err");
    let editing_window = editor.active_window_id();
    ex(&mut editor, &files, "cbottom");
    assert_eq!(editor.window_areas().len(), 1);
    ex(&mut editor, &files, "copen 3");
    ex(&mut editor, &files, "wincmd k");
    ex(&mut editor, &files, "caddfile err | cbo");
    assert_eq!(editor.active_window_id(), editing_window);
    assert_eq!(editor.quickfix_index(), 1);
    ex(&mut editor, &files, "wincmd j");
    assert_eq!(editor.cursor(), (13, 0));
    ex(&mut editor, &files, "caddfile err");
    assert_eq!(editor.cursor(), (13, 0));
    assert_eq!(editor.quickfix_len(), 21);
    let effects = editor.handle(Event::Key(Key::Enter));
    run(&mut editor, &files, effects);
    assert_eq!(editor.quickfix_index(), 14);
    assert_eq!(state(&editor).1, 4);
}

#[test]
fn history_restores_selection_and_refreshes_the_open_window_without_jumping() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err | cn | cgetfile none");
    ex(&mut ed, &files, "copen");
    let window = ed.active_window_id();
    ex(&mut ed, &files, "col");
    assert_eq!(ed.active_window_id(), window);
    assert_eq!(ed.cursor(), (2, 0));
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (3, 7));
    assert!(ed.message().unwrap().ends_with(":cfile err"));
    ex(&mut ed, &files, "caddfile none | cnew");
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (1, 2));
    ex(&mut ed, &files, "1chi | cc");
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (3, 9));
    assert_eq!((state(&ed).0.as_str(), state(&ed).1), ("a.c", 3));
}

#[test]
fn empty_results_append_failures_and_branching_have_distinct_history_effects() {
    let (mut ed, mut files) = editor();
    files.0.insert("empty", "");
    ex(
        &mut ed,
        &files,
        "caddfile empty | cgetfile err | cgetfile none",
    );
    ex(&mut ed, &files, "col 2 | caddfile err");
    assert_eq!(ed.quickfix_len(), 7);
    ex(&mut ed, &files, "cgetfile missing");
    assert!(ed.message().unwrap().starts_with("E40:"));
    ex(&mut ed, &files, "3chi");
    assert_eq!(ed.quickfix_len(), 2);
    ex(&mut ed, &files, "2col | cgetfile empty");
    assert_eq!(ed.quickfix_index(), 0);
    ex(&mut ed, &files, "cnew");
    assert!(ed.message().unwrap().starts_with("E381:"));
    ex(&mut ed, &files, "col");
    assert_eq!(ed.quickfix_len(), 7);
    let mut lines = Vec::new();
    ed.list_quickfix_history(&mut lines);
    let lines: Vec<_> = lines.iter().map(|l| l.text()).collect();
    assert_eq!(
        lines,
        [
            "> error list 1 of 2; 7 errors     :caddfile empty",
            "  error list 2 of 2; 0 errors     :cgetfile empty"
        ]
    );
}

#[test]
fn history_evicts_oldest_limits_large_counts_and_rejects_invalid_selections() {
    let (mut ed, files) = editor();
    for command in ["col", "cnew", "chi 1"] {
        ex(&mut ed, &files, command);
        assert!(ed.message().unwrap().starts_with('E'));
    }
    for n in 1..=12 {
        let path = if n == 3 { "none" } else { "err" };
        ex(&mut ed, &files, &format!("cg {path}"));
    }
    ex(&mut ed, &files, "col 99");
    assert!(ed.message().unwrap().starts_with("E380:"));
    ex(&mut ed, &files, "1chi");
    assert!(ed.message().unwrap().ends_with(":cg none"));
    for (command, error) in [
        ("chi 11", "E16:"),
        ("chi!", "E477:"),
        ("chi 0", "E939:"),
        ("chi x", "E488:"),
    ] {
        ex(&mut ed, &files, command);
        assert!(ed.message().unwrap().starts_with(error), "{command}");
    }
    ex(&mut ed, &files, "9cnew");
    assert!(ed.message().unwrap().ends_with(":cg err"));
}

#[test]
fn retained_results_follow_the_buffer_that_adopts_their_file_name() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err | cgetfile none");
    ex(&mut ed, &files, "set cpo+=f | read a.c");
    assert_eq!(state(&ed).0, "a.c");
    ex(&mut ed, &files, "col | cc");
    assert_eq!((state(&ed).0.as_str(), state(&ed).1), ("a.c", 2));
}

#[test]
fn restoring_history_updates_the_quickfix_cursor_in_another_tab() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err | cc 4 | copen | tabnew");
    ex(&mut ed, &files, "cgetfile none | col | cnew | tabprevious");
    assert_eq!(ed.buffer().line_count(), 2);
    assert_eq!(ed.cursor(), (0, 0));
    ex(&mut ed, &files, "col");
    assert_eq!(ed.cursor(), (3, 0));
}

#[test]
fn relative_navigation_uses_cursor_even_after_results_are_appended_out_of_order() {
    let (mut editor, mut files) = editor();
    files.0.insert(
        "columns",
        "a.c:2:3: one\na.c:2:5: two\na.c:2:5: duplicate\nb.c:2: other\n",
    );
    files.0.insert("more", "a.c:4: last\njunk\na.c:1: first\n");
    ex(&mut editor, &files, "cfile columns");
    ex(&mut editor, &files, "caddfile more");
    for (command, index, line, col) in [
        ("caf", 2, 2, 5),
        ("cbe", 1, 2, 3),
        ("2cafter", 3, 2, 5),
        ("cbel", 5, 4, 1),
        ("cabo", 1, 2, 3),
        ("99cabove", 7, 1, 1),
        ("cbelow 99", 5, 4, 1),
        ("cbefore", 5, 4, 1),
    ] {
        ex(&mut editor, &files, command);
        assert_eq!(
            (editor.quickfix_index(), editor.cursor()),
            (index, (line - 1, col - 1)),
            "{command}"
        );
    }
    editor.handle(Event::Key(Key::Char('g')));
    editor.handle(Event::Key(Key::Char('g')));
    ex(&mut editor, &files, "cafter");
    assert_eq!((editor.quickfix_index(), editor.cursor()), (1, (1, 2)));
}

#[test]
fn relative_navigation_errors_preserve_selection_and_stop_the_command_chain() {
    let (mut editor, files) = editor();
    ex(&mut editor, &files, "cbelow");
    assert!(editor.message().unwrap().contains("E42"));
    ex(&mut editor, &files, "cgetfile err");
    ex(&mut editor, &files, "cbelow");
    assert!(editor.message().unwrap().contains("E42"));
    ex(&mut editor, &files, "cc 7");
    for (command, error) in [
        ("cbelow | cc 1", "E553"),
        ("cafter!", "E477"),
        ("cabove invalid", "E488"),
        ("$cbelow", "E16"),
    ] {
        ex(&mut editor, &files, command);
        assert!(
            editor.message().unwrap().contains(error),
            "{command}: {:?}",
            editor.message()
        );
        assert_eq!(editor.quickfix_index(), 7);
    }
}

#[test]
fn column_steps_use_utf8_byte_positions_in_the_restored_list() {
    let (mut editor, mut files) = editor();
    files.0.insert("a.c", "語文末\n");
    files
        .0
        .insert("unicode", "a.c:1:1: start\na.c:1:4: middle\na.c:1:7: end\n");
    ex(&mut editor, &files, "cfile unicode");
    ex(&mut editor, &files, "cafter");
    assert_eq!(editor.cursor(), (0, 3));
    ex(&mut editor, &files, "cgetfile none");
    ex(&mut editor, &files, "colder");
    ex(&mut editor, &files, "cafter");
    assert_eq!((editor.quickfix_index(), editor.cursor()), (3, (0, 6)));
    ex(&mut editor, &files, "cbefore");
    assert_eq!((editor.quickfix_index(), editor.cursor()), (2, (0, 3)));
}

#[test]
fn filter_by_filename_then_exclude_messages_and_restore_each_selection() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err | cc 4");
    let origin = state(&ed);
    ex(&mut ed, &files, r"Cfilter /\Va.c/");
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (1, 4));
    assert_eq!(state(&ed).0, origin.0);
    ex(&mut ed, &files, "cnext");
    assert_eq!(ed.cursor(), (2, 1));
    ex(&mut ed, &files, "Cfilter! 'second'");
    assert_eq!(ed.quickfix_len(), 3);
    ex(&mut ed, &files, "clast");
    assert_eq!(ed.cursor(), (3, 0));
    ex(&mut ed, &files, "colder");
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (3, 4));
    ex(&mut ed, &files, "colder | cc");
    assert_eq!(state(&ed), origin);
}

#[test]
fn filter_reuses_search_and_keeps_invalid_rows_and_duplicates() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err | caddfile err | copen");
    let window = ed.active_window_id();
    ed.set_search_pattern("junk".into());
    ex(&mut ed, &files, "Cfilter //");
    assert_eq!(ed.quickfix_len(), 2);
    assert_eq!(ed.active_window_id(), window);
    assert_eq!(ed.buffer().line_count(), 2);
    ex(&mut ed, &files, "Cfilter! \"junk\"");
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (0, 0));
    ex(&mut ed, &files, "colder");
    assert_eq!(ed.quickfix_len(), 2);
}

#[test]
fn rejected_filter_preserves_history_and_empty_search_is_a_noop() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err | cc 3");
    ex(&mut ed, &files, "Cfilter");
    assert!(ed.message().unwrap().contains("E471"));
    ex(&mut ed, &files, "Cfilter //");
    ex(&mut ed, &files, r"Cfilter /\(/");
    assert_eq!((ed.quickfix_index(), ed.quickfix_len()), (3, 7));
    ex(&mut ed, &files, "colder");
    assert!(ed.message().unwrap().contains("E380"));
    ex(&mut ed, &files, "set ignorecase");
    ex(&mut ed, &files, "Cfilter FIRST");
    assert_eq!(ed.quickfix_len(), 0);
    ex(&mut ed, &files, "colder");
    ex(&mut ed, &files, r"Cfilter /\cFIRST/");
    assert_eq!(ed.quickfix_len(), 1);
}

#[test]
fn detached_quickfix_opens_the_diagnostic_above_the_list_and_can_be_closed() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err | copen | wincmd T");
    assert_eq!(ed.window_areas().len(), 1);
    let list = ed.active_window_id();
    ex(&mut ed, &files, "set splitbelow | 3");
    let effects = ed.handle(Event::Key(Key::Enter));
    run(&mut ed, &files, effects);
    assert_eq!(ed.active_tab_index(), 1);
    assert_eq!(state(&ed).0, "a.c");
    assert_eq!(ed.cursor(), (2, 1));
    assert_eq!(ed.window_areas()[1].window, list);
    ex(&mut ed, &files, "close | cclose");
    assert_eq!(ed.tab_count(), 1);
    assert_eq!(ed.quickfix_index(), 3);
    ex(&mut ed, &files, "copen");
    assert_eq!(ed.cursor().0, 2);
}

#[test]
fn a_detached_quickfix_jump_can_be_retried_after_resizing() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err | copen | wincmd T");
    let list = ed.active_window_id();
    ed.handle(Event::Resize { cols: 30, rows: 3 });
    ex(&mut ed, &files, "cc 3");
    assert!(ed.message().unwrap().contains("E36:"));
    assert_eq!(ed.quickfix_index(), 1);
    assert_eq!(ed.window_areas().len(), 1);
    assert_eq!(ed.active_window_id(), list);
    ed.handle(Event::Resize { cols: 80, rows: 24 });
    ex(&mut ed, &files, "cc 3");
    assert_eq!(ed.quickfix_index(), 3);
    assert_eq!(state(&ed).0, "a.c");
}

#[test]
fn detached_quickfix_discards_the_temporary_split_after_a_failed_read() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err | copen | wincmd T");
    let list = ed.active_window_id();
    let effects = ed.execute_ex("cc 3");
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("expected a file load: {effects:?}");
    };
    ed.handle(Event::FileLoaded {
        request: *request,
        result: Err(rv_core::IoError("read failed".into())),
    });
    assert_eq!(ed.quickfix_index(), 1);
    assert_eq!(ed.window_areas().len(), 1);
    assert_eq!(ed.active_window_id(), list);
    ex(&mut ed, &files, "cc 3");
    assert_eq!(state(&ed).0, "a.c");
    assert_eq!(ed.cursor(), (2, 1));
}

#[test]
fn cdo_skips_invalid_entries_and_tracks_later_lines_after_deletion() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err");
    ex(&mut ed, &files, "1,2cdo delete");
    assert_eq!(ed.buffer().text(), "line1\nline4");
    assert_eq!(ed.quickfix_index(), 3);
}

#[test]
fn cfdo_ranges_count_consecutive_files_in_valid_entry_order() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err");
    ex(&mut ed, &files, "set hidden");
    ex(&mut ed, &files, "2,4cfd 1s/^/X/");
    assert_eq!(ed.quickfix_index(), 7);
    assert_eq!(ed.buffer().text(), "Xline1\n  line2 indented\nline3\nline4");
    ex(&mut ed, &files, "cc 4");
    assert_eq!(ed.buffer().text(), "Xb1\nb2\nb3");
}

#[test]
fn replacing_the_quickfix_list_stops_a_batch_before_the_next_edit() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err");
    ex(&mut ed, &files, "cdo s/^/X/ | Cfilter /third/");
    assert_eq!(ed.quickfix_len(), 1);
    assert_eq!(ed.buffer().text(), "line1\nX  line2 indented\nline3\nline4");
    assert!(ed.message().unwrap().contains("quickfix list changed"));
}

#[test]
fn failed_quickfix_batch_write_stops_in_the_edited_buffer() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err");
    let mut effects = ed.execute_ex("cdo s/^/X/ | update");
    while effects == [Effect::ContinueInput] {
        effects = ed.handle(Event::ContinueInput);
    }
    let [
        Effect::SaveFile {
            request,
            path,
            snapshot,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected save request, got {effects:?}");
    };
    assert_eq!(path, Path::new("a.c"));
    assert_eq!(snapshot.text(), "line1\nX  line2 indented\nline3\nline4");
    let effects = ed.handle(Event::FileSaved {
        request: *request,
        result: Err(rv_core::IoError("disk full".into())),
    });
    run(&mut ed, &files, effects);
    assert_eq!(ed.quickfix_index(), 1);
    assert!(ed.is_modified());
    assert!(ed.message().unwrap().contains("disk full"));
}

#[test]
fn cfdo_can_start_from_the_quickfix_window_and_skip_unrecognized_output() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cgetfile err | copen");
    ex(&mut ed, &files, "2cfdo s/^/X/");
    assert_eq!(state(&ed).0, "b.c");
    assert_eq!(ed.buffer().text(), "Xb1\nb2\nb3");
    assert_eq!(ed.quickfix_index(), 4);
    ex(&mut ed, &files, "cgetfile none");
    ex(&mut ed, &files, "cdo delete");
    assert_eq!(ed.buffer().text(), "Xb1\nb2\nb3");
}

#[test]
fn dirty_start_requires_hidden_force_or_a_successful_autowrite() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err | s/^/X/");
    ex(&mut ed, &files, "1cdo delete");
    assert!(ed.message().unwrap().contains("E37"));
    assert_eq!(ed.buffer().text(), "line1\nX  line2 indented\nline3\nline4");
    ex(&mut ed, &files, "set autowrite");
    let effects = ed.execute_ex("1cdo delete");
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("expected autowrite, got {effects:?}");
    };
    let effects = ed.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            version: snapshot.version(),
            new_file: false,
            report: None,
            meta: rv_core::FileMeta {
                modified: None,
                len: 34,
            },
        }),
    });
    run(&mut ed, &files, effects);
    assert_eq!(ed.buffer().text(), "line1\nline3\nline4");
}

#[test]
fn a_failed_or_interrupted_load_never_applies_the_quickfix_body() {
    for interrupt in [false, true] {
        let (mut ed, files) = editor();
        ex(&mut ed, &files, "cfile err");
        let mut effects = ed.execute_ex("3cdo delete");
        while effects == [Effect::ContinueInput] {
            effects = ed.handle(Event::ContinueInput);
        }
        let [Effect::LoadFile { request, path }] = effects.as_slice() else {
            panic!("expected a load, got {effects:?}");
        };
        assert_eq!(path, Path::new("b.c"));
        if interrupt {
            ed.handle(Event::Interrupt);
            run(&mut ed, &files, effects);
        } else {
            let effects = ed.handle(Event::FileLoaded {
                request: *request,
                result: Err(rv_core::IoError("read failed".into())),
            });
            run(&mut ed, &files, effects);
        }
        assert!(!ed.is_modified());
        assert_eq!(state(&ed).0, "a.c");
        assert_eq!(ed.buffer().text(), "line1\n  line2 indented\nline3\nline4");
    }
}

#[test]
fn quickfix_ranges_follow_manual_deletion_and_undo_before_a_batch() {
    let (mut ed, files) = editor();
    ex(&mut ed, &files, "cfile err | 1delete");
    ex(&mut ed, &files, "cc 3");
    assert_eq!(ed.cursor().0, 1);
    ed.handle(Event::Key(Key::Char('u')));
    ex(&mut ed, &files, "2cdo s/^/X/");
    assert_eq!(ed.buffer().text(), "line1\n  line2 indented\nXline3\nline4");
}
