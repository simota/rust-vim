use rv_engine::{
    Editor, Effect, Event, Key, KeySource, Mode, QueuedKey, Register, RegisterKind, RegisterName,
};
fn input(e: &mut Editor, text: &str) -> Vec<Effect> {
    e.handle(Event::Input(
        text.chars()
            .map(|c| {
                QueuedKey::typed(match c {
                    '\x1b' => Key::Escape,
                    c => Key::Char(c),
                })
            })
            .collect(),
    ))
}
fn prepare(e: &mut Editor, body: &str) {
    assert!(e.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: body.into(),
            kind: RegisterKind::Charwise
        }
    ));
}
fn complete(e: &mut Editor, mut effects: Vec<Effect>) {
    for _ in 0..10000 {
        if !effects.contains(&Effect::ContinueInput) {
            return;
        }
        effects = e.handle(Event::ContinueInput);
    }
    panic!("finite input did not complete");
}
#[test]
fn infinite_recursion_yields_and_physical_interrupt_clears_it() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, "@a");
    let effects = input(&mut e, "@a");
    assert!(effects.contains(&Effect::ContinueInput));
    assert!(
        e.queued_keys()
            .take(2)
            .all(|key| key.source == KeySource::Macro)
    );
    e.handle(Event::Key(Key::Char('\x03')));
    assert_eq!(e.queued_keys().count(), 0);
    assert_eq!(e.mode(), Mode::Normal);
    input(&mut e, "iT\x1b");
    assert_eq!(e.buffer().text(), "Tabc");
}
#[test]
fn huge_counts_are_lazy_and_interruptible() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, "x");
    let effects = input(&mut e, "2147483647@a");
    assert!(effects.contains(&Effect::ContinueInput));
    assert_eq!(e.queued_keys().take(5).count(), 5);
    assert_eq!(e.buffer().text(), "abc");
    e.handle(Event::TerminalKey(Key::Char('\x03')));
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn yielding_keeps_the_original_register_snapshot_and_one_undo_group() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, "iX\x1b");
    let effects = input(&mut e, "1000@a");
    assert!(effects.contains(&Effect::ContinueInput));
    prepare(&mut e, "iY\x1b");
    complete(&mut e, effects);
    assert_eq!(e.buffer().text(), format!("{}abc", "X".repeat(1000)));
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "abc");
}
#[test]
fn failure_discards_lazy_repetitions_and_keeps_typed_tail() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, "hiX\x1b");
    let effects = input(&mut e, "2147483647@aiT\x1b");
    complete(&mut e, effects);
    assert_eq!(e.buffer().text(), "Tabc");
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn stored_ctrl_c_leaves_insert_but_keeps_counted_replay_and_its_tail() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, "3iXY\x03iQ\x1b");
    let effects = input(&mut e, "@a");
    complete(&mut e, effects);
    assert_eq!(e.buffer().text(), "XYXYXQYabc");
}
#[test]
fn typed_ctrl_c_cancels_insert_repetitions_but_dot_keeps_original_count() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "3iXY");
    e.handle(Event::Key(Key::Char('\x03')));
    assert_eq!(e.buffer().text(), "XYabc");
    assert_eq!(e.mode(), Mode::Normal);
    input(&mut e, ".");
    assert_eq!(e.buffer().text(), "XXYXYXYYabc");
}
#[test]
fn interrupt_cancels_clipboard_execution_and_ignores_stale_reply() {
    let mut e = Editor::with_text("abc".into());
    let effects = input(&mut e, "@+");
    let [Effect::ReadClipboard { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    e.handle(Event::Key(Key::Char('\x03')));
    e.handle(Event::ClipboardRead {
        request,
        result: Ok(Register {
            text: "x".into(),
            kind: RegisterKind::Charwise,
        }),
    });
    assert_eq!(e.buffer().text(), "abc");
    input(&mut e, "iQ\x1b");
    assert_eq!(e.buffer().text(), "Qabc");
}

#[test]
fn a_batched_physical_interrupt_can_preempt_recursive_generated_input() {
    let mut e = Editor::with_text("abc".into());
    prepare(&mut e, "@a");
    let mut effects = input(&mut e, "@a\x03");
    for _ in 0..4 {
        if !effects.contains(&Effect::ContinueInput) {
            break;
        }
        effects = e.handle(Event::ContinueInput);
    }
    assert_eq!(e.queued_keys().count(), 0);
}
#[test]
fn physical_interrupt_recording_matches_vims_normal_and_command_line_paths() {
    for (prefix, expected) in [("qaiXY", "iXY\x03\x03"), ("qa:foo", ":foo\x03")] {
        let mut e = Editor::with_text("abc".into());
        input(&mut e, prefix);
        e.handle(Event::Key(Key::Char('\x03')));
        input(&mut e, "q");
        assert_eq!(
            e.register(RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected
        );
    }
}
#[test]
fn physical_interrupt_cancels_a_pending_terminal_escape_timer() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "iXY");
    let effects = e.handle(Event::TerminalKey(Key::Escape));
    let [Effect::SetTimer { id, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let id = *id;
    e.handle(Event::TerminalKey(Key::Char('\x03')));
    input(&mut e, "iQ");
    e.handle(Event::Timer(id));
    assert_eq!(e.mode(), Mode::Insert);
    assert_eq!(e.buffer().text(), "XQYabc");
}
