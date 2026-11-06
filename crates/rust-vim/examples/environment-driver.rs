use std::{os::unix::ffi::OsStrExt, path::PathBuf};
fn main() {
    let values: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|path| {
            rust_vim::fileio::expand_environment(&PathBuf::from(path), |name| {
                assert_eq!(name, "RV_PATH_TEST");
                std::env::var_os(name)
            })
            .as_os_str()
            .as_bytes()
            .to_vec()
        })
        .collect();
    println!("{}", serde_json::to_string(&values).unwrap());
}
