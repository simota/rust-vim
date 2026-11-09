//! filter inputの設定と実write境界をNativeへ照合する専用driver。
use rv_core::{Buffer, Encoding, FileFormat, FileOptions};
use rv_engine::{Effect, RequestId, ShellIoMode, ShellIoOptions};
use std::{ffi::OsStr, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(
        std::env::args_os().nth(1).expect("program"),
    )?)?;
    let body = std::fs::read_to_string(input["source"].as_str().unwrap())?;
    let buffer = Buffer::new(body.strip_suffix('\n').unwrap_or(&body).to_owned());
    let snapshot = buffer.snapshot();
    let options = FileOptions {
        encoding: match input["codec"].as_str().unwrap() {
            "utf-8" => Encoding::Utf8,
            "latin1" => Encoding::Latin1,
            "cp932" => Encoding::Cp932,
            "sjis" => Encoding::Sjis,
            "euc-jp" => Encoding::EucJp,
            name => Encoding::Named(name.into()),
        },
        format: match input["format"].as_str().unwrap() {
            "unix" => FileFormat::Unix,
            "dos" => FileFormat::Dos,
            "mac" => FileFormat::Mac,
            _ => unreachable!(),
        },
        endofline: body.ends_with('\n'),
        bom: input["bom"].as_bool().unwrap(),
    };
    let mode = ShellIoMode::Replace;
    let shell_io = ShellIoOptions::default();
    let command = OsStr::new(input["command"].as_str().unwrap());
    let result = if input["prepared"].as_bool().unwrap_or(true) {
        let request = RequestId(1);
        let effect = Effect::RunFilter {
            request,
            command: command.into(),
            shell: "/bin/sh".into(),
            command_flag: "-c".into(),
            shellquote: "".into(),
            xquote: "".into(),
            xescape: "".into(),
            lines: 0..snapshot.line_count(),
            snapshot,
            options: options.clone(),
            mode,
            shell_io,
        };
        let prepared = rust_vim::shell::PreparedFilters::default();
        prepared
            .prepare(request, &effect)
            .map_err(|error| std::io::Error::other(error.error.0))?;
        prepared
            .take(request)
            .expect("owned preparation")
            .run()
            .map_err(|error| std::io::Error::other(error.0))?
    } else {
        rust_vim::shell::run_shell_io_snapshot_configured(
            rust_vim::fileio::ExpansionShell {
                program: Path::new("/bin/sh"),
                command_flag: OsStr::new("-c"),
                xquote: OsStr::new(""),
                xescape: OsStr::new(""),
            },
            OsStr::new(""),
            command,
            rust_vim::shell::FilterInput {
                lines: 0..snapshot.line_count(),
                snapshot: &snapshot,
                options: options.clone(),
            },
            &std::env::current_dir()?,
            rust_vim::fileio::ShellIoConfig {
                mode,
                options: &shell_io,
            },
        )
        .map_err(|error| std::io::Error::other(error.0))?
    };
    assert!(result.status.success());
    let saved = rust_vim::fileio::encode_output(
        result.output.expect("nonempty filter output"),
        FileOptions {
            encoding: Encoding::Utf8,
            format: FileFormat::Unix,
            endofline: options.endofline,
            bom: options.bom,
        },
        false,
    )?;
    std::fs::write(input["saved"].as_str().unwrap(), saved)?;
    println!(
        "{}",
        serde_json::json!({"code":result.status.code(),"no_eol":result.no_eol})
    );
    Ok(())
}
