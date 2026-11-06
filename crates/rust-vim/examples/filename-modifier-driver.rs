use std::{os::unix::ffi::OsStrExt, path::PathBuf};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let cwd = PathBuf::from(args.next().expect("cwd"));
    let home = PathBuf::from(args.next().expect("home"));
    let modifiers = args.next().expect("modifiers").into_string().unwrap();
    let paths: Vec<_> = args
        .map(|path| {
            let (path, used) = rust_vim::fileio::path_modifiers(
                &PathBuf::from(path),
                &modifiers,
                &cwd,
                Some(&home),
            );
            (path.as_os_str().as_bytes().to_vec(), used)
        })
        .collect();
    println!("{}", serde_json::to_string(&paths).unwrap());
}
