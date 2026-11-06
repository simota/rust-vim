use rv_engine::{Editor, Effect, Event, ExHandler, OptionValue};
use std::{cell::Cell, rc::Rc};
struct ObservedExecutor(Rc<Cell<bool>>);
impl ExHandler for ObservedExecutor {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        let result = rv_ex::Executor.execute(editor, command);
        if result.is_err() {
            self.0.set(true);
        }
        result
    }
    fn resume_option(
        &self,
        editor: &mut Editor,
        command: &str,
        messages: Vec<String>,
    ) -> Result<Vec<Effect>, String> {
        let result = rv_ex::Executor.resume_option(editor, command, messages);
        if result.is_err() {
            self.0.set(true);
        }
        result
    }
}
use std::os::unix::ffi::OsStrExt;
fn main() {
    let failed = Rc::new(Cell::new(false));
    let mut editor = Editor::default().with_ex_handler(Rc::new(ObservedExecutor(failed.clone())));
    editor
        .set_option_default(
            "shell",
            OptionValue::Str(std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into())),
        )
        .unwrap();
    let command = std::env::args().nth(1).unwrap();
    let name = std::env::args().nth(2).unwrap_or_else(|| "shell".into());
    let mut effects = editor.execute_ex(&command);
    while let Some(effect) = effects.pop() {
        let Effect::ExpandOption { request, value } = effect else {
            panic!("unexpected effect: {effect:?}")
        };
        let control = rust_vim::fileio::ExpansionControl::default();
        let result = rust_vim::fileio::expand_option_environment(
            &value,
            |name| std::env::var_os(name),
            rust_vim::fileio::option_user_home,
            control,
        );
        if result.is_err() {
            failed.set(true);
        }
        effects.extend(editor.handle(Event::OptionExpanded { request, result }));
    }
    fn json_value(value: &OptionValue) -> serde_json::Value {
        match value {
            OptionValue::Str(value) => serde_json::json!(value.as_bytes()),
            OptionValue::Bool(value) => serde_json::json!(u8::from(*value)),
            OptionValue::Int(value) => serde_json::json!(value),
        }
    }
    let value = if name == "typed" {
        [
            "incsearch",
            "hlsearch",
            "ignorecase",
            "smartcase",
            "timeout",
            "ttimeout",
            "timeoutlen",
            "ttimeoutlen",
        ]
        .into_iter()
        .map(|name| {
            (
                name.to_owned(),
                json_value(editor.option(name).expect("typed option")),
            )
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
    } else {
        json_value(editor.option(&name).expect("observed option"))
    };
    println!(
        "{}",
        serde_json::json!([
            value,
            failed.get(),
            if failed.get() { None } else { editor.message() }
        ])
    );
}
