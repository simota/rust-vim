use std::{
    io::{self, Write},
    panic::{AssertUnwindSafe, catch_unwind},
    process::Command,
};
fn main() -> io::Result<()> {
    let mode = std::env::args().nth(1).unwrap();
    let terminal = rv_tui::Terminal::enter()?;
    let mut entered = false;
    let result = catch_unwind(AssertUnwindSafe(|| {
        terminal.with_cooked_mode(|| {
            entered = true;
            if mode == "spawn-error" {
                Command::new("/rust-vim-missing-shell").status()?;
                return Ok(());
            }
            let script = if mode == "success" {
                "printf 'COOKED_READY\\n'; read line; printf 'CHILD:%s\\n' \"$line\"; stty -echo"
            } else {
                "stty -echo"
            };
            let mut command = rust_vim::fileio::prepare_shell_command(
                std::path::Path::new("/bin/sh").into(),
                std::ffi::OsStr::new(""),
                std::ffi::OsStr::new(script),
                &std::env::current_dir()?,
            )
            .map_err(|error| io::Error::other(error.0))?;
            let status = command.status()?;
            assert!(status.success());
            if mode == "error" {
                return Err(io::Error::other("work failed"));
            }
            assert_ne!(mode, "panic", "work panic");
            Ok(())
        })
    }));
    assert!(entered, "cooked callback was not entered");
    match mode.as_str() {
        "success" => assert!(result.unwrap().is_ok()),
        "spawn-error" | "error" => assert!(result.unwrap().is_err()),
        "panic" => assert!(result.is_err()),
        _ => panic!("unknown mode"),
    }
    println!("RAW_RETURN");
    io::stdout().flush()?;
    assert!(matches!(rv_tui::read()?, rv_tui::TerminalEvent::Key(_)));
    drop(terminal);
    println!("RESTORED");
    Ok(())
}
