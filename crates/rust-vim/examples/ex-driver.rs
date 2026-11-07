//! Ex差分用。実際のファイルI/Oを完了させてから次の打鍵へ進む。
use rv_engine::{Editor, Effect, Event, Key};
use std::{collections::VecDeque, env, fs, io, rc::Rc};

fn deliver(editor: &mut Editor, effects: Vec<Effect>) {
    let mut pending = VecDeque::from(effects);
    while let Some(effect) = pending.pop_front() {
        let event = match effect {
            Effect::ExpandOption { request, value } => Event::OptionExpanded {
                request,
                result: rust_vim::fileio::expand_option_environment(
                    &value,
                    |name| env::var_os(name),
                    rust_vim::fileio::option_user_home,
                    rust_vim::fileio::ExpansionControl::default(),
                ),
            },
            Effect::ExpandFilename {
                request,
                pattern,
                shell,
                command_flag,
                shell_xquote,
                shell_xescape,
            } => {
                let cwd = std::env::current_dir();

                let result = cwd
                    .map_err(|error| rv_core::IoError(error.to_string()))
                    .and_then(|cwd| {
                        rust_vim::fileio::resolve_ex_filename_pattern_diagnostics(
                            &pattern,
                            &cwd,
                            rust_vim::fileio::ExpansionShell {
                                program: &shell,
                                command_flag: &command_flag,
                                xquote: &shell_xquote,
                                xescape: &shell_xescape,
                            },
                            |name| std::env::var_os(name),
                            rust_vim::fileio::ExpansionControl::default(),
                        )
                    });
                match result {
                    Ok(rust_vim::fileio::FilenameExpansion::Resolved(path)) => {
                        Event::FilenameResolved {
                            request,
                            result: Ok(path),
                        }
                    }
                    Ok(rust_vim::fileio::FilenameExpansion::Skipped) => {
                        Event::FilenameExpansionSkipped { request }
                    }
                    Ok(rust_vim::fileio::FilenameExpansion::Warned { path, warning }) => {
                        Event::FilenameExpansionWarned {
                            request,
                            path,
                            warning,
                        }
                    }
                    Err(error) => Event::FilenameResolved {
                        request,
                        result: Err(error),
                    },
                }
            }
            Effect::ModifyFilename {
                request,
                path,
                modifiers,
            } => Event::FilenameResolved {
                request,
                result: env::current_dir()
                    .map_err(|error| rv_core::IoError(error.to_string()))
                    .and_then(|cwd| {
                        let home_directory = env::var_os("HOME").map(std::path::PathBuf::from);
                        rust_vim::fileio::resolve_filename_modifiers(
                            &path,
                            &modifiers,
                            &cwd,
                            home_directory.as_deref(),
                        )
                    }),
            },
            Effect::ResolveFilename { request, path } => Event::FilenameResolved {
                request,
                result: env::current_dir()
                    .map(|cwd| rust_vim::fileio::absolute_filename(&path, &cwd).into())
                    .map_err(|error| rv_core::IoError(error.to_string())),
            },
            Effect::LoadFile { request, path } => Event::FileLoaded {
                request,
                result: rust_vim::fileio::load_file(&path),
            },
            Effect::SaveFile {
                request,
                path,
                snapshot,
                options,
            } => Event::FileSaved {
                request,
                result: rust_vim::fileio::save_file(&path, &snapshot, &options),
            },
            Effect::ScrollSubstituteConfirmation {
                request,
                snapshot,
                cursor,
                topline,
                top_screen_row,
                cols,
                rows,
                up,
            } => {
                let (topline, top_screen_row) = rv_view::scroll_substitute_confirmation(
                    &snapshot,
                    cursor,
                    (topline, top_screen_row),
                    (cols, rows),
                    up,
                );
                Event::SubstituteConfirmationScrolled {
                    request,
                    topline,
                    top_screen_row,
                }
            }
            Effect::ContinueInput => Event::ContinueInput,
            effect => panic!("unexpected Ex fixture effect: {effect:?}"),
        };
        pending.extend(editor.handle(event));
    }
}
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor
        .set_option_default(
            "shell",
            rv_engine::OptionValue::Str(
                std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into()),
            ),
        )
        .expect("shell option");
    let effects = editor.open_file(rust_vim::fileio::startup_filename(
        std::path::Path::new(&args[1]),
        &env::current_dir()?,
    ));
    deliver(&mut editor, effects);
    let input = fs::read_to_string(&args[2])?;
    let mut finish_visual_observation = false;
    let keys = if args.get(3).map(String::as_str) == Some("--commands") {
        let program: serde_json::Value = serde_json::from_str(&input)?;
        finish_visual_observation = program["finish_visual_observation"]
            .as_bool()
            .unwrap_or(false);
        if let Some(registers) = program["registers"].as_array() {
            for register in registers {
                let name = rv_engine::RegisterName::new(
                    register[0].as_str().unwrap().chars().next().unwrap(),
                )
                .unwrap();
                assert!(editor.set_register(
                    name,
                    rv_engine::Register {
                        text: register[1].as_str().unwrap().into(),
                        kind: if register[2] == "V" {
                            rv_engine::RegisterKind::Linewise
                        } else {
                            rv_engine::RegisterKind::Charwise
                        },
                    }
                ));
            }
        }
        for command in program["commands"].as_array().unwrap() {
            let effects = editor.execute_ex(command.as_str().unwrap());
            deliver(&mut editor, effects);
        }
        program["keys"].as_str().unwrap_or("").to_owned()
    } else {
        input
    };
    for c in keys.chars() {
        let effects = editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' | '\n' => Key::Enter,
            c => Key::Char(c),
        }));
        deliver(&mut editor, effects);
    }
    if finish_visual_observation && matches!(editor.mode(), rv_engine::Mode::Visual { .. }) {
        let effects = editor.handle(Event::Key(Key::Escape));
        deliver(&mut editor, effects);
    }
    let (line, byte) = editor.cursor();
    let byte = editor
        .buffer()
        .native_byte_column(rv_core::Pos { line, byte })
        .unwrap();
    let marks: std::collections::BTreeMap<_, _> =
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.'`\"<>"
            .chars()
            .map(|name| {
                (
                    name.to_string(),
                    editor.mark(name).map_or([0, 0], |pos| {
                        [
                            pos.line + 1,
                            editor.buffer().native_byte_column(pos).unwrap() + 1,
                        ]
                    }),
                )
            })
            .collect();
    let mut registers = editor.registers();
    let special = editor.special_registers();
    for name in ".:/%#".chars() {
        registers.insert(name.to_string(), special[&name.to_string()].clone());
    }
    println!(
        "{}",
        serde_json::json!({
            "text": editor.buffer().text(), "cursor": [line+1,byte+1],
            "marks": marks, "registers": registers,
        })
    );
    Ok(())
}
