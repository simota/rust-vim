use rv_engine::{Editor, Effect, Event, ExHandler, MessageLine};
use std::rc::Rc;
struct Fail {
    text: String,
    asynchronous: bool,
}
impl ExHandler for Fail {
    fn execute(&self, editor: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        if self.asynchronous {
            editor.report_text_cursor_message_lines(vec![MessageLine::new(
                vec![0xf4, 0x90, 0x80, 0x80],
                "display".into(),
            )]);
            editor.expand_ex_option("shell", "$RV_MESSAGE".into(), "resume".into(), Vec::new())
        } else {
            Err(self.text.clone())
        }
    }
    fn resume_option(
        &self,
        _: &mut Editor,
        _: &str,
        _: Vec<MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        Err(self.text.clone())
    }
}
#[test]
fn a_new_plain_message_cannot_reuse_an_equal_utf8_projection_owner() {
    for boundary in 0..3 {
        let mut editor = Editor::default();
        editor.report_text_cursor_message_lines(vec![MessageLine::new(
            vec![0xf4, 0x90, 0x80, 0x80],
            "display".into(),
        )]);
        let text = editor.message().unwrap().to_owned();
        if boundary == 0 {
            editor.report_message(text.clone());
        } else {
            editor = editor.with_ex_handler(Rc::new(Fail {
                text: text.clone(),
                asynchronous: boundary == 2,
            }));
            let effects = editor.execute_ex("fail");
            if boundary == 2 {
                let Effect::ExpandOption { request, .. } = effects[0] else {
                    panic!("expansion")
                };
                editor.handle(Event::OptionExpanded {
                    request,
                    result: Ok("/bin/sh".into()),
                });
            }
        }
        assert_eq!(editor.message_bytes(), Some(text.as_bytes()));
        assert_eq!(editor.presentation_message(), Some(text.as_str()));
    }
}
