use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer, Style};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("hello".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}

#[test]
fn palette_executes_themes_and_hands_commands_to_the_prompt() {
    let mut e = editor();
    e.handle(Event::Key(Key::from_terminal_code(*b"k2", 0)));
    input(&mut e, "NrD\r");
    assert_eq!(e.syntax_colors().scheme(), "nord");
    assert!(e.command_palette().is_none());
    input(&mut e, ":palette\ropen\r");
    assert_eq!(e.command_line(), Some("edit "));
    input(&mut e, "\x1b:pal\rsave\t");
    assert_eq!(e.command_line(), Some("write "));
    input(&mut e, "\x1b:pal\rdelete\r");
    assert_eq!(e.command_line(), Some("delete "));
    assert_eq!(e.buffer().line(0).as_deref(), Some("hello"));
}

#[test]
fn palette_isolates_mappings_paste_and_cancel() {
    let mut e = editor();
    e.execute_ex("nnoremap x dd");
    input(&mut e, ":pal\rxxx");
    e.handle(Event::Paste("日本語\n".into()));
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.command_palette().unwrap().query(), "xxx日本語");
    assert_eq!(e.command_palette().unwrap().items().len(), 0);
    input(&mut e, "\x15");
    e.handle(Event::Key(Key::Up));
    let menu = e.command_palette().unwrap();
    assert_eq!(menu.selected(), menu.items().len() - 1);
    input(&mut e, "\x0e");
    assert_eq!(e.command_palette().unwrap().selected(), 0);
    input(&mut e, "\x1b");
    assert!(e.command_palette().is_none());
    assert_eq!(e.buffer().line(0).as_deref(), Some("hello"));
}

#[test]
fn palette_keeps_selection_visible_after_resize() {
    let mut e = editor();
    input(&mut e, ":palette\rtheme");
    e.handle(Event::Key(Key::Up));
    let mut renderer = Renderer::default();
    for (cols, rows) in [(80, 24), (28, 4), (9, 2)] {
        e.handle(Event::Resize { cols, rows });
        renderer.prepare(&mut e);
        let mut frame = Frame::new(cols, rows);
        renderer.render(&e, &mut frame);
        assert!(frame.cursor().is_some());
        assert!((0..rows).any(|y| (0..cols).any(|x| {
            frame
                .cell(x, y)
                .is_some_and(|c| c.style == Style::PopupMenuSelected)
        })));
    }
}
