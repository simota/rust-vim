//! pty基準との比較に使う同期エンジンのアダプタ。
use rv_engine::{Editor, Event, Key};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let text = fs::read_to_string(&args[1])?;
    let keys = fs::read_to_string(&args[2])?;
    let mut editor = Editor::with_text(text);
    for c in keys.chars() {
        let key = match c {
            '\u{1b}' => Key::Escape,
            '\n' | '\r' => Key::Enter,
            '\u{7f}' => Key::Backspace,
            c => Key::Char(c),
        };
        editor.handle(Event::Key(key));
    }
    let (line, byte) = editor.cursor();
    println!(
        "{}",
        serde_json::json!({"text":editor.buffer().text(), "cursor":[line+1,byte+1], "registers": editor.registers()})
    );
    Ok(())
}
