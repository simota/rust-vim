use rv_engine::{Editor, Effect, ExHandler};
use std::{cell::Cell, rc::Rc};
struct ObservedExecutor(Rc<Cell<bool>>);
impl ExHandler for ObservedExecutor {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        let result = rv_ex::Executor.execute(editor, command);
        self.0.set(result.is_err());
        result
    }
}
use serde_json::{Value, json};
use std::io::Read;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    let input: Value = serde_json::from_str(&text)?;
    let commands: Vec<String> = serde_json::from_value(input["commands"].clone())?;
    let names: Vec<[u8; 2]> = serde_json::from_value(input["names"].clone())?;
    let failed = Rc::new(Cell::new(false));
    let mut reports = Vec::new();
    let mut editor =
        Editor::with_text("abc".into()).with_ex_handler(Rc::new(ObservedExecutor(failed.clone())));
    if input["terminal_profile"].as_bool().unwrap_or(false) {
        rust_vim::input::configure_terminal_profile(&mut editor);
    }
    for command in commands {
        let effects = editor.execute_ex(&command);
        assert!(effects.is_empty(), "{effects:?}");
        reports.push(json!({"failed": failed.get(), "message": if failed.get() { None } else { editor.message() }}));
    }
    let values: Vec<Vec<u8>> = names
        .iter()
        .map(|name| {
            let value = if input["output_terminal_codes"].as_bool() == Some(true) {
                editor.output_terminal_code(*name)
            } else {
                editor.terminal_code(*name)
            };
            value.unwrap_or_default().to_vec()
        })
        .collect();
    let mut result = json!({"error":editor.message(),"values":values,"text":editor.buffer().text(),"cursor":[editor.cursor().0+1,editor.cursor().1+1]});
    if input["reports"].as_bool().unwrap_or(false) {
        result.as_object_mut().unwrap().remove("error");
        result["reports"] = json!(reports);
    }
    println!("{result}");
    Ok(())
}
