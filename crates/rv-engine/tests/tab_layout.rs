use rv_engine::{Editor, Layout, Weight};
use slotmap::SlotMap;

#[test]
fn the_initial_tab_contains_the_active_window() {
    for editor in [Editor::default(), Editor::with_text("one\ntwo".into())] {
        let layout = Layout::Leaf(editor.active_window_id());
        assert_eq!(editor.layout(), &layout);
        assert_eq!(editor.tab_layout(0), Some(&layout));
        assert_eq!(editor.tab_layout(1), None);
        assert!(editor.window(editor.active_window_id()).is_some());
    }
}

#[test]
fn a_layout_preserves_child_order_and_weights_at_each_split() {
    let mut windows = SlotMap::with_key();
    let first = windows.insert(());
    let second = windows.insert(());
    let third = windows.insert(());
    let fourth = windows.insert(());
    let one = Weight::MIN;
    let two = Weight::new(2).unwrap();
    let three = Weight::new(3).unwrap();
    let layout = Layout::HSplit(vec![
        (Layout::Leaf(first), two),
        (
            Layout::VSplit(vec![
                (Layout::Leaf(second), one),
                (Layout::Leaf(third), three),
                (Layout::Leaf(fourth), two),
            ]),
            three,
        ),
    ]);

    let Layout::HSplit(rows) = layout else {
        panic!("expected stacked rows");
    };
    assert_eq!(rows[0], (Layout::Leaf(first), two));
    assert_eq!(rows[1].1, three);
    let Layout::VSplit(columns) = &rows[1].0 else {
        panic!("expected side-by-side columns");
    };
    assert_eq!(
        columns,
        &[
            (Layout::Leaf(second), one),
            (Layout::Leaf(third), three),
            (Layout::Leaf(fourth), two),
        ]
    );
}
