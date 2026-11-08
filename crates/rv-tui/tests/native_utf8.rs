use rv_view::{Cell, Frame};
#[test]
fn non_scalar_native_cells_emit_the_full_canonical_native_utf8_payload() {
    for (value, bytes) in [
        (0x110000, b"\xf4\x90\x80\x80".as_slice()),
        (0x200000, b"\xf8\x88\x80\x80\x80"),
        (0x4000000, b"\xfc\x84\x80\x80\x80\x80"),
        (0x7fffffff, b"\xfd\xbf\xbf\xbf\xbf\xbf"),
    ] {
        let mut cell = Cell::new("\u{fffd}\u{301}", 1);
        cell.native_codepoint = Some(value);
        let mut payload = bytes.to_vec();
        payload.extend_from_slice("\u{301}".as_bytes());
        assert_eq!(cell.terminal_bytes(), payload);
        let mut frame = Frame::new(3, 1);
        frame.set_cell(1, 0, cell.clone());
        let mut output = Vec::new();
        rv_tui::draw(&mut output, None, &frame).unwrap();
        assert!(output.windows(payload.len()).any(|part| part == payload));
        let mut unchanged = Vec::new();
        rv_tui::draw(&mut unchanged, Some(&frame), &frame).unwrap();
        assert!(!unchanged.windows(bytes.len()).any(|part| part == bytes));
        let before = frame.clone();
        cell.native_codepoint = Some(value ^ 1);
        frame.set_cell(1, 0, cell);
        let mut changed = Vec::new();
        rv_tui::draw(&mut changed, Some(&before), &frame).unwrap();
        assert!(!changed.windows(payload.len()).any(|part| part == payload));
    }
}
