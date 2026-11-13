use rv_engine::{CommandLineCompletion, Editor, ExHandler};
#[test]
fn plus_command_prefix_candidates_keep_native_members_and_original_offsets() {
    let cases: &[(&str, usize, &[&str])] = include!("fixtures/plus_command_candidates.rs");
    assert_eq!(cases.len(), 45);
    let e = Editor::default();
    for (index, &(command, start, expected)) in cases.iter().enumerate() {
        let CommandLineCompletion::Matches {
            start: actual_start,
            matches,
        } = rv_ex::Executor.complete_command_line_text(&e, &command.into())
        else {
            panic!("missing command candidates: {index}: {command:?}")
        };
        assert_eq!(actual_start, start, "case {index}: {command:?}");
        assert_eq!(
            matches.iter().map(|v| v.to_bytes()).collect::<Vec<_>>(),
            expected
                .iter()
                .map(|v| v.as_bytes().to_vec())
                .collect::<Vec<_>>(),
            "case {index}: {command:?}"
        );
    }
}
