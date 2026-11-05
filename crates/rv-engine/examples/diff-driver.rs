//! pty基準との比較に使う同期エンジンのアダプタ。
use rv_engine::{Editor, Event, Key};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let text = fs::read_to_string(&args[1])?;
    let keys = fs::read_to_string(&args[2])?;
    let mut editor = Editor::with_text(text);
    if let Some(path) = args.get(3) {
        let marks: Vec<(char, usize, usize)> = serde_json::from_str(&fs::read_to_string(path)?)?;
        for (name, line, byte) in marks {
            editor.set_mark(name, rv_core::Pos { line, byte });
        }
    }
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
    let marks: std::collections::BTreeMap<_, _> = ('a'..='z')
        .map(|name| {
            (
                name.to_string(),
                editor
                    .buffer()
                    .mark(name)
                    .map_or([0, 0], |pos| [pos.line + 1, pos.byte + 1]),
            )
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({"text":editor.buffer().text(), "cursor":[line+1,byte+1], "registers": editor.registers(), "marks": marks})
    );
    Ok(())
}
