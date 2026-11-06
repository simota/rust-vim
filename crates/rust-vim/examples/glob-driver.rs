use std::ffi::OsString;
fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let values: Vec<bool> = args[1..]
        .iter()
        .map(|name| rust_vim::fileio::glob_component_matches(&args[0], name).unwrap())
        .collect();
    println!("{}", serde_json::to_string(&values).unwrap());
}
