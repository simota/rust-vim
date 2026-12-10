//! `:highlight` lists, changes, links and clears the syntax groups.

use rv_core::HighlightKind;
use rv_engine::{Editor, Event, Key, MessageStyle, SyntaxStyle};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("text".into()).with_ex_handler(Rc::new(Executor))
}

fn output(editor: &Editor) -> Vec<String> {
    match editor.history_output() {
        Some(output) => output.lines().iter().map(ToString::to_string).collect(),
        None => editor.message().into_iter().map(str::to_owned).collect(),
    }
}

fn listed(editor: &mut Editor, command: &str) -> String {
    editor.execute_ex(command);
    let lines = output(editor).join("\n");
    editor.handle(Event::Key(Key::Char('\r')));
    lines
}

fn style(editor: &Editor, kind: HighlightKind) -> SyntaxStyle {
    editor.syntax_colors().style(kind)
}

#[test]
fn a_group_is_listed_with_its_sample_drawn_in_its_own_style() {
    let mut e = editor();
    e.execute_ex("highlight Comment");
    assert_eq!(output(&e), ["Comment        xxx ctermfg=8"]);

    let mut e = editor();
    e.execute_ex("hi");
    let line = &e.history_output().unwrap().message_lines().unwrap()[0];
    assert_eq!(line.highlights().len(), 1);
    assert_eq!(line.highlights()[0].display, 15..18);
    assert_eq!(
        line.highlights()[0].style,
        MessageStyle::Syntax(HighlightKind::Comment)
    );
    let all = output(&e);
    assert_eq!(all.len(), HighlightKind::ALL.len());
    assert_eq!(all[0], "Comment        xxx ctermfg=8");
    assert!(all.contains(&"Number         xxx links to Constant".to_owned()));
    assert!(all.contains(&"Operator       xxx cleared".to_owned()));
    assert!(all.contains(&"Title          xxx cterm=bold ctermfg=5".to_owned()));
}

#[test]
fn settings_replace_the_group_colors_and_ask_for_a_full_redraw() {
    let mut e = editor();
    let generation = e.screen_redraw_generation();
    e.execute_ex("hi comment ctermfg=Blue CTERM=bold,italic ctermbg=236 guifg=#0000ff gui=NONE");
    assert_eq!(e.message(), None);
    assert_ne!(e.screen_redraw_generation(), generation);
    let comment = style(&e, HighlightKind::Comment);
    assert_eq!(comment.foreground, Some(12));
    assert_eq!(comment.background, Some(236));
    assert!(comment.cterm.bold() && comment.cterm.italic());
    assert!(!comment.cterm.underline() && !comment.cterm.reverse());
    e.execute_ex("hi Comment");
    assert_eq!(
        output(&e),
        ["Comment        xxx cterm=bold,italic ctermfg=12 ctermbg=236 guifg=#0000ff"]
    );

    let generation = e.screen_redraw_generation();
    e.execute_ex("hi Comment");
    assert_eq!(e.screen_redraw_generation(), generation);
    e.execute_ex("hi Comment ctermbg=NONE cterm=NONE term=reverse,undercurl");
    let comment = style(&e, HighlightKind::Comment);
    assert_eq!(comment.background, None);
    assert_eq!(comment.cterm, Default::default());
    assert!(comment.term.reverse() && comment.term.underline());
}

#[test]
fn links_follow_the_target_until_the_group_gets_its_own_settings() {
    let mut e = editor();
    e.execute_ex("hi Constant ctermfg=1");
    assert_eq!(style(&e, HighlightKind::Number).foreground, Some(1));
    assert_eq!(style(&e, HighlightKind::Boolean).foreground, Some(1));

    e.execute_ex("hi link Number String");
    assert_eq!(
        style(&e, HighlightKind::Number),
        style(&e, HighlightKind::String)
    );
    e.execute_ex("hi Number ctermfg=3");
    assert_eq!(style(&e, HighlightKind::Number).foreground, Some(3));
    e.execute_ex("hi Number");
    assert_eq!(output(&e), ["Number         xxx ctermfg=3"]);

    e.execute_ex("hi link Number String");
    assert_eq!(
        e.message(),
        Some("E414: Group has settings, highlight link ignored")
    );
    e.execute_ex("hi! link Number String");
    assert_eq!(style(&e, HighlightKind::Number).foreground, Some(2));
    e.execute_ex("hi link Number NONE");
    assert_eq!(style(&e, HighlightKind::Number), SyntaxStyle::default());

    e.execute_ex("hi link Label Label2");
    e.execute_ex("hi link Label2 Label");
    assert_eq!(style(&e, HighlightKind::Label), SyntaxStyle::default());
}

#[test]
fn clear_restores_defaults_or_empties_one_group() {
    let mut e = editor();
    e.execute_ex("hi Comment ctermfg=1");
    e.execute_ex("hi link Number String");
    e.execute_ex("hi clear");
    assert_eq!(style(&e, HighlightKind::Comment).foreground, Some(8));
    assert_eq!(
        style(&e, HighlightKind::Number),
        style(&e, HighlightKind::Constant)
    );

    e.execute_ex("hi clear Keyword");
    assert_eq!(style(&e, HighlightKind::Keyword), SyntaxStyle::default());
    assert_eq!(listed(&mut e, "hi Keyword"), "Keyword        xxx cleared");
    e.execute_ex("hi clear Number");
    assert_eq!(
        listed(&mut e, "hi Number"),
        "Number         xxx links to Constant"
    );
}

#[test]
fn default_settings_do_not_override_what_the_user_set() {
    let mut e = editor();
    e.execute_ex("hi default Keyword ctermfg=4");
    assert_eq!(style(&e, HighlightKind::Keyword).foreground, Some(4));
    e.execute_ex("hi Keyword ctermfg=1");
    e.execute_ex("hi default Keyword ctermfg=4");
    e.execute_ex("hi default link Keyword String");
    assert_eq!(style(&e, HighlightKind::Keyword).foreground, Some(1));
}

#[test]
fn other_group_names_are_kept_and_listed() {
    let mut e = editor();
    e.execute_ex("hi MyGroup ctermfg=Red guibg='light blue'");
    assert_eq!(e.message(), None);
    assert_eq!(
        listed(&mut e, "hi mygroup"),
        "MyGroup        xxx ctermfg=9 guibg=light blue"
    );
    e.execute_ex("hi link VeryLongGroupName.x Comment");
    assert_eq!(
        listed(&mut e, "hi VeryLongGroupName.x"),
        "VeryLongGroupName.x xxx links to Comment"
    );
}

#[test]
fn invalid_arguments_report_vim_errors_and_change_nothing() {
    for (command, error) in [
        ("hi Nope", "E411: Highlight group not found: Nope"),
        ("hi Comment ctermfg", "E416: Missing equal sign: ctermfg"),
        ("hi Comment ctermfg=", "E417: Missing argument: ctermfg="),
        ("hi Comment blink=1", "E423: Illegal argument: blink=1"),
        ("hi Comment cterm=blink", "E418: Illegal value: blink"),
        (
            "hi Comment ctermfg=1 ctermbg=pink",
            "E421: Color name or number not recognized: ctermbg=pink",
        ),
        (
            "hi Comment ctermfg=-1",
            "E421: Color name or number not recognized: ctermfg=-1",
        ),
        (
            "hi Comment guibg='light blue",
            "E475: Invalid argument: guibg='light blue",
        ),
        (
            "hi default",
            "E412: Not enough arguments: \":highlight link \"",
        ),
        (
            "hi link Comment",
            "E412: Not enough arguments: \":highlight link Comment\"",
        ),
        (
            "hi link Comment String Type",
            "E413: Too many arguments: \":highlight link Comment String Type\"",
        ),
    ] {
        let mut e = editor();
        e.execute_ex(command);
        assert_eq!(e.message(), Some(error), "{command}");
        assert_eq!(
            style(&e, HighlightKind::Comment).foreground,
            Some(8),
            "{command}"
        );
    }
}

#[test]
fn silent_highlight_lists_nothing() {
    let mut e = editor();
    e.execute_ex("silent hi Comment");
    assert!(output(&e).is_empty());
    assert_eq!(e.message(), None);
    e.execute_ex("silent hi Comment ctermfg=1");
    assert_eq!(style(&e, HighlightKind::Comment).foreground, Some(1));
}

#[test]
fn the_sample_starts_at_column_15_after_at_least_one_space() {
    let mut e = editor();
    for (name, want) in [
        ("Abcdefghijklm", "Abcdefghijklm  xxx ctermfg=1"),
        ("Abcdefghijklmn", "Abcdefghijklmn xxx ctermfg=1"),
        ("Abcdefghijklmno", "Abcdefghijklmno xxx ctermfg=1"),
    ] {
        e.execute_ex(&format!("hi {name} ctermfg=1"));
        assert_eq!(listed(&mut e, &format!("hi {name}")), want);
    }
}

#[test]
fn an_unusual_group_name_warns_and_the_group_is_still_set() {
    let mut e = editor();
    e.execute_ex("hi Bad/Name ctermfg=1");
    assert_eq!(e.message(), Some("W18: Invalid character in group name"));
    assert_eq!(
        listed(&mut e, "hi Bad/Name"),
        "Bad/Name       xxx ctermfg=1"
    );
    e.execute_ex("hi link Bad?Link Comment");
    assert_eq!(e.message(), Some("W18: Invalid character in group name"));
    assert_eq!(
        listed(&mut e, "hi Bad?Link"),
        "Bad?Link       xxx links to Comment"
    );
    e.execute_ex("hi Good_Name.x-y ctermfg=1");
    assert_eq!(e.message(), None);
    e.execute_ex("hi At@Sign ctermfg=1");
    assert_eq!(e.message(), Some("W18: Invalid character in group name"));
}

#[test]
fn a_new_group_exists_even_when_its_settings_are_rejected() {
    let mut e = editor();
    e.execute_ex("hi Fresh ctermfg=-1");
    assert_eq!(
        e.message(),
        Some("E421: Color name or number not recognized: ctermfg=-1")
    );
    assert_eq!(listed(&mut e, "hi Fresh"), "Fresh          xxx cleared");
}

#[test]
fn clearing_an_unknown_group_creates_it_cleared() {
    let mut e = editor();
    e.execute_ex("hi clear Nope");
    assert_eq!(e.message(), None);
    assert_eq!(listed(&mut e, "hi Nope"), "Nope           xxx cleared");
}

#[test]
fn a_color_number_is_its_leading_digits_and_only_palette_numbers_are_drawn() {
    let mut e = editor();
    e.execute_ex("hi Comment ctermfg=255");
    assert_eq!(style(&e, HighlightKind::Comment).foreground, Some(255));
    e.execute_ex("hi Comment ctermfg=256 ctermbg=65536");
    assert_eq!(e.message(), None);
    assert_eq!(style(&e, HighlightKind::Comment).foreground, None);
    assert_eq!(style(&e, HighlightKind::Comment).background, None);
    assert_eq!(
        listed(&mut e, "hi Comment"),
        "Comment        xxx ctermfg=256 ctermbg=65536"
    );
    e.execute_ex("hi Comment ctermfg=12x");
    assert_eq!(style(&e, HighlightKind::Comment).foreground, Some(12));
}

/// Numbers Vim 9.1 lists for `:hi X ctermfg={name}` with 't_Co' at 8, 16,
/// 88 and 256; at 8 colors a bright name also sets `cterm=bold`.
#[test]
fn color_names_take_the_number_vim_uses_for_the_terminals_color_count() {
    let rows: [(&str, [&str; 4]); 6] = [
        (
            "DarkBlue",
            ["ctermfg=4", "ctermfg=4", "ctermfg=4", "ctermfg=4"],
        ),
        (
            "Brown",
            ["ctermfg=3", "ctermfg=3", "ctermfg=32", "ctermfg=130"],
        ),
        (
            "Gray",
            ["ctermfg=7", "ctermfg=7", "ctermfg=84", "ctermfg=248"],
        ),
        (
            "DarkGray",
            [
                "cterm=bold ctermfg=0",
                "ctermfg=8",
                "ctermfg=82",
                "ctermfg=242",
            ],
        ),
        (
            "LightBlue",
            [
                "cterm=bold ctermfg=4",
                "ctermfg=12",
                "ctermfg=43",
                "ctermfg=81",
            ],
        ),
        (
            "White",
            [
                "cterm=bold ctermfg=7",
                "ctermfg=15",
                "ctermfg=15",
                "ctermfg=15",
            ],
        ),
    ];
    for (column, colors) in ["8", "16", "88", "256"].into_iter().enumerate() {
        for (name, want) in rows {
            let mut e = editor();
            e.set_output_terminal_code(*b"Co", colors.as_bytes().to_vec());
            e.execute_ex(&format!("hi Sample ctermfg={name}"));
            assert_eq!(
                listed(&mut e, "hi Sample"),
                format!("Sample         xxx {}", want[column]),
                "{name} with {colors} colors"
            );
        }
    }

    let mut e = editor();
    e.set_output_terminal_code(*b"Co", b"8".to_vec());
    e.execute_ex("hi Sample ctermbg=LightRed");
    assert_eq!(listed(&mut e, "hi Sample"), "Sample         xxx ctermbg=1");
}
