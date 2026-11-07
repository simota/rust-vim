use std::{
    ffi::OsString,
    io::Read,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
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
    let shellquote = bytes("shellquote")?;
    let script = bytes("script")?;
    let cwd = PathBuf::from(input["cwd"].as_str().unwrap());
    let command = rust_vim::fileio::prepare_shell_command(
        rust_vim::fileio::ExpansionShell {
            program: Path::new(&shell),
            command_flag: &flag,
            xquote: &quote,
            xescape: &escape,
        },
        &shellquote,
        &script,
        &cwd,
    )
    .map_err(|error| std::io::Error::other(error.0))?;
    let argv: Vec<Vec<u8>> = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    println!(
        "{}",
        serde_json::json!({"argv":argv,"cwd":command.get_current_dir().unwrap().as_os_str().as_bytes()})
    );
    Ok(())
}
