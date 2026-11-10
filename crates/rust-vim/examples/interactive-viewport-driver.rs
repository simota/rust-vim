use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
use std::io::Read;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut data = String::new();
    std::io::stdin().read_to_string(&mut data)?;
    let input: serde_json::Value = serde_json::from_str(&data)?;
    let mut editor = Editor::with_text(input["text"].as_str().unwrap().into());
    let (cols, rows) = (
        input["cols"].as_u64().unwrap() as u16,
        input["rows"].as_u64().unwrap() as u16,
    );
    editor.handle(Event::Resize { cols, rows });
    let mut renderer = Renderer::default();
    renderer.prepare_interactive(&mut editor);
    for c in input["keys"].as_str().unwrap().chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
        renderer.prepare_interactive(&mut editor);
    }
    let mut frame = Frame::new(cols, rows);
    renderer.render(&editor, &mut frame);
    let (topline, skip) = editor.presentation_viewport();
    println!(
        "{}",
        serde_json::json!({"topline":topline,"skip":skip,"cursor":frame.cursor()})
    );
    Ok(())
}
