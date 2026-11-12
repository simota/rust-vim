use rv_engine::{Editor, Effect, Event, FilterResult, OptionValue};
use rv_view::{Frame, Renderer};
use std::os::unix::process::ExitStatusExt;

#[test]
fn a_line_count_change_clears_the_unkept_filter_footer_on_redraw() {
    for count in [1, 3] {
        let mut editor = Editor::with_text("abcdef\nnext\nlast\nend".into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor.set_option("report", OptionValue::Int(0)).unwrap();
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        let preparation = editor
            .execute_filter_os("head -n 1".as_ref(), 0..count)
            .unwrap();
        let [Effect::PrepareFilter { request, .. }] = preparation.as_slice() else {
            panic!("prepare")
        };
        let effects = editor.handle(Event::FilterPrepared {
            request: *request,
            result: Ok(()),
        });
        let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
            panic!("run")
        };
        editor.handle(Event::FilterDone {
            request: *request,
            result: Ok(FilterResult {
                no_eol: false,
                status: std::process::ExitStatus::from_raw(0),
                output: Some("abcdef".into()),
                file_options: None,
            }),
        });
        let report = format!("{count} lines filtered");
        assert_eq!(editor.message(), Some(report.as_str()));
        for _ in 0..2 {
            renderer.prepare_interactive(&mut editor);
            renderer.render(&editor, &mut frame);
            let footer: String = (0..80)
                .map(|col| frame.cell(col, 23).unwrap().text.as_str())
                .collect();
            assert_eq!(footer.trim_end(), if count == 1 { &report } else { "" });
            assert_eq!(frame.cursor(), Some((0, 0)));
        }
    }
}

#[test]
fn replacing_through_buffer_end_keeps_the_filter_footer_when_line_count_changes() {
    let mut editor = Editor::with_text("abcdef\nnext\nlast".into());
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    editor.set_option("report", OptionValue::Int(0)).unwrap();
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    let effects = editor
        .execute_filter_os("head -n 1".as_ref(), 1..3)
        .unwrap();
    let [Effect::PrepareFilter { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let effects = editor.handle(Event::FilterPrepared {
        request: *request,
        result: Ok(()),
    });
    let [Effect::RunFilter { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FilterDone {
        request: *request,
        result: Ok(FilterResult {
            no_eol: false,
            status: std::process::ExitStatus::from_raw(0),
            output: Some("X".into()),
            file_options: None,
        }),
    });
    for _ in 0..2 {
        renderer.prepare_interactive(&mut editor);
        renderer.render(&editor, &mut frame);
        let footer: String = (0..80)
            .map(|col| frame.cell(col, 23).unwrap().text.as_str())
            .collect();
        assert_eq!(footer.trim_end(), "2 lines filtered");
        assert_eq!(frame.cursor(), Some((0, 1)));
    }
}
