use rv_engine::{ByteText, Editor, Event, Key, Register, RegisterKind, RegisterName};
use rv_view::Frame;
// Native Vim 8.2.3995 d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe.
// native-legacy-body.json SHA256 f50873c376c33517bd986e54419f00fc11ddbfee9bb477639a4facae39290f1b
#[test]
fn full_redraw_keeps_native_legacy_displacement_and_resets_uncertain_widths() {
    let cases = [
        ("tight", "y", "y"),
        ("space", " y", " y"),
        ("gap8", "        y", "        y"),
        ("ambiguous", "Ωy", "Ω y"),
        ("wide", "日y", "日y"),
        ("composing", "Áy", "Áy"),
        ("emoji", "😀y", "😀 y"),
    ];
    assert_eq!(cases.len(), 7);
    for (name, suffix, expected) in cases {
        let mut editor = Editor::with_text(suffix.into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: ByteText::from_bytes(b"\xf8\x88\x80\x80\x80"),
                kind: RegisterKind::Charwise,
            },
        );
        for c in "\"aP".chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        let mut frame = Frame::new(80, 24);
        rv_view::render(&editor, &mut frame);
        let mut bytes = Vec::new();
        rv_tui::draw(&mut bytes, None, &frame).unwrap();
        let mut terminal = vt100::Parser::new(24, 80, 0);
        terminal.process(&bytes);
        assert_eq!(
            terminal
                .screen()
                .contents()
                .lines()
                .next()
                .unwrap()
                .trim_end(),
            expected,
            "{name}"
        );
        assert_eq!(terminal.screen().cursor_position(), (0, 0), "{name} cursor");
    }
}
