use std::{
    ffi::OsString,
    io::Read,
    os::unix::ffi::OsStringExt,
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
    let result = rust_vim::fileio::run_filter_command(settings, &shq, &script, &body, &cwd);
    let value = match result {
        Ok(result) => serde_json::json!({"code":result.status.code(),"output":result.output}),
        Err(error) => serde_json::json!({"error":error.0}),
    };
    println!("{value}");
    Ok(())
}
