use rv_engine::{Editor, Event, Key};

#[test]
fn more_resize_does_not_consume_or_rewrap_previously_printed_rows() {
    let mut e = Editor::default();
    e.show_output((0..60).map(|n| format!("L{n:02}")).collect());
    for (cols, rows) in [(120, 24), (80, 12), (80, 30)] {
        e.handle(Event::Resize { cols, rows });
        let out = e.history_output().unwrap();
        assert_eq!(out.shown(), 23);
        assert_eq!(out.lines()[22], "L22");
        assert_eq!(
            out.prompt(),
            "-- More -- SPACE/d/j: screen/page/line down, b/u/k: up, q: quit "
        );
    }
    e.handle(Event::Key(Key::Char('j')));
    assert_eq!(e.history_output().unwrap().shown(), 24);
}

#[test]
fn more_resize_reflows_only_the_unprinted_suffix_of_a_partly_printed_line() {
    let mut e = Editor::default();
    e.show_output(vec!["x".repeat(4000)]);
    assert_eq!(e.history_output().unwrap().shown(), 23);
    e.handle(Event::Resize {
        cols: 120,
        rows: 24,
    });
    let out = e.history_output().unwrap();
    assert_eq!(out.shown(), 23);
    assert!(out.lines()[..23].iter().all(|line| line.len() == 80));
    assert_eq!(out.lines()[23].len(), 120);
    assert_eq!(out.lines().iter().map(String::len).sum::<usize>(), 4000);
}
