use rv_engine::{Editor, Event, Key};
use std::{io::Read, rc::Rc};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let input: serde_json::Value = serde_json::from_str(&text)?;
    let mut editor = Editor::with_text(input["text"].as_str().unwrap().into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let mut renderer = rv_view::Renderer::default();
    let mut frame = rv_view::Frame::new(80, 24);
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    for step in input["steps"].as_array().unwrap() {
        if let Some(number) = step["number"].as_bool() {
            editor.execute_ex(if number { "set nu" } else { "set nonu" });
        }
        editor.execute_ex(&format!("set ambw={}", step["width"].as_str().unwrap()));
        for key in step["keys"].as_str().unwrap().chars() {
            editor.handle(Event::Key(if key == '\x1b' {
                Key::Escape
            } else {
                Key::Char(key)
            }));
        }
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
    }
    let grid: Vec<Vec<_>> = (0..23)
        .map(|row| {
            (0..80)
                .map(|col| frame.cell(col, row).unwrap().text.clone())
                .collect()
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({"grid":grid,"cursor":frame.cursor()})
    );
    Ok(())
}
