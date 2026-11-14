use rv_engine::{
    Editor, Effect, Event, Key, Mode, OptionValue, Register, RegisterKind, RegisterName,
};

fn keys(editor: &mut Editor, text: &str) -> Vec<Effect> {
    text.chars()
        .flat_map(|c| {
            editor.handle(Event::Key(match c {
                '\x1b' => Key::Escape,
                '\r' => Key::Enter,
                c => Key::Char(c),
            }))
        })
        .collect()
}

#[test]
fn empty_visual_change_preserves_unnamed_and_small_delete_registers() {
    for (initial, prefix, expected, small) in [("end", "\"adiw", "end", ""), ("x", "x", "x", "x")] {
        let mut editor = Editor::with_text(initial.into());
        keys(&mut editor, prefix);
        let before = editor.registers();
        assert_eq!(editor.buffer().text(), "");
        assert!(!editor.buffer().is_empty_buffer());
        keys(&mut editor, "vcQ\x1b");
        assert_eq!(editor.buffer().text(), "Q");
        assert_eq!(editor.mode(), Mode::Normal);
        assert_eq!(editor.registers()["\""], [expected, "v"]);
        assert_eq!(editor.registers()["-"], before["-"]);
        assert_eq!(editor.registers()["-"][0], small);
    }
}

#[test]
fn empty_visual_change_preserves_explicit_target_and_black_hole_behavior() {
    for target in ['c', '_'] {
        let mut editor = Editor::with_text("end".into());
        editor.set_register(
            RegisterName::new('c').unwrap(),
            Register {
                text: "KEEP".into(),
                kind: RegisterKind::Charwise,
            },
        );
        keys(&mut editor, "\"adiw");
        let before = editor.registers();
        keys(&mut editor, &format!("v\"{target}cQ\x1b"));
        assert_eq!(editor.buffer().text(), "Q");
        for name in ["\"", "-", "a", "c"] {
            assert_eq!(editor.registers()[name], before[name], "{target} {name}");
        }
    }
}

#[test]
fn generated_case_9898_keeps_the_previous_named_delete_as_unnamed() {
    let mut editor = Editor::with_text("pre \"one two\" tail\nx (a(b)c) y\nend".into());
    editor.set_register(
        RegisterName::new('b').unwrap(),
        Register {
            text: "日x\nq".into(),
            kind: RegisterKind::Blockwise { width: 3 },
        },
    );
    keys(
        &mut editor,
        "\x1br日\x1b\x1bqaddq@a\x1b\x1b2viw\"ad\x1b\x1b2v3ki\"c\x1biQ\rZ\x1b\x1b\x1b\x1b",
    );
    assert_eq!(editor.buffer().text(), "Q\nZ");
    assert_eq!(editor.registers()["a"], ["end", "v"]);
    assert_eq!(editor.registers()["\""], ["end", "v"]);
    assert_eq!(editor.registers()["-"], ["", ""]);
    assert_eq!(editor.registers()["b"], ["日x\nq", "\x163"]);
}

#[test]
fn normal_empty_inclusive_change_still_records_an_empty_register() {
    let mut editor = Editor::with_text("end".into());
    keys(&mut editor, "\"adiwc$Q\x1b");
    assert_eq!(editor.buffer().text(), "Q");
    assert_eq!(editor.registers()["a"], ["end", "v"]);
    assert_eq!(editor.registers()["\""], ["", "v"]);
    assert_eq!(editor.registers()["-"], ["", "v"]);
}

#[test]
fn empty_visual_delete_and_yank_keep_their_distinct_register_rules() {
    for (op, expected) in [('d', ["end", "v"]), ('y', ["", "v"])] {
        let mut editor = Editor::with_text("end".into());
        keys(&mut editor, &format!("\"adiwv{op}"));
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(editor.registers()["\""], expected);
        assert_eq!(editor.registers()["-"], ["", ""]);
    }
}

#[test]
fn empty_visual_change_still_warns_readonly_without_clobbering_registers() {
    let mut editor = Editor::with_text("\n".into());
    keys(&mut editor, "G");
    for name in ['"', '-'] {
        editor.set_register(
            RegisterName::new(name).unwrap(),
            Register {
                text: "x".into(),
                kind: RegisterKind::Charwise,
            },
        );
    }
    assert!(!editor.is_modified());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let before = editor.registers();
    let effects = keys(&mut editor, "vc");
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(*request),
            _ => None,
        })
        .expect("readonly Visual change must still suspend");
    assert_eq!(editor.registers(), before);
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.mode(), Mode::Insert);
    keys(&mut editor, "Q\x1b");
    assert_eq!(editor.buffer().text(), "\nQ");
    assert_eq!(editor.registers()["\""], before["\""]);
    assert_eq!(editor.registers()["-"], before["-"]);
}
