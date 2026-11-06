use rv_engine::{Editor, ExHandler, OptionValue};
use std::os::unix::ffi::OsStrExt;
fn main() {
    let mut editor = Editor::default();
    editor
        .set_option_default(
            "shell",
            OptionValue::Str(std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into())),
        )
        .unwrap();
    let command = std::env::args().nth(1).unwrap();
    let name = std::env::args().nth(2).unwrap_or_else(|| "shell".into());
    let failed = rv_ex::Executor.execute(&mut editor, &command).is_err();
    let Some(OptionValue::Str(value)) = editor.option(&name) else {
        unreachable!()
    };
    println!(
        "{}",
        serde_json::json!([
            value.as_bytes(),
            failed,
            if failed { None } else { editor.message() }
        ])
    );
}
