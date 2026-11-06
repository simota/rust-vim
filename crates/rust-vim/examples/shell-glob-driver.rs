use std::{os::unix::ffi::OsStrExt, path::PathBuf};
fn main() {
    let mut args = std::env::args_os().skip(1);
    let shell = PathBuf::from(args.next().unwrap());
    let cwd = PathBuf::from(args.next().unwrap());
    let keep = args.next().unwrap() == "keep";
    let values: Vec<_> = args
        .map(|pattern| {
            rust_vim::fileio::shell_expand_paths(&PathBuf::from(pattern), &cwd, &shell, keep)
                .unwrap()
                .iter()
                .map(|path| path.as_os_str().as_bytes().to_vec())
                .collect::<Vec<_>>()
        })
        .collect();
    println!("{}", serde_json::to_string(&values).unwrap());
}
