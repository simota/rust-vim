use rv_engine::{Editor, OptionValue};
use std::rc::Rc;
#[test]
fn isfname_set_scopes_validation_and_list_operations_match_native() {
    let cases: &[(Option<&str>, &str, &str, bool)] = include!("fixtures/isfname_values.rs");
    assert_eq!(cases.len(), 303);
    for (index, &(base, command, expected, failed)) in cases.iter().enumerate() {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        if let Some(base) = base {
            e.set_option("isfname", OptionValue::Str(base.into()))
                .unwrap();
        }
        assert!(e.execute_ex(command).is_empty());
        assert_eq!(
            e.message().is_some(),
            failed,
            "case {index}: {command:?}, {:?}",
            e.message()
        );
        assert_eq!(
            e.option("isfname"),
            Some(&OptionValue::Str(expected.into())),
            "case {index}: {command:?}"
        );
    }
}

#[test]
fn issued_filename_request_keeps_the_span_from_its_original_isfname_setting() {
    use rv_engine::{Effect, Event, Key};
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let mut requests = Vec::new();
    for c in ":e older !al\t".chars() {
        requests.extend(e.handle(Event::Key(Key::Char(c))));
    }
    let [
        Effect::CompleteFilename {
            request, pattern, ..
        },
    ] = requests.as_slice()
    else {
        panic!("{requests:?}")
    };
    assert_eq!(pattern.to_bytes(), b"al");
    let request = *request;
    e.set_option("isfname", OptionValue::Str("".into()))
        .unwrap();
    e.handle(Event::FilenameCompletionDone {
        request,
        result: Ok(vec!["alpha".into()]),
    });
    assert_eq!(e.command_line_text().unwrap().to_bytes(), b"e older !alpha");
}
