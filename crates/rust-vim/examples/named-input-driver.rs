use rv_engine::Editor;
use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyModifiers};
use serde_json::{Value, json};
use std::io::Read;
fn observe(input: DecodedInput) -> Value {
    let chars = match input {
        DecodedInput::RawTermcode { decoded, .. } => return observe(*decoded),
        DecodedInput::Termcode { name, modifiers } => {
            let mut values = Vec::new();
            let mut mask = 0;
            for (flag, bit) in [
                (KeyModifiers::SHIFT, 2),
                (KeyModifiers::CONTROL, 4),
                (KeyModifiers::ALT, 8),
                (KeyModifiers::META, 16),
            ] {
                if modifiers.contains(flag) {
                    mask |= bit;
                }
            }
            if mask != 0 {
                values.extend([128, 252, mask]);
            }
            if name[0] == 242 {
                values.push(u32::from(name[1]));
            } else {
                values.extend([128, u32::from(name[0]), u32::from(name[1])]);
            }
            values
        }
        DecodedInput::Key(key) => match key.code {
            KeyCode::Char('\0') => vec![128, 255, 88],
            KeyCode::Char(c) => vec![u32::from(c)],
            KeyCode::Esc => vec![27],
            KeyCode::Enter => vec![13],
            KeyCode::Tab => vec![9],
            KeyCode::Backspace => vec![128, 107, 98],
            code => panic!("unexpected literal key {code:?}"),
        },
        DecodedInput::CursorPositionReport { row, column } => {
            return json!({"row": row, "column": column});
        }
        DecodedInput::InvalidByte(byte) => return json!({"raw":byte}),
        DecodedInput::FocusGained => return json!({"focus":"gained"}),
        DecodedInput::FocusLost => return json!({"focus":"lost"}),
        DecodedInput::Paste(bytes) => return json!({"paste":bytes}),
        DecodedInput::KittyKey(key) => {
            return json!({"code":format!("{:?}", key.code),"modifiers":key.modifiers.bits()});
        }
        DecodedInput::NativeCodepoint(value) => vec![value],
    };
    json!({"chars":chars})
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let input: Value = serde_json::from_str(&text)?;
    let defaults: Vec<([u8; 2], Vec<u8>)> = serde_json::from_value(input["defaults"].clone())?;
    let mut editor = Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    for command in input["commands"].as_array().ok_or("commands")? {
        assert!(
            editor
                .execute_ex(command.as_str().ok_or("command")?)
                .is_empty()
        );
        assert_eq!(editor.message(), None);
    }
    let mut decoder = InputDecoder::default();
    let mut events = decoder.set_named_codes(
        defaults
            .iter()
            .map(|(name, bytes)| (*name, bytes.as_slice()))
            .chain(editor.terminal_codes()),
    );
    let mut pending = Vec::new();
    for chunk in input["chunks"].as_array().ok_or("chunks")? {
        events.extend(if chunk.is_null() {
            decoder.expire()
        } else {
            decoder.push(&serde_json::from_value::<Vec<u8>>(chunk.clone())?)
        });
        pending.push(decoder.needs_timeout());
    }
    println!(
        "{}",
        json!({"events":events.into_iter().map(observe).collect::<Vec<_>>(),"pending":pending})
    );
    Ok(())
}
