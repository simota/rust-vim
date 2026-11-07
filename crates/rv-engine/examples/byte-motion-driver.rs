//! 復号済みByteTextの読込通知からモーションを検証する。codecは通さない。
use rv_core::{ByteText, FileOptions, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key, RegisterName};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("input JSON path")?;
    let cases: Vec<(Vec<u8>, String)> = serde_json::from_slice(&fs::read(path)?)?;
    let mut output = Vec::new();
    for (bytes, keys) in cases {
        let mut editor = Editor::default();
        let Effect::LoadFile { request, .. } = editor.open_file("bytes".into())[0] else {
            unreachable!()
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                text: ByteText::from_bytes(&bytes),
                options: FileOptions::default(),
                recovery: None,
                meta: None,
                roundtrip_warning: false,
            }),
        });
        for c in keys.chars() {
            editor.handle(Event::Key(match c {
                '\u{1b}' => Key::Escape,
                '\r' | '\n' => Key::Enter,
                c => Key::Char(c),
            }));
        }
        let (line, byte) = editor.cursor();
        let column = editor
            .buffer()
            .native_byte_column(Pos { line, byte })
            .unwrap();
        let register = editor.register(RegisterName::new('"').unwrap());
        output.push(serde_json::json!({
            "bytes": editor.buffer().snapshot().byte_text().to_bytes(),
            "cursor": [line + 1, column + 1],
            "register": register.as_ref().map_or_else(Vec::new, |r| r.text.to_bytes()),
            "register_type": register.as_ref().map_or("v", |r| match r.kind {
                rv_engine::RegisterKind::Charwise => "v",
                rv_engine::RegisterKind::Linewise => "V",
                rv_engine::RegisterKind::Blockwise { .. } => unreachable!(),
            }),
        }));
    }
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}
