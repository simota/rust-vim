//! 復号済みByteTextの読込通知からモーションを検証する。codecは通さない。
use rv_core::{ByteText, FileOptions, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key, RegisterName};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("input JSON path")?;
    let cases: Vec<serde_json::Value> = serde_json::from_slice(&fs::read(path)?)?;
    let mut output = Vec::new();
    for case in cases {
        let input = case.as_array().ok_or("case must be an array")?;
        if !matches!(input.len(), 2 | 3) {
            return Err("case must contain bytes, keys and optional register a".into());
        }
        let bytes: Vec<u8> = serde_json::from_value(input[0].clone())?;
        let keys: String = serde_json::from_value(input[1].clone())?;
        let prepared: Option<Vec<u8>> = input
            .get(2)
            .map(|value| serde_json::from_value(value.clone()))
            .transpose()?;
        let mut editor = Editor::default();
        let Effect::LoadFile { request, .. } = editor.open_file("bytes".into())[0] else {
            unreachable!()
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                readonly: false,
                text: ByteText::from_bytes(&bytes),
                options: FileOptions::default(),
                recovery: None,
                meta: None,
                roundtrip_warning: false,
            }),
        });
        if let Some(bytes) = prepared {
            editor.set_register(
                RegisterName::new('a').unwrap(),
                rv_engine::Register {
                    text: ByteText::from_bytes(&bytes),
                    kind: rv_engine::RegisterKind::Charwise,
                },
            );
        }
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
