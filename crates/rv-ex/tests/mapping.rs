use rv_engine::{Editor, Effect, Event, Key, QueuedKey};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(e: &mut Editor, keys: &str) {
    let keys = keys
        .chars()
        .map(|c| {
            QueuedKey::typed(match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                _ => Key::Char(c),
            })
        })
        .collect();
    let effects = e.handle(Event::Input(keys));
    finish_input(e, effects);
}
fn finish_input(e: &mut Editor, mut effects: Vec<Effect>) {
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
}
#[test]
fn normal_multikey_mapping_expands_before_the_command_parser() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Qq 2x\rQq");
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn ex_silent_defines_and_queries_without_changing_mapping_attributes() {
    let mut e = editor("abcdef");
    e.execute_ex("silent nnoremap Q x");
    assert_eq!(e.message(), None);
    let definitions = e.mapping_listing_in_scope(
        rv_engine::MappingScope::Global,
        &[rv_engine::MappingMode::Normal],
    );
    assert_eq!(definitions.len(), 1);
    assert!(!definitions[0].remap);
    e.execute_ex("silent nmap Q | set report?");
    assert_eq!(e.message(), Some("  report=2"));
    input(&mut e, "Q");
    assert_eq!(e.buffer().text(), "bcdef");
    e.execute_ex("silent nunmap Q");
    assert!(
        e.mapping_definitions(rv_engine::MappingMode::Normal)
            .is_empty()
    );
    e.execute_ex("silent nnoremap Q :visible");
    input(&mut e, "Q");
    assert_eq!(e.command_line(), Some("visible"));
}

#[test]
fn ex_silent_bang_suppresses_mapping_errors_and_preserves_the_tail() {
    let mut e = editor("abcdef");
    e.execute_ex("silent nunmap Z | set number");
    assert_eq!(e.message(), Some("E31: No such mapping"));
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    e.execute_ex("silent! nunmap Z | set number");
    assert_eq!(e.message(), None);
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    e.execute_ex("nmap Q x");
    e.execute_ex("silent! nmap <unique> Q l | set nonumber");
    assert_eq!(e.message(), None);
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    input(&mut e, "Q");
    assert_eq!(e.buffer().text(), "bcdef");
    e.execute_ex("silent nmapclear");
    assert!(
        e.mapping_definitions(rv_engine::MappingMode::Normal)
            .is_empty()
    );
}

#[test]
fn ex_silent_normal_keeps_nested_mapping_errors_silent() {
    let mut e = editor("abcdef");
    input(
        &mut e,
        ":nmap Q :nunmap Z<Bar>set number<CR>\r:silent! normal Q\r",
    );
    assert_eq!(e.message(), None);
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn silent_normal_keeps_the_visible_outer_command_and_places_inner_errors() {
    for (rhs, modifier, expected) in [
        ("nmap Q", "silent", ":silent normal Q"),
        ("nunmap Z", "silent", ":silent nE31: No such mapping"),
        (
            "nunmap Z<Bar>set number",
            "silent",
            ":silent normal Q    E31: No such mapping",
        ),
        ("nunmap Z<Bar>set number", "silent!", ":silent! normal Q"),
        ("1p<Bar>nunmap Z", "silent", "E31: No such mapping"),
    ] {
        let mut e = editor("first\nlast");
        input(
            &mut e,
            &format!(":nmap Q :{rhs}<CR>\r:{modifier} normal Q\r"),
        );
        let visible = e.presentation_message().map(str::to_owned).or_else(|| {
            e.completed_command_line_echo()
                .map(|echo| echo.physical_text())
        });
        assert_eq!(visible.as_deref(), Some(expected), "{rhs}, {modifier}");
        assert_eq!(e.buffer().text(), "first\nlast");
    }
}

#[test]
fn silent_normal_places_errors_at_wrapped_columns() {
    let mut e = editor("first\nlast");
    input(
        &mut e,
        &format!(
            ":nmap Q :nunmap Z<Bar>set {}number<CR>\r:silent normal Q\r",
            " ".repeat(79)
        ),
    );
    assert_eq!(
        e.presentation_message(),
        Some(":silent normal Q   E31: No such mapping")
    );

    for (padding, scroll) in [(65, 1), (70, 1), (100, 1), (145, 2), (210, 2), (330, 4)] {
        let mut e = editor("first\nlast");
        input(
            &mut e,
            &format!(
                ":nmap Q :nunmap Z<CR>\r:silent normal {}Q\r",
                " ".repeat(padding)
            ),
        );
        let report = e.history_output().expect("wrapped error waits for Enter");
        assert_eq!(report.minimum_scroll(), scroll, "{padding}");
        let lines = report.message_lines().unwrap();
        assert_eq!(lines[0].text(), "E31: No such mapping");
        assert_eq!(lines[0].display(), ":silent nE31: No such mapping");
        input(&mut e, "\r");
        assert!(!e.command_needs_response());
    }
}

#[test]
fn ex_silent_mapping_keeps_prior_output_until_enter() {
    for (modifier, last) in [("silent", "E31: No such mapping"), ("silent!", "last")] {
        let mut e = editor("first\nlast");
        input(&mut e, &format!(":1p | {modifier} nunmap Z | 2p\r"));
        let output = e.history_output().expect("combined mapping output");
        assert_eq!(output.raw_lines(), &["first", last]);
        input(&mut e, "\r");
        assert!(!e.command_needs_response());
        assert_eq!(e.buffer().text(), "first\nlast");
    }
}
#[test]
fn recursive_and_nonrecursive_definitions_choose_whether_to_remap_rhs() {
    for (command, expected) in [("nmap", "bcdef"), ("nnoremap", "abcdef")] {
        let mut e = editor("abcdef");
        input(&mut e, &format!(":nmap l x\r:{command} Q l\rQ"));
        assert_eq!(e.buffer().text(), expected, "{command}");
    }
}
#[test]
fn insert_operator_and_command_mappings_use_separate_tries() {
    let mut e = editor("one two");
    input(&mut e, ":nmap Q x\r:imap Q Z\riQ\x1b");
    assert_eq!(e.buffer().text(), "Zone two");
    let mut e = editor("one two");
    input(&mut e, ":omap w e\rdw");
    assert_eq!(e.buffer().text(), " two");
    let mut e = editor("x y");
    input(&mut e, ":cmap Q x\r:s/Q/Z/\r");
    assert_eq!(e.buffer().text(), "Z y");
}
#[test]
fn mapped_rhs_shares_undo_and_macro_records_original_lhs() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Q xx\rqaQq");
    assert_eq!(e.buffer().text(), "cdef");
    assert_eq!(
        e.register(rv_engine::RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "Q"
    );
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "abcdef");
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "cdef");
}
#[test]
fn remap_attributes_and_confirmation_bypass_are_preserved() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Q x\r:normal! Q\r");
    assert_eq!(e.buffer().text(), "abcdef");
    input(&mut e, ":normal Q\r");
    assert_eq!(e.buffer().text(), "bcdef");
    let mut e = editor("xx");
    input(&mut e, ":nmap y n\r:s/x/Z/gc\ryq");
    assert_eq!(e.buffer().text(), "Zx");
}

#[test]
fn generic_visual_mapping_can_use_the_native_x_delete_alias() {
    let mut e = editor("one two\nthree");
    input(&mut e, ":map a x | nmap a l\rva");
    assert_eq!(e.buffer().text(), "ne two\nthree");
    assert_eq!(e.cursor(), (0, 1));
}

#[test]
fn mapped_record_stop_excludes_the_triggering_lhs_only_for_the_first_rhs_key() {
    for (lhs, rhs, typed, recorded) in [
        ("Q", "q", "qaxQ", "x"),
        ("QQ", "q", "qaxQQ", "x"),
        ("Q", "xq", "qaxQ", "xQ"),
        ("λ", "q", "qaxλ", "x"),
    ] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":nmap {lhs} {rhs}\r{typed}"));
        assert_eq!(
            e.register(rv_engine::RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .as_str(),
            recorded,
            "{lhs} -> {rhs}"
        );
    }
}

#[test]
fn record_stop_removes_all_lhs_input_consumed_before_the_first_returned_key() {
    for (setup, typed, recorded) in [
        ("nmap Q <Nop>", "qaQq", ""),
        ("nmap Q <Nop>|nmap S q", "qaxQS", "x"),
        ("nmap Q W|nmap Wx q", "qaxQx", "x"),
    ] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":{setup}\r{typed}"));
        assert_eq!(
            e.register(rv_engine::RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .as_str(),
            recorded,
            "{setup}"
        );
    }
}
#[test]
fn maxmapdepth_rejects_a_chain_when_it_reaches_the_configured_limit() {
    for (maximum, chain, expected) in [
        (1, "nmap l x", "lone x two"),
        (2, "nmap l x", "one x two"),
        (2, "nmap l Q|nmap Q x", "lone x two"),
    ] {
        let mut e = editor("lone x two");
        input(&mut e, &format!(":set mmd={maximum}\r:{chain}\rl"));
        assert_eq!(e.buffer().text(), expected, "{maximum}: {chain}");
    }
}

#[test]
fn recursive_mapping_failure_keeps_the_pending_operator_for_the_next_key() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":set mmd=5|omap Q W|omap W Q\rdQx");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
}

#[test]
fn escape_cancels_a_visual_text_object_argument_and_keeps_the_selection() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":xmap Q i<Esc>|nmap l x\rvQl");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
    assert_eq!(e.cursor(), (0, 1));
    assert!(matches!(e.mode(), rv_engine::Mode::Visual { .. }));
}

#[test]
fn visual_ex_normal_uses_the_selection_range_before_resolving_mappings() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":set mmd=5|nmap Q W|nmap W Q\rvll:normal Q\rd");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
    assert_eq!(e.mode(), rv_engine::Mode::Normal);
}

#[test]
fn unsimplified_control_digits_do_not_alias_ascii_control_bytes() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":nmap <C-8> x\r\x18");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
    assert_eq!(
        e.mapping_definitions(rv_engine::MappingMode::Normal).len(),
        1
    );
}

#[test]
fn meta_mapping_has_separate_physical_and_simplified_aliases() {
    for key in [Key::Alt('a'), Key::Char('á')] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, ":nmap <M-a> x\r");
        e.handle(Event::Key(key));
        assert_eq!(e.buffer().text(), "one x two\nthree", "{key:?}");
    }
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":imap Q <M-a>\riQ\x1b");
    assert_eq!(e.buffer().text(), "álone x two\nthree");
}

#[test]
fn ex_timeout_options_control_mapping_and_terminal_timer_effects() {
    use std::time::Duration;
    let mut e = editor("abcdef");
    input(&mut e, ":set tm=80 ttm=20|nmap QQ x\r");
    let effects = e.handle(Event::Key(Key::Char('Q')));
    assert!(effects.iter().any(|effect| matches!(effect, Effect::SetTimer { after, .. } if *after == Duration::from_millis(80))), "{effects:?}");
    e.handle(Event::Key(Key::Char('\x03')));
    let effects = e.handle(Event::TerminalKey(Key::Escape));
    assert!(effects.iter().any(|effect| matches!(effect, Effect::SetTimer { after, .. } if *after == Duration::from_millis(20))), "{effects:?}");
}

#[test]
fn insert_uses_the_character_of_unsimplified_modifier_rhs_keys() {
    for (rhs, expected) in [
        ("<C-8>", "8"),
        ("<C-Space>", " "),
        ("<C-2>", "2"),
        ("<M-λ>", "λ"),
    ] {
        let mut e = editor("abc");
        input(&mut e, &format!(":imap Q {rhs}\riQ\x1b"));
        assert_eq!(e.buffer().text(), format!("{expected}abc"), "{rhs}");
        input(&mut e, "u.");
        assert_eq!(e.buffer().text(), format!("{expected}abc"), "repeat {rhs}");
    }
}

#[test]
fn unsimplified_modifier_keys_keep_their_normal_operator_and_command_meanings() {
    for (setup, keys, expected, cursor) in [
        ("nmap Q <C-8>x", "Q", "wo\nthree", (0, 0)),
        ("nmap Q <C-2>x", "Q", "ne x two\nthree", (0, 0)),
        ("nmap Q <C-Space>", "Q", "lone x two\nthree", (0, 5)),
        ("omap Q <C-Space>", "dQ", "x two\nthree", (0, 0)),
        ("cmap Q <C-8>x", ":s/l/Q/\r", "8xone x two\nthree", (0, 0)),
    ] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":{setup}\r{keys}"));
        assert_eq!(e.buffer().text(), expected, "{setup}");
        assert_eq!(e.cursor(), cursor, "{setup}");
    }
}

#[test]
fn mapping_query_lists_shorter_definitions_that_prefix_the_requested_keys() {
    let mut e = editor("abc");
    input(&mut e, ":nmap a x\r:nmap ab\r");
    assert_eq!(e.message(), Some("n  a             x"));
}

#[test]
fn recording_register_argument_uses_the_character_of_a_modifier_key() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":nmap Q q<C-8>xq\rQ");
    assert_eq!(e.buffer().text(), "one x two\nthree");
    assert_eq!(
        e.register(rv_engine::RegisterName::new('8').unwrap())
            .unwrap()
            .text
            .as_str(),
        ""
    );
}

#[test]
fn dot_replays_control_space_as_space_but_preserves_a_literal_word_motion() {
    for (keys, expected) in [("dQu.", "-b c.d"), ("dWu.", "c.d")] {
        let mut e = editor("a-b c.d");
        input(&mut e, &format!(":omap Q <C-Space>\r{keys}"));
        assert_eq!(e.buffer().text(), expected, "{keys}");
    }
}

#[test]
fn unicode_c1_characters_are_literal_mapping_arguments_when_typed() {
    let mut e = editor("abc");
    let lhs = "\u{80}".repeat(12);
    input(&mut e, &format!(":nmap {lhs} x\r{lhs}"));
    assert_eq!(e.buffer().text(), "bc");
}

#[test]
fn nowait_obeys_native_entry_order_and_shared_mode_reuse() {
    for (setup, expected) in [
        ("nmap <nowait> a x|nmap ab 2x", "cdef"),
        ("nmap ab 2x|nmap <nowait> a x", "bcdef"),
        ("nmap a x|nmap ab 2x|nmap <nowait> a x", "cdef"),
        ("map a x|nmap ab 2x|nmap <nowait> a x", "bcdef"),
        ("nmap a x|nmap ab 2x|map <nowait> a x", "cdef"),
        ("nmap a x|vmap a y|nmap ab 2x|map <nowait> a x", "cdef"),
    ] {
        let mut e = editor("abcdef");
        input(&mut e, &format!(":{setup}\r"));
        assert!(e.message().is_none(), "{setup}: {:?}", e.message());
        input(&mut e, "a");
        input(&mut e, "b");
        assert_eq!(e.buffer().text(), expected, "{setup}");
    }
}

#[test]
fn nowait_still_chooses_the_longest_full_mapping_in_available_input() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap ab 2x|nmap <nowait> a x\r");
    input(&mut e, "ab");
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn unique_creates_a_definition_and_rejects_replacing_it() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap <unique> Q x\rQ");
    assert_eq!(e.buffer().text(), "bcdef");
    input(&mut e, ":nmap <unique> Q l\r");
    assert!(e.message().is_some());
    input(&mut e, "Q");
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn special_and_unmap_attributes_are_recognized_before_the_lhs() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap <special> Q <Space>\rQ");
    assert_eq!(e.cursor(), (0, 1));
    for attribute in ["<nowait>", "<unique>", "<special>"] {
        let mut e = editor("abcdef");
        input(&mut e, &format!(":nmap Q x|nunmap {attribute} Q\rQ"));
        assert_eq!(e.buffer().text(), "abcdef", "{attribute}");
        assert!(
            e.mapping_definitions(rv_engine::MappingMode::Normal)
                .is_empty()
        );
    }
}

#[test]
fn buffer_local_exact_mapping_shadows_global_and_unmap_reveals_it() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Q l|nmap <buffer> Q x\rQ");
    assert_eq!(e.buffer().text(), "bcdef");
    input(&mut e, ":nunmap <buffer> Q\r0Q");
    assert_eq!(e.buffer().text(), "bcdef");
    assert_eq!(e.cursor(), (0, 1));
}

#[test]
fn invalid_unmap_and_mapclear_report_native_errors_and_stop_the_tail() {
    for (definition, command, expected) in [
        ("nmap Q x", "nunmap Z", "E31: No such mapping"),
        ("nmap Q x", "nunmap <buffer> Q", "E31: No such mapping"),
        (
            "nmap <buffer> Q x",
            "nunmap <buffer> Z",
            "E31: No such mapping",
        ),
        ("nmap Q x", "nunmap", "E474: Invalid argument"),
        (
            "nmap <buffer> Q x",
            "nunmap <buffer>",
            "E474: Invalid argument",
        ),
        ("nmap Q x", "nmapclear Q", "E474: Invalid argument"),
        (
            "nmap <buffer> Q x",
            "nmapclear <buffer> Q",
            "E474: Invalid argument",
        ),
    ] {
        let mut e = editor("abcdef");
        assert!(e.execute_ex(definition).is_empty());
        input(&mut e, "ll");
        assert!(e.execute_ex(&format!("{command}|set number")).is_empty());
        assert_eq!(e.message(), Some(expected), "{command}");
        assert!(e.message_keeps_text_cursor());
        assert_eq!(e.cursor(), (0, 2));
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        input(&mut e, "0Q");
        assert_eq!(e.buffer().text(), "bcdef");
    }
}

#[test]
fn mapping_commands_validate_the_internal_lhs_size_before_listing_or_mutating() {
    let mut e = editor("abcdef");
    let valid = "Q".repeat(50);
    let oversized = "Q".repeat(51);
    assert!(e.execute_ex(&format!("nmap {valid} x")).is_empty());
    assert_eq!(e.message(), None);
    for command in [
        format!("nmap {oversized} x"),
        format!("nmap {oversized}"),
        format!("nunmap {oversized}"),
    ] {
        assert!(e.execute_ex(&command).is_empty(), "{command}");
        assert_eq!(e.message(), Some("E474: Invalid argument"), "{command}");
        assert!(e.message_keeps_text_cursor());
        assert_eq!(
            e.mapping_definitions(rv_engine::MappingMode::Normal).len(),
            1
        );
    }
    input(&mut e, &valid);
    assert_eq!(e.buffer().text(), "bcdef");
}

#[test]
fn unique_mapping_conflicts_report_the_scope_and_internal_lhs() {
    for (definitions, attempt, expected) in [
        (
            "nmap Q x",
            "nmap <unique> Q y",
            "E227: mapping already exists for Q",
        ),
        (
            "nmap <buffer> Q x",
            "nmap <buffer> <unique> Q y",
            "E227: mapping already exists for Q",
        ),
        (
            "nmap Q x|nmap <buffer> Q x",
            "nmap <buffer> <unique> Q y",
            "E225: global mapping already exists for Q",
        ),
        (
            "nmap 日Ā x",
            "nmap <unique> 日Ā y",
            "E227: mapping already exists for 日Ā<fe>X",
        ),
        (
            "nmap <C-A> x",
            "nmap <unique> <C-A> y",
            "E227: mapping already exists for ^A",
        ),
        (
            "nmap <C-F2> x",
            "nmap <unique> <C-F2> y",
            "E227: mapping already exists for <80><fc>^D<80>k2",
        ),
    ] {
        let mut e = editor("abcdef");
        assert!(e.execute_ex(definitions).is_empty(), "{definitions}");
        assert!(e.execute_ex(&format!("{attempt}|set number")).is_empty());
        assert_eq!(e.message(), Some(expected), "{attempt}");
        assert!(e.message_keeps_text_cursor());
        assert_eq!(
            e.option("number"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}

#[test]
fn unique_mapping_can_install_the_simplified_alias_before_the_primary_conflict() {
    let mut e = editor("abcdef");
    e.execute_ex("nmap <C-A> x");
    e.execute_ex("nunmap \x01");
    assert_eq!(e.message(), None);
    e.execute_ex("nmap <unique> <C-A> l");
    assert_eq!(
        e.message(),
        Some("E227: mapping already exists for <80><fc>^DA")
    );
    input(&mut e, "\x01");
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.buffer().text(), "abcdef");
}

#[test]
fn a_wrapped_unique_mapping_error_waits_without_running_later_commands() {
    let mut e = editor("abcdef");
    e.handle(Event::Resize { cols: 80, rows: 24 });
    let lhs = "Q".repeat(50);
    e.execute_ex(&format!("nmap {lhs} x"));
    assert!(
        e.execute_ex(&format!("nmap <unique> {lhs} y|set number"))
            .is_empty()
    );
    let output = e.history_output().expect("wrapped error");
    assert_eq!(
        output.raw_lines(),
        &[format!("E227: mapping already exists for {lhs}")]
    );
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
}

#[test]
fn local_complete_mapping_waits_for_a_longer_global_prefix_unless_nowait() {
    for (attribute, first) in [("", "abcdef"), ("<nowait>", "bcdef")] {
        let mut e = editor("abcdef");
        input(
            &mut e,
            &format!(":nmap QQ 2x|nmap <buffer> {attribute} Q x\r"),
        );
        assert!(e.message().is_none(), "{:?}", e.message());
        input(&mut e, "Q");
        assert_eq!(e.buffer().text(), first, "{attribute}");
        input(&mut e, "Q");
        assert_eq!(e.buffer().text(), "cdef", "{attribute}");
    }
}

#[test]
fn mapclear_only_clears_the_requested_scope() {
    for (scope, expected, cursor) in [("", "abcdef", (0, 1)), ("<buffer>", "bcdef", (0, 0))] {
        let mut e = editor("abcdef");
        input(
            &mut e,
            &format!(":nmap Q x|nmap <buffer> Q l|nmapclear {scope}\r"),
        );
        assert!(e.message().is_none(), "{:?}", e.message());
        input(&mut e, "Q");
        assert_eq!(e.buffer().text(), expected, "{scope}");
        assert_eq!(e.cursor(), cursor, "{scope}");
    }
}

#[test]
fn local_unique_checks_global_but_global_unique_can_coexist_with_local() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap <buffer> <unique> Q x|nmap <unique> Q l\r");
    assert!(e.message().is_none(), "{:?}", e.message());
    input(&mut e, "Q");
    assert_eq!(e.buffer().text(), "bcdef");
    input(&mut e, ":nunmap <buffer> Q\r0Q");
    assert_eq!(e.cursor(), (0, 1));
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Q x|nmap <buffer> <unique> Q l\r");
    assert!(e.message().is_some());
    input(&mut e, "Q");
    assert_eq!(e.buffer().text(), "bcdef");
}

#[test]
fn buffer_mapping_query_excludes_global_definitions() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap W x|nmap <buffer> Q l\r:nmap <buffer>\r");
    let message = e.message().unwrap();
    assert!(message.contains('Q'), "{message}");
    assert!(!message.contains('W'), "{message}");
}

#[test]
fn silent_mapping_keeps_the_full_logical_command_through_visible_edits() {
    let mut e = editor("abcdef");
    input(
        &mut e,
        ":nmap <silent> Q :SILENT|cmap <silent> R <BS><BS>\rQ",
    );
    assert_eq!(e.command_line(), Some("SILENT"));
    input(&mut e, "X\x7fYRZ");
    assert_eq!(e.command_line(), Some("SILENZ"));
    input(&mut e, "\x1b");
    assert_eq!(e.command_line(), None);
    assert_eq!(e.buffer().text(), "abcdef");
}

#[test]
fn mapped_ex_change_is_available_to_a_following_typed_ex_undo() {
    for attribute in ["", "<silent> "] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":nmap {attribute}Q :s/o/Z/<CR>\rQ"));
        assert_eq!(e.buffer().text(), "lZne x two\nthree", "{attribute}");
        input(&mut e, ":u\r");
        assert_eq!(e.buffer().text(), "lone x two\nthree", "{attribute}");
    }
}

#[test]
fn script_mapping_does_not_remap_ordinary_keys_and_is_listed_with_ampersand() {
    for command in ["nmap", "nnoremap"] {
        let mut e = editor("abcdef");
        input(&mut e, &format!(":nmap l x|{command} <script> Q l\rQ"));
        assert_eq!(e.buffer().text(), "abcdef", "{command}");
        assert_eq!(e.cursor(), (0, 1), "{command}");
        input(&mut e, ":nmap Q\r");
        assert!(e.message().unwrap().contains('&'), "{:?}", e.message());
        input(&mut e, ":nmap Q l\rQ");
        assert_eq!(e.buffer().text(), "acdef", "{command}");
    }
}

#[test]
fn vmap_membership_splits_from_xmap_without_reusing_the_old_nowait_order() {
    for (setup, expected) in [
        ("vmap Q l|xmap QQ 3l|xmap <nowait> Q l", "def\nnext"),
        ("xmap Q l|xmap QQ 3l|xmap <nowait> Q l", "ef\nnext"),
        ("vmap Q l|vmap QQ 3l|xmap <nowait> Q l", "def\nnext"),
        ("xmap Q l|vmap QQ 3l|vmap <nowait> Q l", "ef\nnext"),
        ("map Q l|xmap QQ 3l|xmap <nowait> Q l", "def\nnext"),
        ("map Q l|xmap QQ 3l|vmap <nowait> Q l", "def\nnext"),
    ] {
        let mut e = editor("abcdef\nnext");
        input(&mut e, &format!(":{setup}\r"));
        assert!(e.message().is_none(), "{setup}: {:?}", e.message());
        for c in "vQQd".chars() {
            input(&mut e, &c.to_string());
        }
        assert_eq!(e.buffer().text(), expected, "{setup}");
    }
}

#[test]
fn visual_only_clear_preserves_select_membership_for_unique_checks() {
    for (setup, expected, duplicate) in [
        (
            "vmap l x|xunmap l|vnoremap <unique> l 2l",
            "cdef\nnext",
            true,
        ),
        (
            "vmap <buffer> l x|xunmap <buffer> l|vnoremap <buffer> <unique> l 2l",
            "cdef\nnext",
            true,
        ),
        (
            "vmap l x|xmapclear|vnoremap <unique> l 2l",
            "cdef\nnext",
            true,
        ),
        (
            "vmap l x|vmapclear|vnoremap <unique> l 2l",
            "def\nnext",
            false,
        ),
        (
            "vmap l x|xunmap l|xnoremap <unique> l 2l",
            "def\nnext",
            false,
        ),
        (
            "vmap l x|xunmap l|vnoremap <buffer> <unique> l 2l",
            "cdef\nnext",
            true,
        ),
        (
            "vmap <buffer> l x|xunmap <buffer> l|vnoremap <unique> l 2l",
            "def\nnext",
            false,
        ),
    ] {
        let mut e = editor("abcdef\nnext");
        input(&mut e, &format!(":{setup}\r"));
        assert_eq!(
            e.message().is_some(),
            duplicate,
            "{setup}: {:?}",
            e.message()
        );
        input(&mut e, "vld");
        assert_eq!(e.buffer().text(), expected, "{setup}");
    }
}

#[test]
fn a_select_lhs_prevents_generic_unmap_from_deleting_another_visual_rhs() {
    for (setup, expected) in [
        ("vmap l x|xunmap l|xmap h l|unmap l", "cdef\nnext"),
        (
            "vmap <buffer> l x|xunmap <buffer> l|xmap <buffer> h l|unmap <buffer> l",
            "cdef\nnext",
        ),
    ] {
        let mut e = editor("abcdef\nnext");
        input(&mut e, &format!(":{setup}\rvhd"));
        assert_eq!(e.buffer().text(), expected, "{setup}");
    }
}

#[test]
fn query_groups_shared_modes_and_keeps_a_select_only_entry_visible() {
    for (setup, query, mode) in [
        ("vmap Q x", "vmap", "v"),
        ("vmap Q x|xunmap Q", "vmap", "s"),
        ("map Q x", "map", ""),
        ("map! Q x", "map!", "!"),
    ] {
        let mut e = editor("abcdef");
        input(&mut e, &format!(":{setup}\r:{query}\r"));
        let message = e.message().unwrap();
        assert_eq!(message.lines().count(), 1, "{setup}: {message}");
        assert_eq!(
            message.split_once('Q').unwrap().0.trim(),
            mode,
            "{setup}: {message}"
        );
    }
}

#[test]
fn cpoptions_b_controls_quoting_for_definition_and_unmap() {
    use rv_engine::{MappingMode, MappingScope};
    let mut e = editor("abc");
    for command in ["set cpo-=B", r"nmap a\ b x", r"nmap d\<Up> i\<Up><Esc>"] {
        e.execute_ex(command);
    }
    let mappings = e.mapping_listing_in_scope(MappingScope::Global, &[MappingMode::Normal]);
    let chars = |text: &str| text.chars().map(Key::Char).collect::<Vec<_>>();
    assert!(
        mappings
            .iter()
            .any(|m| m.lhs == chars("a b") && m.rhs == chars("x"))
    );
    let mut rhs = chars("i<Up>");
    rhs.push(Key::Escape);
    assert!(
        mappings
            .iter()
            .any(|m| m.lhs == chars("d<Up>") && m.rhs == rhs)
    );
    e.execute_ex(r"nunmap a\ b");
    assert!(e.message().is_none());
    assert!(
        !e.mapping_listing_in_scope(MappingScope::Global, &[MappingMode::Normal])
            .iter()
            .any(|m| m.lhs == chars("a b"))
    );
}

#[test]
fn mapping_bars_follow_the_current_cpoptions() {
    use rv_engine::{MappingMode, MappingScope};
    let rhs = |e: &rv_engine::Editor, name| {
        e.mapping_definitions_in_scope(MappingScope::Global, MappingMode::Normal)
            .into_iter()
            .find(|(lhs, _, _)| *lhs == [Key::Char(name)])
            .map(|(_, rhs, _)| rhs)
            .unwrap()
    };
    let chars = |text: &str| text.chars().map(Key::Char).collect::<Vec<_>>();
    let mut e = editor("abc");
    let effects = e.execute_ex(r"nmap Q x\\|y|normal! l");
    finish_input(&mut e, effects);
    assert_eq!(rhs(&e, 'Q'), chars(r"x\|y"));
    assert_eq!(e.cursor(), (0, 1));

    e.execute_ex(r"set cpo-=B | nmap Q x\\|y");
    assert_eq!(rhs(&e, 'Q'), chars("x|y"));

    let effects = e.execute_ex(r"set cpo+=bB | nmap Q x\|normal! l");
    finish_input(&mut e, effects);
    assert_eq!(rhs(&e, 'Q'), chars("x\\"));
    assert_eq!(e.cursor(), (0, 2));

    e.execute_ex("nmap Q x\x16|y");
    assert_eq!(rhs(&e, 'Q'), chars("x|y"));
}

#[test]
fn mapping_line_breaks_and_mapclear_comments_use_ex_boundaries() {
    use rv_engine::{MappingMode, MappingScope};
    let mut e = editor("abc");
    let effects = e.execute_ex("nmap Q x\nnormal! l");
    finish_input(&mut e, effects);
    assert_eq!(e.cursor(), (0, 1));
    let mappings = e.mapping_definitions_in_scope(MappingScope::Global, MappingMode::Normal);
    assert!(mappings.contains(&(vec![Key::Char('Q')], vec![Key::Char('x')], true)));
    e.execute_ex("nmapclear \" remove the mappings | normal! l");
    assert!(
        e.mapping_definitions_in_scope(MappingScope::Global, MappingMode::Normal)
            .is_empty()
    );
    assert_eq!(e.cursor(), (0, 1));
}

#[test]
fn cpoptions_less_than_is_overridden_by_the_special_attribute() {
    use rv_engine::{MappingMode, MappingScope};
    let mut e = editor("abc");
    for command in [
        "set cpo+=<",
        "nmap <silent><Up> <Down>",
        "nmap <special><Up> <Down>",
    ] {
        e.execute_ex(command);
    }
    let mappings = e.mapping_listing_in_scope(MappingScope::Global, &[MappingMode::Normal]);
    let chars = |text: &str| text.chars().map(Key::Char).collect::<Vec<_>>();
    assert!(
        mappings
            .iter()
            .any(|m| m.lhs == chars("<Up>") && m.rhs == chars("<Down>"))
    );
    assert!(
        mappings
            .iter()
            .any(|m| m.lhs == [Key::Up] && m.rhs == [Key::Down])
    );
}
