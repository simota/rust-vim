use rv_core::ByteText;
use rv_engine::{CommandLineCompletion, Editor, Effect, Event, ExHandler, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Candidate(ByteText);
impl ExHandler for Candidate {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        unreachable!()
    }
    fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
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
        assert_eq!(
            editor.command_line_text().unwrap().to_bytes(),
            [b"set srr=".as_slice(), bytes].concat()
        );
    }
}
