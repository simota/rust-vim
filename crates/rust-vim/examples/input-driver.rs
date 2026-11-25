use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyEventState, KeyModifiers};
use serde_json::{Value, json};
use std::io::Read;
fn observed(input: DecodedInput) -> Value {
    let key = match input {
        DecodedInput::RawTermcode { decoded, .. } => return observed(*decoded),
        DecodedInput::Key(key) => key,
        DecodedInput::CursorPositionReport { row, column } => {
            return json!({"row": row, "column": column});
        }
        DecodedInput::InvalidByte(byte) => return json!({"raw": byte}),
        DecodedInput::FocusGained => return json!({"focus":"gained"}),
        DecodedInput::FocusLost => return json!({"focus":"lost"}),
        DecodedInput::Paste(bytes) => return json!({"paste":bytes}),
        DecodedInput::KittyKey(key) => {
            return json!({"code":format!("{:?}", key.code),"modifiers":key.modifiers.bits()});
        }
        DecodedInput::NativeCodepoint(value) => return json!({"chars": [value]}),
        DecodedInput::Termcode { name, modifiers } => {
            return json!({"name":name,"modifiers":modifiers.bits()});
        }
    };
    if key.modifiers == KeyModifiers::ALT {
        let KeyCode::Char(c) = key.code else {
            panic!("unexpected Alt code")
        };
        return json!({"chars":[u32::from(c)+128]});
    }
    let code = match key.code {
        KeyCode::Char('\0') => return json!({"chars":[128,255,88]}),
        KeyCode::Char(c) => return json!({"chars":[u32::from(c)]}),
        KeyCode::Esc => return json!({"chars":[27]}),
        KeyCode::Enter => return json!({"chars":[13]}),
        KeyCode::Tab => return json!({"chars":[9]}),
        KeyCode::Backspace => *b"kb",
        KeyCode::Up => *b"ku",
        KeyCode::Down => *b"kd",
        KeyCode::Right => *b"kr",
        KeyCode::Left => *b"kl",
        KeyCode::Home if key.state.contains(KeyEventState::KEYPAD) => *b"K1",
        KeyCode::Home => *b"kh",
        KeyCode::End if key.state.contains(KeyEventState::KEYPAD) => *b"K4",
        KeyCode::End => *b"@7",
        KeyCode::Insert => *b"kI",
        KeyCode::Delete => *b"kD",
        KeyCode::PageUp => *b"kP",
        KeyCode::PageDown => *b"kN",
        KeyCode::BackTab => *b"kB",
        KeyCode::F(n @ 1..=9) => [b'k', b'0' + n],
        KeyCode::F(10) => *b"k;",
        KeyCode::F(n @ 11..=12) => [b'F', b'0' + n - 10],
        code => panic!("unexpected code: {code:?}"),
    };
    json!({"chars":[128,code[0],code[1]]})
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let input: Value = serde_json::from_str(&text)?;
    let mut decoder = InputDecoder::default();
    if input["alt"].as_bool().unwrap_or(false) {
        decoder.bind(
            b"\x1bx",
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT),
        )?;
    }
    if let Some(order) = input["overlap"].as_str() {
        let (first, second) = if order == "short" {
            (b"\x1bx".as_slice(), b"\x1bxy".as_slice())
        } else {
            (b"\x1bxy".as_slice(), b"\x1bx".as_slice())
        };
        decoder.bind(first, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT))?;
        decoder.bind(second, KeyEvent::new(KeyCode::Char('y'), KeyModifiers::ALT))?;
    }
    let mut events = Vec::new();
    let mut pending = Vec::new();
    for chunk in input["chunks"].as_array().ok_or("chunks required")? {
        events.extend(
            if chunk.is_null() {
                decoder.expire()
            } else {
                decoder.push(&serde_json::from_value::<Vec<u8>>(chunk.clone())?)
            }
            .into_iter()
            .map(observed),
        );
        pending.push(decoder.needs_timeout());
    }
    println!("{}", json!({"events":events,"pending":pending}));
    Ok(())
}
