use rv_ex::{AddressBase, BarPolicy, RangeSpec, Separator, parse_line, resolve_command};

#[test]
fn native_command_abbreviations_keep_their_existing_meanings() {
    // Vim's fullcommand() resolves these prefixes.
    for (short, name) in [
        ("w", "write"),
        ("q", "quit"),
        ("wq", "wq"),
        ("e", "edit"),
        ("r", "read"),
        ("d", "delete"),
        ("m", "move"),
        ("co", "copy"),
        ("t", "t"),
        ("y", "yank"),
        ("s", "substitute"),
        ("g", "global"),
        ("v", "vglobal"),
        ("norm", "normal"),
        ("se", "set"),
        ("ea", "earlier"),
        ("lat", "later"),
        ("undol", "undolist"),
        ("b", "buffer"),
        ("sb", "sbuffer"),
        ("ar", "args"),
        ("argu", "argument"),
        ("arga", "argadd"),
        ("argd", "argdelete"),
        ("n", "next"),
        ("N", "Next"),
        ("prev", "previous"),
        ("fir", "first"),
        ("rew", "rewind"),
        ("la", "last"),
        ("sp", "split"),
        ("vs", "vsplit"),
        ("tabnew", "tabnew"),
        ("tabn", "tabnext"),
        ("tabp", "tabprevious"),
        ("tabN", "tabNext"),
        ("rec", "recover"),
        ("p", "print"),
        ("!", "!"),
        ("map", "map"),
        ("no", "noremap"),
        ("unm", "unmap"),
        ("u", "undo"),
        ("un", "undo"),
        ("und", "undo"),
        ("mapc", "mapclear"),
        ("nm", "nmap"),
        ("nn", "nnoremap"),
        ("nun", "nunmap"),
        ("nmapc", "nmapclear"),
        ("vm", "vmap"),
        ("vn", "vnoremap"),
        ("vu", "vunmap"),
        ("vmapc", "vmapclear"),
        ("smap", "smap"),
        ("snor", "snoremap"),
        ("sunm", "sunmap"),
        ("smapc", "smapclear"),
        ("xm", "xmap"),
        ("xn", "xnoremap"),
        ("xu", "xunmap"),
        ("xmapc", "xmapclear"),
        ("om", "omap"),
        ("ono", "onoremap"),
        ("ou", "ounmap"),
        ("omapc", "omapclear"),
        ("im", "imap"),
        ("ino", "inoremap"),
        ("iu", "iunmap"),
        ("imapc", "imapclear"),
        ("cm", "cmap"),
        ("cno", "cnoremap"),
        ("cu", "cunmap"),
        ("cmapc", "cmapclear"),
    ] {
        assert_eq!(resolve_command(short).unwrap().name, name, "{short}");
        assert_eq!(resolve_command(name).unwrap().name, name);
    }
    for unsupported in ["setx", "Write", ""] {
        assert!(resolve_command(unsupported).is_none(), "{unsupported}");
    }
}

#[test]
fn splits_a_range_name_force_and_unicode_filename_without_executing() {
    let commands = parse_line(": 2,$write! 日本 語.txt").unwrap();
    let command = &commands[0];
    assert_eq!(command.command.name, "write");
    assert!(command.force);
    assert_eq!(command.arguments, "日本 語.txt");
    let RangeSpec::Addresses {
        addresses,
        separators,
    } = &command.range
    else {
        panic!()
    };
    assert_eq!(addresses[0].base, AddressBase::Line(2));
    assert_eq!(addresses[1].base, AddressBase::Last);
    assert_eq!(separators, &[Separator::Comma]);
}

#[test]
fn file_command_boundaries_follow_ex_quoting() {
    for command in ["edit", "read", "write", "wq", "quit", "edit ++ff=unix +1"] {
        let input = format!("{command} name\nset nu");
        let (parsed, tail) = rv_ex::parse_next(&input).unwrap().unwrap();
        assert_eq!(parsed.terminator, Some('\n'), "{input:?}");
        assert!(parsed.arguments.ends_with("name"), "{parsed:?}");
        assert_eq!(tail, "set nu");
    }
    let (parsed, tail) = rv_ex::parse_next(r"edit name\\|tail|set nu")
        .unwrap()
        .unwrap();
    assert_eq!(parsed.arguments, r"name\\|tail");
    assert_eq!(tail, "set nu");
}

#[test]
fn retains_whole_default_and_address_only_ranges() {
    assert_eq!(parse_line("%y").unwrap()[0].range, RangeSpec::Whole);
    assert_eq!(parse_line("y").unwrap()[0].range, RangeSpec::Default);
    let line = &parse_line("42").unwrap()[0];
    assert_eq!(line.command.name, "print");
    let RangeSpec::Addresses { addresses, .. } = &line.range else {
        panic!()
    };
    assert_eq!(addresses[0].base, AddressBase::Line(42));
}

#[test]
fn parses_mark_search_offsets_and_semicolon_without_resolving_positions() {
    let commands = parse_line("'<+2;/日\\/本/- d a").unwrap();
    let RangeSpec::Addresses {
        addresses,
        separators,
    } = &commands[0].range
    else {
        panic!()
    };
    assert_eq!(addresses[0].base, AddressBase::Mark('<'));
    assert_eq!(addresses[0].offset, 2);
    assert_eq!(
        addresses[1].base,
        AddressBase::Search {
            pattern: "日\\/本",
            forward: true
        }
    );
    assert_eq!(addresses[1].offset, -1);
    assert_eq!(separators, &[Separator::Semicolon]);
    assert_eq!(commands[0].arguments, "a");
}

#[test]
fn omitted_addresses_mean_current_and_offsets_accumulate() {
    let commands = parse_line(",+2-1- d").unwrap();
    let RangeSpec::Addresses { addresses, .. } = &commands[0].range else {
        panic!()
    };
    assert_eq!(addresses.len(), 2);
    assert_eq!(addresses[0].base, AddressBase::Current);
    assert_eq!(addresses[1].base, AddressBase::Current);
    assert_eq!(addresses[1].offset, 0);
}

#[test]
fn ordinary_bars_split_and_escaped_bars_stay_in_the_argument() {
    let commands = parse_line(r"w a\|b | set nu | q!").unwrap();
    assert_eq!(commands.len(), 3);
    assert_eq!(commands[0].arguments, r"a\|b");
    assert_eq!(commands[1].command.name, "set");
    assert!(commands[2].force);
    assert_eq!(commands[0].command.bar_policy, BarPolicy::Split);
}

#[test]
fn normal_global_vglobal_and_shell_own_the_remaining_bars() {
    for (line, name, argument) in [
        ("normal! iA|B", "normal", "iA|B"),
        ("g/x/d|y", "global", "/x/d|y"),
        ("v/x/normal x|y", "vglobal", "/x/normal x|y"),
        ("!printf x | cat", "!", "printf x | cat"),
        ("r !printf x | cat", "read", "!printf x | cat"),
        ("r!printf x | cat", "read", "printf x | cat"),
        ("w !cat | cat", "write", "!cat | cat"),
    ] {
        let commands = parse_line(line).unwrap();
        assert_eq!(commands.len(), 1, "{line}");
        assert_eq!(commands[0].command.name, name);
        assert_eq!(commands[0].arguments, argument);
    }
}

#[test]
fn substitute_fields_protect_bars_and_a_leading_bar_starts_a_tail() {
    for (line, expected) in [
        (r"s/a|b/x|y/g | set nu", r"/a|b/x|y/g "),
        (r"s/a\/b/x\|y/ | set nu", r"/a\/b/x\|y/ "),
    ] {
        let commands = parse_line(line).unwrap();
        assert_eq!(commands.len(), 2, "{line}");
        assert_eq!(commands[0].arguments, expected);
        assert_eq!(commands[1].command.name, "set");
    }
    // Native treats the initial bar as a command separator, not a delimiter.
    let original = r"s|a|b||set nu";
    let (command, remaining) = rv_ex::parse_next(original).unwrap().unwrap();
    assert_eq!(command.arguments, "");
    assert_eq!(remaining, "a|b||set nu");
    assert!(parse_line(original).is_err()); // append is outside the MVP table
}

#[test]
fn empty_and_comment_lines_do_not_invent_commands() {
    for line in ["", "  ", ":", "\"comment", ": \" comment"] {
        assert!(parse_line(line).unwrap().is_empty());
    }
}

#[test]
fn malformed_external_input_is_an_error_instead_of_a_panic_or_approximation() {
    for line in [
        "frobnicate",
        "999999999999999999999999d",
        "/missing d",
        "'!d",
        ".+999999999999999999999999d",
    ] {
        assert!(parse_line(line).is_err(), "{line}");
    }
}

#[test]
fn normal_preserves_trailing_space_as_a_key_and_maps_preserve_quotes() {
    let normal = parse_line("normal! iX ").unwrap();
    assert_eq!(normal[0].arguments, "iX ");
    let mapping = parse_line("nmap x \"ap | set nu \" comment | q!").unwrap();
    assert_eq!(mapping.len(), 2);
    assert_eq!(mapping[0].arguments, "x \"ap ");
    assert_eq!(mapping[1].arguments, "nu");
}

#[test]
fn substitute_bang_is_a_delimiter_and_read_bang_is_force_syntax() {
    let commands = parse_line("s!a!b! | r!echo x").unwrap();
    assert!(!commands[0].force);
    assert_eq!(commands[0].arguments, "!a!b! ");
    assert!(commands[1].force);
    assert_eq!(commands[1].arguments, "echo x");
}

#[test]
fn incremental_parsing_exposes_the_success_before_a_later_error() {
    let (first, remaining) = rv_ex::parse_next("d | unsupported").unwrap().unwrap();
    assert_eq!(first.command.name, "delete");
    assert!(rv_ex::parse_next(remaining).is_err());
    assert_eq!(parse_line("w 日本 | unsupported").unwrap_err().offset, 11);
}

#[test]
fn escaped_trailing_spaces_are_filename_characters() {
    for (input, argument) in [
        ("w path\\ ", "path\\ "),
        ("w path\\   | q", "path\\ "),
        ("w path\u{16} ", "path\u{16} "),
    ] {
        assert_eq!(parse_line(input).unwrap()[0].arguments, argument);
    }
}

#[test]
fn substitute_preserves_unterminated_replacement_space_and_scans_collections() {
    let commands = parse_line("s/a/  ").unwrap();
    assert_eq!(commands[0].arguments, "/a/  ");
    let commands = parse_line("s/[a/|]/x|y/ | set nu").unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].arguments, "/[a/|]/x|y/ ");
    assert_eq!(commands[1].command.name, "set");
}

#[test]
fn a_leading_bar_after_substitute_separates_the_next_command() {
    let commands = parse_line("s | set nu").unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].arguments, "");
    assert_eq!(commands[1].command.name, "set");
}

#[test]
fn literal_mapping_arguments_keep_trailing_rhs_whitespace() {
    let commands = parse_line("nmap a b |nmap b x").unwrap();
    assert_eq!(commands[0].arguments, "a b ");
    assert_eq!(commands[1].arguments, "b x");
}
