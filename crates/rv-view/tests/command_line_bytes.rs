use rv_core::ByteText;
use rv_engine::{CommandLineCompletion, Editor, Effect, Event, ExHandler, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Candidate(ByteText);
impl ExHandler for Candidate {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        unreachable!()
    }
    fn complete_command_line(&self, _: &Editor, prefix: &str) -> CommandLineCompletion {
        if prefix != "set srr=" {
            return CommandLineCompletion::Unavailable;
        }
        CommandLineCompletion::Matches {
            start: 8,
            matches: vec![self.0.clone()],
        }
    }
}
#[test]
fn raw_candidate_frames_match_native_single_bytes_unicode_and_overlong_ascii() {
    for (bytes, expected, column) in [
        (b"\xff".as_slice(), ":set srr=<ff>", 13),
        (b"\x80", ":set srr=<80>", 13),
        (b"\xc0\x80", ":set srr=^@", 13),
        (b"\xff\nY", ":set srr=<ff>^@Y", 16),
        (b"\xf4\x90\x80\x80", ":set srr=�", 10),
        ("ÿ".as_bytes(), ":set srr=ÿ", 10),
        (b"\xff\xc3\xbf", ":set srr=<ff>ÿ", 14),
        (b"x\xfe\xffY", ":set srr=x<fe><ff>Y", 19),
        (b"\xc0\xaf", ":set srr=/", 10),
        (b"A\\\tB", ":set srr=A\\^IB", 14),
        (b"\xff\xcc\x81", ":set srr=<ff>́", 14),
        (b"\xff\xcc\x81Y", ":set srr=<ff>́", 15),
        (b"\xff\xcc\x81\xcc\x82Y", ":set srr=<ff>́̂", 15),
        ("ÿ́Y".as_bytes(), ":set srr=ÿ́Y", 11),
        (b"\xc0\xaf\xcc\x81Y", ":set srr=/́Y", 11),
        (b"\x80\xcc\x81Y", ":set srr=<80>́", 15),
        (b"\xff\xcc\x81YZ", ":set srr=<ff>́ Y", 16),
        (b"\xff\xcc\x81Y\xffQ", ":set srr=<ff>́ <ff>Q", 20),
        (
            &[b"\xff\xcc\x81".as_slice(), "漢Z".as_bytes()].concat(),
            ":set srr=<ff>́ 漢",
            17,
        ),
        (b"\xff\xcc\x81\xff\xcc\x81Z", ":set srr=<ff>́<ff>́", 20),
    ] {
        let candidate = ByteText::from_bytes(bytes);
        let mut editor =
            Editor::with_text("alpha\nnext".into()).with_ex_handler(Rc::new(Candidate(candidate)));
        for c in ":set srr=\t".chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        let line: String = (0..80)
            .map(|x| frame.cell(x, 23).unwrap().text.as_str())
            .collect();
        assert_eq!(line.trim_end(), expected, "{bytes:?}");
        assert_eq!(frame.cursor(), Some((column, 23)), "{bytes:?}");
        if bytes == b"\xf4\x90\x80\x80" {
            let cell = frame.cell(9, 23).unwrap();
            assert_eq!(cell.native_codepoint, Some(0x110000));
            assert_eq!(cell.terminal_bytes(), bytes);
        }
        assert_eq!(
            editor.command_line_text().unwrap().to_bytes(),
            [b"set srr=".as_slice(), bytes].concat()
        );
    }
}

#[test]
fn unsuccessful_completion_reprints_only_composing_cells_missing_from_native_cache() {
    for (bytes, expected) in [
        (b"\xff\xcc\x81".as_slice(), ":set srr=<ff>́́"),
        (b"\xff\xcc\x81Y", ":set srr=<ff>́"),
        (b"\xff\xcc\x81\xff\xcc\x81Z", ":set srr=<ff>́́<ff>́"),
    ] {
        let mut editor = Editor::with_text("alpha\nnext".into())
            .with_ex_handler(Rc::new(Candidate(ByteText::from_bytes(bytes))));
        for c in ":set srr=\t\t".chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        let line: String = (0..80)
            .map(|x| frame.cell(x, 23).unwrap().text.as_str())
            .collect();
        assert_eq!(line.trim_end(), expected, "{bytes:?}");
    }
}

#[test]
fn inserting_after_a_raw_composing_prefix_redraws_the_suffix_at_the_cursor() {
    let mut editor = Editor::with_text("alpha\nnext".into())
        .with_ex_handler(Rc::new(Candidate(ByteText::from_bytes(b"\xff\xcc\x81Y"))));
    for c in ":set srr=\t".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    editor.handle(Event::Key(Key::Left));
    editor.handle(Event::Key(Key::Char('X')));
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    let line: String = (0..80)
        .map(|x| frame.cell(x, 23).unwrap().text.as_str())
        .collect();
    assert_eq!(line.trim_end(), ":set srr=<ff>́ XY");
    assert_eq!(frame.cursor(), Some((15, 23)));
    assert_eq!(
        editor.command_line_text().unwrap().to_bytes(),
        b"set srr=\xff\xcc\x81XY"
    );
}

#[test]
fn native_logical_cache_and_physical_cursor_diverge_for_ignored_utf8_values() {
    for (bytes, rows, columns) in [
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80".as_slice(), [":set srr=/tmp/rv-raw-shell/", ":set srr=/tmp/rv-raw-shell/."], [27, 28]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/Y", ":set srr=/tmp/rv-raw-shell/Y."], [28, 29]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\xf8\x88\x80\x80\x80".as_slice(), [":set srr=/tmp/rv-raw-shell/", ":set srr=/tmp/rv-raw-shell/.."], [27, 29]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\xff\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/<ff>Y", ":set srr=/tmp/rv-raw-shell/<ff>Y."], [32, 33]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xff\xcc\x81\xf8\x88\x80\x80\x80".as_slice(), [":set srr=/tmp/rv-raw-shell/<ff>́", ":set srr=/tmp/rv-raw-shell/<ff>́"], [33, 33]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\xff\xcc\x81\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/<ff>́", ":set srr=/tmp/rv-raw-shell/<ff>́"], [34, 34]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\xc3\xa9\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/é Y", ":set srr=/tmp/rv-raw-shell/é Y"], [30, 30]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\xe6\xbc\xa2\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/漢Y", ":set srr=/tmp/rv-raw-shell/漢Y."], [30, 31]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xf8\x88\x80\x80\x80\xf8\x88\x80\x80\x80\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/Y", ":set srr=/tmp/rv-raw-shell/Y.."], [28, 30]),
(b"\x2f\x74\x6d\x70\x2f\x72\x76\x2d\x72\x61\x77\x2d\x73\x68\x65\x6c\x6c\x2f\xfd\xbf\xbf\xbf\xbf\xbf\x59".as_slice(), [":set srr=/tmp/rv-raw-shell/Y", ":set srr=/tmp/rv-raw-shell/Y."], [28, 29]),
(b"\xf8\x88\x80\x80\x80".as_slice(), [":set srr=.", ":set srr=."], [10, 10]),
(b"\xfd\xbf\xbf\xbf\xbf\xbf".as_slice(), [":set srr=.", ":set srr=."], [10, 10]),
(b"\xf8\x88\x80\x80\x80\xc0\xa0".as_slice(), [":set srr= .", ":set srr= ."], [11, 11]),
    ] {
        let mut editor = Editor::with_text("alpha\nnext".into())
            .with_ex_handler(Rc::new(Candidate(ByteText::from_bytes(bytes))));
        for c in ":set srr=".chars() {editor.handle(Event::Key(Key::Char(c)));}
        let mut renderer = Renderer::default();
        for index in 0..2 {
            editor.handle(Event::Key(Key::Char('\t')));
            let mut frame=Frame::new(80,24);
            renderer.prepare_interactive(&mut editor);
            renderer.render(&editor,&mut frame);
            let line:String=(0..80).map(|x|frame.cell(x,23).unwrap().text.as_str()).collect();
            assert_eq!(line.trim_end(),rows[index],"{bytes:?}, tab {index}");
            assert_eq!(frame.cursor(),Some((columns[index],23)),"{bytes:?}, tab {index}");
            assert_eq!(editor.command_line_text().unwrap().to_bytes(),[b"set srr=".as_slice(),bytes].concat());
        }
    }
}
