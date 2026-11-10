use rv_engine::{Editor, Event};
use rv_view::{Frame, Renderer};
fn draw(e: &mut Editor, r: &mut Renderer) -> Frame {
    r.prepare_interactive(e);
    let mut f = Frame::new(0, 0);
    r.render(e, &mut f);
    f
}
#[test]
fn resizing_hit_enter_crops_the_physical_screen_without_reflowing_it() {
    let mut e = Editor::with_text("first\nsecond\nlast".into());
    e.show_output(vec!["diagnostic".into()]);
    let mut r = Renderer::default();
    let mut before = draw(&mut e, &mut r);
    for (cols, rows) in [(40, 24), (120, 24), (80, 12), (80, 30)] {
        e.handle(Event::Resize { cols, rows });
        let after = draw(&mut e, &mut r);
        for y in 0..rows {
            for x in 0..cols {
                assert_eq!(
                    after.cell(x, y).unwrap(),
                    &before.cell(x, y).cloned().unwrap_or_default(),
                    "cell {x},{y}"
                );
            }
        }
        let (x, y) = before.cursor().unwrap();
        assert_eq!(after.cursor(), Some((x.min(cols - 1), y.min(rows - 1))));
        before = after;
    }
}
#[test]
fn a_new_output_replaces_the_retained_screen_even_with_identical_text() {
    let mut e = Editor::default();
    let mut r = Renderer::default();
    e.show_output(vec!["diagnostic".into()]);
    draw(&mut e, &mut r);
    e.handle(Event::Resize { cols: 80, rows: 12 });
    draw(&mut e, &mut r);
    e.show_output(vec!["diagnostic".into()]);
    let frame = draw(&mut e, &mut r);
    assert_eq!(frame.cell(0, 10).unwrap().text, "d");
    assert_eq!(frame.cell(0, 11).unwrap().text, "P");
}
