use rv_engine::Editor;
use serde_json::{Value, json};
use std::io::Read;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let input: Value = serde_json::from_str(&text)?;
    let commands: Vec<String> = serde_json::from_value(input["commands"].clone())?;
    let names: Vec<[u8; 2]> = serde_json::from_value(input["names"].clone())?;
    let mut editor =
        Editor::with_text("abc".into()).with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    for command in commands {
        let effects = editor.execute_ex(&command);
        assert!(effects.is_empty(), "{effects:?}");
    }
    let values: Vec<Vec<u8>> = names
        .iter()
        .map(|name| editor.terminal_code(*name).unwrap_or(&[]).to_vec())
        .collect();
    println!(
        "{}",
        json!({"error":editor.message(),"values":values,"text":editor.buffer().text(),"cursor":[editor.cursor().0+1,editor.cursor().1+1]})
    );
    Ok(())
}
