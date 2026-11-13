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
        messages: Vec<rv_engine::MessageLine>,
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
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    editor.set_resolved_home_directory(
        home.as_ref()
            .and_then(|path| std::fs::canonicalize(path).ok()),
    );
    editor.set_home_directory(home);
    let command = std::env::args().nth(1).unwrap();
    let name = std::env::args().nth(2).unwrap_or_else(|| "shell".into());
    if let Some(setup) = std::env::args()
        .nth(3)
        .filter(|arg| arg != "--full-message")
    {
        use std::os::unix::ffi::OsStringExt;
        let (value, format): (Vec<u8>, String) = serde_json::from_str(&setup).unwrap();
        let Effect::LoadFile { request, .. } = editor.open_file("option-display".into())[0] else {
            panic!("load fixture request")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(rv_core::Loaded {
                readonly: false,
                recovery: None,
                text: "abcdef".into(),
                options: rv_core::FileOptions {
                    format: match format.as_str() {
                        "unix" => rv_core::FileFormat::Unix,
                        "dos" => rv_core::FileFormat::Dos,
                        "mac" => rv_core::FileFormat::Mac,
                        _ => panic!("file format fixture"),
                    },
                    ..Default::default()
                },
                roundtrip_warning: false,
                meta: None,
            }),
        });
        editor
            .set_option(&name, OptionValue::Str(std::ffi::OsString::from_vec(value)))
            .unwrap();
    }
    let mut effects = editor.execute_ex(&command);
    while let Some(effect) = effects.pop() {
        let Effect::ExpandOption {
            request,
            value,
            identifiers,
        } = effect
        else {
            panic!("unexpected effect: {effect:?}")
        };
        let control = rust_vim::fileio::ExpansionControl::default();
        let result = rust_vim::fileio::expand_option_environment_with_identifiers(
            &value,
            &identifiers,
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
    let value = if name == "option-restore" {
        [
            "number",
            "shiftwidth",
            "ignorecase",
            "readonly",
            "binary",
            "shell",
            "history",
            "more",
        ]
        .map(|name| {
            [
                json_value(editor.option(name).expect("local option")),
                json_value(editor.global_option(name).expect("global option")),
            ]
        })
        .into()
    } else if name == "set-errors" {
        [
            "shiftwidth",
            "number",
            "history",
            "shellcmdflag",
            "shell",
            "ambiwidth",
        ]
        .map(|name| json_value(editor.option(name).expect("observed option")))
        .into()
    } else if name == "typed" {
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
            if failed.get() && !std::env::args().any(|arg| arg == "--full-message") {
                serde_json::Value::Null
            } else if std::env::args().nth(3).is_some() {
                serde_json::json!(editor.message_bytes())
            } else {
                serde_json::json!(editor.message())
            }
        ])
    );
}
