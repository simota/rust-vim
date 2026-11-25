use rv_engine::Editor;
use rv_ex::Executor;
use std::rc::Rc;

#[test]
fn window_areas_match_vim_for_nested_and_sized_splits() {
    for laststatus in 0..=2 {
        let bottom_status = u16::from(laststatus != 0);
        let height = 23 - bottom_status;
        let bottom_height = 11 - bottom_status;
        let cases = [
            (
                ["split", ""],
                vec![(1, 1, 80, 11), (13, 1, 80, bottom_height)],
            ),
            (
                ["vsplit", ""],
                vec![(1, 1, 40, height), (1, 42, 39, height)],
            ),
            (
                ["split", "vsplit"],
                vec![(1, 1, 40, 11), (1, 42, 39, 11), (13, 1, 80, bottom_height)],
            ),
            (
                ["vsplit", "split"],
                vec![
                    (1, 1, 40, 11),
                    (13, 1, 40, bottom_height),
                    (1, 42, 39, height),
                ],
            ),
            (
                ["3split", ""],
                vec![(1, 1, 80, 3), (5, 1, 80, 19 - bottom_status)],
            ),
            (
                ["20vsplit", ""],
                vec![(1, 1, 20, height), (1, 22, 59, height)],
            ),
        ];
        for (commands, expected) in cases {
            let mut editor =
                Editor::with_text("one\ntwo\nthree".into()).with_ex_handler(Rc::new(Executor));
            editor.execute_ex(&format!("set laststatus={laststatus}"));
            for command in commands.into_iter().filter(|command| !command.is_empty()) {
                assert!(editor.execute_ex(command).is_empty(), "{command}");
                assert_eq!(editor.message(), None, "{command}");
            }
            let observed: Vec<_> = editor
                .window_areas()
                .iter()
                .map(|area| (area.row + 1, area.col + 1, area.cols, area.rows))
                .collect();
            assert_eq!(observed, expected, "{laststatus} {commands:?}");
        }
    }
}
