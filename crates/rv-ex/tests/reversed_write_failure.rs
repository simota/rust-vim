use rv_core::IoError;
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::rc::Rc;
fn command(e: &mut Editor, text: &str) {
    for ch in format!(":{text}").chars() {
        e.handle(Event::Key(Key::Char(ch)));
    }
    e.handle(Event::Key(Key::Enter));
}
#[test]
fn failed_write_stages_retain_opening_bytes_and_the_previous_command_register() {
    for (initialized, error) in [
        (false, "E13: File exists (add ! to override)"),
        (false, "E17: \"other\" is a directory"),
        (true, "E502: \"other\" is a directory"),
        (true, "\"other\" E212: Can't open file for writing"),
    ] {
        for response in ["y", "Yy"] {
            let mut e = Editor::with_text("alpha\n beta\nlast".into())
                .with_ex_handler(Rc::new(rv_ex::Executor));
            command(&mut e, "set nonu");
            command(&mut e, "3,1wq other | set nu");
            let mut effects = Vec::new();
            for ch in response.chars() {
                effects = e.handle(Event::Key(Key::Char(ch)));
            }
            let request = effects
                .iter()
                .find_map(|effect| match effect {
                    Effect::SaveFile { request, .. } => Some(*request),
                    _ => None,
                })
                .expect("save");
            let prefix = if response == "Yy" {
                "Backwards range given, OK to swap (y/n)?Y\nBackwards range given, OK to swap (y/n)?y"
            } else {
                "Backwards range given, OK to swap (y/n)?y"
            };
            let mut expected = prefix.to_owned();
            if initialized {
                e.handle(Event::FileWriteInitialized { request });
                e.handle(Event::FileWriteInitialized { request });
                expected.push_str("\n\r\"other\" ");
                assert_eq!(e.range_confirmation_bytes(), Some(expected.as_bytes()));
            }
            assert!(
                e.handle(Event::FileSaved {
                    request,
                    result: Err(IoError(error.into()))
                })
                .is_empty()
            );
            expected.push('\n');
            expected.push_str(error);
            assert_eq!(e.range_confirmation_bytes(), Some(expected.as_bytes()));
            assert_eq!(
                e.special_registers()[":"],
                ["set nonu".to_owned(), "v".to_owned()]
            );
            assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
            assert_eq!(e.buffer().text(), "alpha\n beta\nlast");
            let mut lines: Vec<_> = prefix.split('\n').map(str::to_owned).collect();
            if initialized {
                lines.push("\"other\" ".into());
            }
            lines.push(error.into());
            assert_eq!(
                e.history_output()
                    .expect("failed write needs Enter")
                    .raw_lines(),
                lines
            );
        }
    }
}

#[test]
fn a_range_save_error_is_not_replaced_by_an_older_history_output() {
    use rv_engine::{Editor, Effect, Event, Key};
    use std::rc::Rc;
    let mut editor =
        Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for c in ":3,1write! other".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    editor.handle(Event::Key(Key::Enter));
    let effects = editor.handle(Event::Key(Key::Char('y')));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::SaveFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    editor.show_message_output(vec!["older history output".into()]);
    editor.handle(Event::FileSaved {
        request,
        result: Err(rv_core::IoError("matching save failed".into())),
    });
    let output = editor.history_output().unwrap();
    assert!(
        output
            .lines()
            .iter()
            .any(|line| line == "matching save failed"),
        "{:?}",
        output.lines()
    );
    assert!(
        !output
            .lines()
            .iter()
            .any(|line| line == "older history output"),
        "{:?}",
        output.lines()
    );
}
