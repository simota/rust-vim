//! Run the production application with an explicitly configured input protocol.
use std::{io, path::PathBuf};
fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(
        args.next()
            .ok_or_else(|| io::Error::other("terminal codes file"))?,
    );
    let codes: Vec<([u8; 2], Vec<u8>)> = serde_json::from_slice(&std::fs::read(path)?)?;
    let mut editor = rv_engine::Editor::default();
    for (name, bytes) in codes {
        editor.set_terminal_code(name, bytes);
    }
    rust_vim::app::run(args, editor)
}
