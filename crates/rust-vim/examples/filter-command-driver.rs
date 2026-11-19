use std::{
    ffi::OsString,
    io::Read,
    os::unix::ffi::OsStringExt,
    path::{Path, PathBuf},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    if let Some(path) = std::env::args_os().nth(1) {
        input = std::fs::read_to_string(path)?;
    } else {
        std::io::stdin().read_to_string(&mut input)?;
    }
    let input: serde_json::Value = serde_json::from_str(&input)?;
    let bytes = |key: &str| -> Result<OsString, serde_json::Error> {
        Ok(OsString::from_vec(serde_json::from_value(
            input[key].clone(),
        )?))
    };
    let shell = bytes("shell")?;
    let flag = bytes("flag")?;
    let quote = bytes("quote")?;
    let escape = bytes("escape")?;
    let shq = bytes("shellquote")?;
    let script = bytes("script")?;
    let cwd = PathBuf::from(input["cwd"].as_str().unwrap());
    let body: Vec<u8> = serde_json::from_value(input["input"].clone())?;
    let settings = rust_vim::fileio::ExpansionShell {
        program: Path::new(&shell),
        command_flag: &flag,
        xquote: &quote,
        xescape: &escape,
    };
    let options = rv_engine::ShellIoOptions {
        no_eol_at_end: false,
        file_options: rv_engine::FileIoOptions::default(),
        temporary: input["temporary"].as_bool().unwrap_or(true),
        redirect: if input.get("redirect").is_some() {
            bytes("redirect")?
        } else {
            ">%s 2>&1".into()
        },
        silence: rv_engine::ExSilence::Inherit,
    };
    let mode = match input["mode"].as_str() {
        Some("read") => rv_engine::ShellIoMode::Read,
        Some("write") => rv_engine::ShellIoMode::Write,
        _ => rv_engine::ShellIoMode::Replace,
    };
    let result = rust_vim::fileio::run_shell_io_command_configured(
        settings,
        &shq,
        &script,
        (mode != rv_engine::ShellIoMode::Read).then_some(body.as_slice()),
        &cwd,
        rust_vim::fileio::ShellIoConfig {
            mode,
            options: &options,
        },
    );
    let value = match result {
        Ok(result) => serde_json::json!({"code":result.status.code(),"output":result.output}),
        Err(error) => serde_json::json!({"error":error.0}),
    };
    println!("{value}");
    Ok(())
}
