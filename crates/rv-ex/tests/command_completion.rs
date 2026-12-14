use rv_engine::{Editor, Event, Key, OPTION_DEFS, OptionValue};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
#[test]
fn command_names_complete_after_ranges_bars_and_delimited_substitutions() {
    for prefix in ["wr", "3,1wr", "/a|b/wr", "set nu | wr", "s/a|b/c/ | wr"] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t\t"));
        assert_eq!(
            e.command_line(),
            Some(format!("{}write", &prefix[..prefix.len() - 2]).as_str())
        );
    }
}
#[test]
fn batch_body_completion_preserves_the_range_and_command_chain() {
    for (prefix, expected) in [
        ("2,4cdo set exp", "2,4cdo set expandtab"),
        ("cfd! set nu | wr", "cfd! set nu | write"),
        ("argdo wr", "argdo write"),
        ("wind set exp", "wind set expandtab"),
        ("2tabd set nu | wr", "2tabd set nu | write"),
        ("2,4bufdo! set exp", "2,4bufdo! set expandtab"),
        ("silent argdo set nu | wr", "silent argdo set nu | write"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(expected));
    }
}

#[test]
fn indented_put_completes_after_a_line_address() {
    let mut e = editor();
    input(&mut e, ":2ip\t");
    assert_eq!(e.command_line(), Some("2iput"));
}

#[test]
fn multiple_command_matches_cycle_through_the_original_prefix() {
    let mut e = editor();
    input(&mut e, ":se");
    for want in ["set", "setfiletype", "setglobal", "setlocal", "se", "set"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn empty_command_completion_starts_with_sorted_punctuation() {
    let mut e = editor();
    input(&mut e, ":");
    for want in ["!", "#", "&"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn completion_replaces_only_the_prefix_before_the_cursor_and_edits_reset_the_cycle() {
    let mut e = editor();
    input(&mut e, ":wrXYZ");
    for _ in 0..3 {
        e.handle(Event::Key(Key::Left));
    }
    input(&mut e, "\t");
    assert_eq!(e.command_line(), Some("writeXYZ"));
    assert_eq!(e.command_line_cursor_column(), 6);
    input(&mut e, "\x1b:se\tX\t");
    assert_eq!(e.command_line(), Some("setX"));
}
#[test]
fn comments_and_substitute_patterns_take_literal_tabs_but_invalid_commands_do_not() {
    for (prefix, want) in [
        ("\"wr", "\"wr\t\t"),
        ("s/a|wr", "s/a|wr\t\t"),
        ("zzz | wr", "zzz | wr"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t\t"));
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn set_option_names_preserve_catalog_order_boolean_prefixes_and_aliases() {
    let mut e = editor();
    input(&mut e, ":set nu ");
    for want in ["set nu all", "set nu termcap", "set nu aleph"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
    for (prefix, want) in [
        ("set nonu", "set nonumber"),
        ("set invnu", "set invnumber"),
        ("set ar", "set arabic"),
        ("set ai", "set autoindent"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn set_option_name_wildcards_cycle_through_alias_matches_and_the_original_pattern() {
    let mut e = editor();
    input(&mut e, ":set *fm*");
    for want in [
        "set errorformat",
        "set foldmarker",
        "set foldminlines",
        "set grepformat",
        "set *fm*",
    ] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(want));
    }
}

#[test]
fn set_option_name_wildcards_preserve_the_prefix_and_match_terminal_names() {
    for (prefix, want) in [
        ("set nu | set sh**fla", "set nu | set shellcmdflag"),
        ("setlocal inv*wrap*", "setlocal invwrap"),
        ("set noinv*wrap", "set noinvwrap"),
        ("setglobal *quote", "setglobal quoteescape"),
        ("set no*report", "set no*report"),
        ("set sh*flag=", "set sh*flag=\t"),
        ("set *_Co", "set t_Co"),
        ("set t_*", "set t_AB"),
        ("set <t_*c", "set <t_bc>"),
        ("set *F12", "set <F12>"),
        ("set <f*", "set <F1>"),
        ("set <F*>", "set <F*>\t"),
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want), "{prefix}");
    }
}

#[test]
fn set_option_name_wildcards_obey_magic_ignorecase_and_smartcase() {
    for (settings, prefix, want) in [
        ("nomagic", "sh*flag", "sh*flag"),
        ("ignorecase", "SH*FLAG", "shellcmdflag"),
        ("ignorecase smartcase", "SH*FLAG", "SH*FLAG"),
        ("noignorecase", "SH*FLAG", "SH*FLAG"),
    ] {
        let mut e = editor();
        e.execute_ex(&format!("set {settings}"));
        input(&mut e, &format!(":set {prefix}\t"));
        assert_eq!(
            e.command_line(),
            Some(format!("set {want}").as_str()),
            "{settings} {prefix}"
        );
    }
}

#[test]
fn unfinished_terminal_names_use_the_vim_completion_pattern() {
    for (settings, prefix, want) in [
        ("", "set <F?*", "set <F1>"),
        ("", "setlocal <[fu]*", "setlocal <Up>"),
        ("", "setglobal <F.2", "setglobal <F12>"),
        ("", "set nu | set <F[12]", "set nu | set <F1>"),
        ("", "set <F\\?2", "set <F12>"),
        ("", "set <[t]_[c]?", "set <t_cd>"),
        ("", "set <F1$", "set <F1$"),
        ("", "set <[z-a]", "set <[z-a]"),
        (
            "",
            "set <ThisKeyDoesNotExist>",
            "set <ThisKeyDoesNotExist>\t",
        ),
        ("", "set no<F?*", "set no<F?*"),
        ("nomagic", "set <F?*", "set <F?*"),
        ("ignorecase", "set <T_?O", "set <t_Co>"),
        ("ignorecase smartcase", "set <T_?O", "set <T_?O"),
        ("ignorecase smartcase", "set <[fU]*", "set <Up>"),
    ] {
        let mut e = editor();
        if !settings.is_empty() {
            e.execute_ex(&format!("set {settings}"));
        }
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want), "{settings} {prefix}");
    }
}

#[test]
fn unavailable_bracketed_termcodes_leave_completion_keys_as_input() {
    for (input_keys, expected) in [
        (":set <t_zz>\t\t", "set <t_zz>\t\t"),
        (":setglobal <t_Co>=\t", "setglobal <t_Co>=\t"),
        (":setlocal <t_*c>\x04", "setlocal <t_*c>\x04"),
        (":set t_zz=\t", "set t_zz="),
    ] {
        let mut e = editor();
        input(&mut e, input_keys);
        assert_eq!(e.command_line(), Some(expected), "{input_keys:?}");
    }
}

#[test]
fn control_l_inserts_the_common_prefix_and_restarts_the_candidate_order() {
    let mut e = editor();
    input(&mut e, ":se\x0c");
    assert_eq!(e.command_line(), Some("set"));
    input(&mut e, "\t\t");
    assert_eq!(e.command_line(), Some("setfiletype"));
    input(&mut e, "\x0c");
    assert_eq!(e.command_line(), Some("setfiletype"));
    input(&mut e, "\t");
    assert_eq!(e.command_line(), Some("set"));
    input(&mut e, "\x0c\x10");
    assert_eq!(e.command_line(), Some("setlocal"));
}

#[test]
fn control_l_keeps_the_suffix_and_inserts_a_literal_in_other_contexts() {
    let mut e = editor();
    input(&mut e, ":seTAIL");
    for _ in 0..4 {
        e.handle(Event::Key(Key::Left));
    }
    input(&mut e, "\x0c");
    assert_eq!(e.command_line(), Some("setTAIL"));

    input(&mut e, "\x1b:set nu=\x0c");
    assert_eq!(e.command_line(), Some("set nu=\x0c"));
    input(&mut e, "\x1b:set <t_zz>\t\x0c");
    assert_eq!(e.command_line(), Some("set <t_zz>\t\x0c"));
}

#[test]
fn control_a_inserts_all_candidates_and_releases_the_cycle() {
    let mut e = editor();
    e.execute_ex("set wildmenu");
    input(&mut e, ":old\x1b:se\t\t\x01");
    assert_eq!(e.command_completion_menu().unwrap().selected, Some(1));
    e.handle(Event::Key(Key::Right));
    assert_eq!(e.command_line(), Some("set setfiletype setglobal setlocal"));
    input(&mut e, "\x10");
    assert_eq!(e.command_line(), Some("old"));
}

#[test]
fn control_a_keeps_existing_suffixes_and_literal_contexts() {
    let mut e = editor();
    input(&mut e, ":seTAIL");
    for _ in 0..4 {
        e.handle(Event::Key(Key::Left));
    }
    input(&mut e, "\x01");
    assert_eq!(
        e.command_line(),
        Some("set setfiletype setglobal setlocalTAIL")
    );
    input(&mut e, "\x1b:set nu=\x01");
    assert_eq!(e.command_line(), Some("set nu=\x01"));
    input(&mut e, "\x1b:set nonexistent\x01");
    assert_eq!(e.command_line(), Some("set nonexistent"));
}

#[test]
fn wildmenu_restores_laststatus_when_a_completion_cycle_is_discarded() {
    let mut e = editor();
    e.execute_ex("set wildmenu ls=0");
    assert_eq!(e.option("ls"), Some(&OptionValue::Int(0)));

    input(&mut e, ":se\t");
    assert_eq!(e.option("ls"), Some(&OptionValue::Int(2)));
    input(&mut e, "\x1b");
    assert_eq!(e.option("ls"), Some(&OptionValue::Int(0)));

    input(&mut e, ":se\t\x01\x1b");
    assert_eq!(e.option("ls"), Some(&OptionValue::Int(2)));
    input(&mut e, ":se\t\x1b");
    assert_eq!(e.option("ls"), Some(&OptionValue::Int(0)));
}

#[test]
fn cancelling_and_starting_another_command_discards_the_previous_cycle() {
    let mut e = editor();
    input(&mut e, ":se\t\t");
    assert_eq!(e.command_line(), Some("setfiletype"));
    e.handle(Event::Interrupt);
    input(&mut e, ":se\t");
    assert_eq!(e.command_line(), Some("set"));
}

#[test]
fn shift_tab_starts_at_the_last_candidate_and_reverses_an_active_cycle() {
    let backtab = Key::from_terminal_code(*b"kB", 0);
    let mut e = editor();
    input(&mut e, ":se");
    for (key, want) in [
        (backtab, "setlocal"),
        (backtab, "setglobal"),
        (Key::Char('\t'), "setlocal"),
    ] {
        e.handle(Event::Key(key));
        assert_eq!(e.command_line(), Some(want));
    }
    e.handle(Event::Interrupt);
    input(&mut e, ":se\t");
    for (key, want) in [
        (backtab, "se"),
        (backtab, "setlocal"),
        (Key::Char('\t'), "se"),
    ] {
        e.handle(Event::Key(key));
        assert_eq!(e.command_line(), Some(want));
    }
}

#[test]
fn control_next_previous_use_active_matches_and_unique_matches_release_history() {
    let mut e = editor();
    input(&mut e, ":se\t");
    for (key, want) in [
        (Key::Char('\x0e'), "setfiletype"),
        (Key::Char('\x10'), "set"),
        (Key::Char('\x10'), "se"),
    ] {
        e.handle(Event::Key(key));
        assert_eq!(e.command_line(), Some(want));
    }
    e.handle(Event::Interrupt);
    input(&mut e, ":old\x1b:wr\t\x10");
    assert_eq!(e.command_line(), Some("old"));
}

#[test]
fn ignorecase_and_smartcase_control_command_and_setting_name_matches() {
    use rv_engine::OptionValue;
    for (ic, scs, prefix, want) in [
        (false, false, "WR", "WR"),
        (true, false, "WR", "write"),
        (true, true, "WR", "WR"),
        (false, false, "set NU", "set NU"),
        (true, false, "set NU", "set number"),
        (true, true, "set NU", "set NU"),
    ] {
        let mut e = editor();
        e.set_option("ignorecase", OptionValue::Bool(ic)).unwrap();
        e.set_option("smartcase", OptionValue::Bool(scs)).unwrap();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(want), "{ic}/{scs} {prefix}");
    }
}

#[test]
fn current_numeric_values_complete_after_assignment_operators_and_use_the_requested_scope() {
    for command in ["set", "setlocal", "setglobal"] {
        for operator in ["=", ":", "+=", "^=", "-="] {
            let mut e = editor();
            e.execute_ex("setglobal sw=7 | setlocal sw=5");
            let prefix = format!("{command} sw{operator}");
            input(&mut e, &format!(":{prefix}\t"));
            let value = if command == "setglobal" { 7 } else { 5 };
            assert_eq!(e.command_line(), Some(format!("{prefix}{value}").as_str()));
        }
    }
}

#[test]
fn every_declared_typed_option_completes_its_default_value() {
    // Captured with Vim 8.2.3995 at 80×24. fileencodings and backspace use our documented defaults.
    // The quickfix options (errorfile ... shellpipe) were captured with Vim 9.1.
    let defaults = [
        ("ambiwidth", "single"),
        ("backspace", "indent,eol,start"),
        ("cpoptions", "aABceFs"),
        ("errorfile", r#"errors.err"#),
        (
            "errorformat",
            r#"%*[^\"]\"%f\"%*\\D%l:\ %m,\"%f\"%*\\D%l:\ %m,%-Gg%\\?make[%*\\d]:\ ***\ [%f:%l:%m,%-Gg%\\?make:\ ***\ [%f:%l:%m,%-G%f:%l:\ (Each\ undeclared\ identifier\ is\ reported\ only\ once,%-G%f:%l:\ for\ each\ function\ it\ appears\ in.),%-GIn\ file\ included\ from\ %f:%l:%c:,%-GIn\ file\ included\ from\ %f:%l:%c\\,,%-GIn\ file\ included\ from\ %f:%l:%c,%-GIn\ file\ included\ from\ %f:%l,%-G%*[\ ]from\ %f:%l:%c,%-G%*[\ ]from\ %f:%l:,%-G%*[\ ]from\ %f:%l\\,,%-G%*[\ ]from\ %f:%l,%f:%l:%c:%m,%f(%l):%m,%f:%l:%m,\"%f\"\\,\ line\ %l%*\\D%c%*[^\ ]\ %m,%D%*\\a[%*\\d]:\ Entering\ directory\ %*[`']%f',%X%*\\a[%*\\d]:\ Leaving\ directory\ %*[`']%f',%D%*\\a:\ Entering\ directory\ %*[`']%f',%X%*\\a:\ Leaving\ directory\ %*[`']%f',%DMaking\ %*\\a\ in\ %f,%f\|%l\|\ %m"#,
        ),
        ("fileencoding", ""),
        ("fileencodings", "utf-8,cp932,euc-jp,latin1"),
        ("fileformat", "unix"),
        ("fileformats", "unix,dos"),
        ("filetype", ""),
        ("grepformat", r#"%f:%l:%m,%f:%l%m,%f\ \ %l%m"#),
        ("grepprg", r#"grep\ -n\ $*\ /dev/null"#),
        ("history", "50"),
        ("isfname", "@,48-57,/,.,-,_,+,,,#,$,%,~,="),
        ("isident", "@,48-57,_,192-255"),
        ("laststatus", "1"),
        ("makeprg", r#"make"#),
        ("maxmapdepth", "1000"),
        ("modelines", "5"),
        ("nrformats", "bin,octal,hex"),
        ("numberwidth", "4"),
        ("paragraphs", r"IPLPPPQPP\ TPHPLIPpLpItpplpipbp"),
        ("pastetoggle", ""),
        ("report", "2"),
        ("scroll", "11"),
        ("sections", r"SHNHH\ HUnhsh"),
        ("shiftwidth", "8"),
        ("shell", "/bin/sh"),
        ("shellcmdflag", "-c"),
        ("shellpipe", r#"2>&1\|\ tee"#),
        ("shellquote", ""),
        ("shellredir", ">%s\\ 2>&1"),
        ("shellxescape", ""),
        ("shellxquote", ""),
        ("shortmess", "filnxtToOS"),
        ("showtabline", "1"),
        ("softtabstop", "0"),
        ("suffixes", ".bak,~,.o,.h,.info,.swp,.obj"),
        ("tabstop", "8"),
        ("textwidth", "0"),
        ("timeoutlen", "1000"),
        ("ttimeoutlen", "-1"),
        ("viminfo", "'100,<50,s10,h"),
        ("viminfofile", ""),
        ("wildchar", "<Tab>"),
        ("wildcharm", "0"),
        ("wildignore", ""),
        ("wildmode", "full"),
        ("wrapmargin", "0"),
    ];
    let definitions: Vec<_> = OPTION_DEFS
        .iter()
        .filter(|definition| !matches!(definition.default, OptionValue::Bool(_)))
        .collect();
    assert_eq!(definitions.len(), defaults.len());

    let mut e = editor();
    e.handle(Event::Resize { cols: 80, rows: 24 });
    for definition in definitions {
        let (_, local) = defaults
            .iter()
            .find(|(name, _)| *name == definition.name)
            .unwrap_or_else(|| panic!("missing default for {}", definition.name));
        for name in [Some(definition.name), definition.short]
            .into_iter()
            .flatten()
        {
            for command in ["set", "setlocal", "setglobal"] {
                let value = if definition.name == "scroll" && command == "setglobal" {
                    "0"
                } else {
                    local
                };
                for operator in ["=", ":", "+=", "^=", "-="] {
                    let prefix = format!("{command} {name}{operator}");
                    input(&mut e, &format!(":{prefix}\t"));
                    assert_eq!(
                        e.command_line(),
                        Some(format!("{prefix}{value}").as_str()),
                        "{prefix}"
                    );
                    input(&mut e, "\x1b");
                }
            }
        }
    }
}
#[test]
fn current_string_values_escape_set_syntax_and_leave_the_suffix_at_the_cursor() {
    let mut e = editor();
    e.set_option(
        "srr",
        rv_engine::OptionValue::Str("a b\\c\"d|e\t日本語".into()),
    )
    .unwrap();
    input(&mut e, ":set srr=tail");
    for _ in 0..4 {
        e.handle(Event::Key(Key::Left));
    }
    input(&mut e, "\t");
    assert_eq!(
        e.command_line(),
        Some("set srr=a\\ b\\\\c\\\"d\\|e\\\t日本語tail")
    );
    assert_eq!(e.command_line_cursor_column(), 31);
}
#[test]
fn empty_current_value_is_a_unique_candidate_and_the_next_tab_uses_the_new_context() {
    let mut e = editor();
    input(&mut e, ":set shq=\t\t");
    assert_eq!(e.command_line(), Some("set shq="));
    input(&mut e, "\x1b:set report=\t\t");
    assert_eq!(e.command_line(), Some("set report=2\t"));
}
#[test]
fn option_assignments_with_no_completion_context_take_literal_tabs() {
    for prefix in [
        "set report=2",
        "set nu=",
        "set nonu=",
        "set nonexistent=",
        "set ambw=single",
    ] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(e.command_line(), Some(format!("{prefix}\t").as_str()));
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(format!("{prefix}\t\t").as_str()));
    }
    let mut e = editor();
    input(&mut e, ":set invreport=\t");
    assert_eq!(e.command_line(), Some("set invreport="));
}
#[test]
fn option_value_completion_after_a_bar_uses_the_current_values_without_executing_the_prefix() {
    let mut e = editor();
    input(&mut e, ":set report=9 | set report=\t");
    assert_eq!(e.command_line(), Some("set report=9 | set report=2"));
    assert_eq!(e.option("report"), Some(&rv_engine::OptionValue::Int(2)));
}

#[test]
fn expanding_current_values_shorten_home_and_escape_without_changing_the_option() {
    let mut e = editor();
    e.set_home_directory(Some("/tmp/completion-home".into()));
    let value = rv_engine::OptionValue::Str("/tmp/completion-home/a b".into());
    e.set_option("shell", value.clone()).unwrap();
    input(&mut e, ":set sh=\t");
    assert_eq!(e.command_line(), Some("set sh=~/a\\ b"));
    assert_eq!(e.option("shell"), Some(&value));
}
#[test]
fn completed_string_syntax_roundtrips_when_executed() {
    let mut e = editor();
    let value = rv_engine::OptionValue::Str("a b\\c\"d|e\t日本語".into());
    e.set_option("srr", value.clone()).unwrap();
    input(&mut e, ":set srr=\t\r");
    assert_eq!(e.option("srr"), Some(&value));
    assert_eq!(e.message(), None);
}

#[test]
fn a_configured_completion_character_is_literal_in_mapping_rhs() {
    for prefix in [
        "cnoremap x ",
        "cnoremap <buffer> <silent> x ",
        "cno x one",
        "map! x ",
    ] {
        let mut e = editor();
        e.execute_ex("set wc=90");
        input(&mut e, &format!(":{prefix}Z"));
        assert_eq!(
            e.command_line(),
            Some(format!("{prefix}Z").as_str()),
            "{prefix}"
        );
    }
}

/// The command names offered for `:{prefix}`.
fn command_matches(prefix: &str) -> Vec<String> {
    use rv_engine::{CommandLineCompletion, ExHandler};
    match rv_ex::Executor.complete_command_line(&editor(), prefix) {
        CommandLineCompletion::Matches { matches, .. } => {
            matches.iter().map(|m| m.as_str().to_owned()).collect()
        }
        other => panic!("{prefix}: {other:?}"),
    }
}

#[test]
fn every_command_in_the_table_completes_from_its_full_name() {
    for command in rv_ex::COMMANDS {
        if !command.name.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        assert!(
            command_matches(command.name)
                .iter()
                .any(|m| m == command.name),
            "{}",
            command.name
        );
    }
}

#[test]
fn editor_commands_complete_without_changing_vims_command_list() {
    assert_eq!(
        command_matches("lspdiag"),
        ["lspdiagnext", "lspdiagnostics", "lspdiagprev"]
    );
    assert_eq!(command_matches("lsph"), ["lsphover"]);
    // Vim has no command starting with "lsp"; shorter prefixes list only
    // Vim's commands, as the reference does.
    assert!(command_matches("l").iter().all(|m| !m.starts_with("lsp")));
    assert_eq!(command_matches("ls"), ["ls"]);
}

#[test]
fn wildmenu_completes_palette_and_cycles_theme_names_in_both_directions() {
    let mut e = editor();
    input(&mut e, ":set wildmenu\r:pa\t");
    assert_eq!(e.command_line(), Some("palette"));
    input(&mut e, "\x1b:colo sol\t");
    assert_eq!(e.command_line(), Some("colo solarized-dark"));
    let menu = e.command_completion_menu().unwrap();
    assert_eq!(menu.matches.len(), 2);
    assert_eq!(menu.selected, Some(0));
    input(&mut e, "\t");
    assert_eq!(e.command_line(), Some("colo solarized-light"));
    e.handle(Event::Key(Key::from_terminal_code(*b"kB", 0)));
    assert_eq!(e.command_line(), Some("colo solarized-dark"));
    input(&mut e, "\r");
    assert_eq!(e.syntax_colors().scheme(), "solarized-dark");
    assert!(e.command_completion_menu().is_none());
    input(&mut e, ":set nowildmenu\r:pa\t");
    assert_eq!(e.command_line(), Some("packadd"));
    assert!(e.command_completion_menu().is_none());
}
