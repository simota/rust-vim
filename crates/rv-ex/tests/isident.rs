use rv_engine::{Editor, OptionValue};
use std::rc::Rc;

#[test]
fn isident_set_scopes_validation_and_list_operations_match_native() {
    let cases: &[(Option<&str>, &str, &str, bool)] = include!("fixtures/isident_values.rs");
    assert_eq!(cases.len(), 306);
    for (index, &(base, command, expected, failed)) in cases.iter().enumerate() {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        if let Some(base) = base {
            e.set_option("isident", OptionValue::Str(base.into()))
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
            e.option("isident"),
            Some(&OptionValue::Str(expected.into())),
            "case {index}: {command:?}"
        );
    }
}

#[test]
fn issued_environment_request_keeps_the_span_from_its_original_isident_setting() {
    use rv_engine::{Effect, Event, FilenameCompletionKind, Key};
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    e.set_option("isident", OptionValue::Str("@,48-57,_,192-255,46".into()))
        .unwrap();
    let mut requests = Vec::new();
    for c in ":e $RVCOMP_DOT.\t".chars() {
        requests.extend(e.handle(Event::Key(Key::Char(c))));
    }
    let [
        Effect::CompleteFilename {
            request,
            pattern,
            context,
        },
    ] = requests.as_slice()
    else {
        panic!("{requests:?}")
    };
    assert_eq!(pattern.to_bytes(), b"RVCOMP_DOT.");
    assert_eq!(context.kind, FilenameCompletionKind::Environment);
    let request = *request;
    e.set_option("isident", OptionValue::Str("".into()))
        .unwrap();
    e.handle(Event::FilenameCompletionDone {
        request,
        result: Ok(vec!["RVCOMP_DOT\\.NAME".into()]),
    });
    assert_eq!(
        e.command_line_text().unwrap().to_bytes(),
        b"e $RVCOMP_DOT\\.NAME"
    );
}
