//! Ex差分用。実際のファイルI/Oを完了させてから次の打鍵へ進む。
use rv_engine::{Editor, Effect, Event, Key, TimerId};
use std::{collections::VecDeque, env, fs, io, rc::Rc, time::Duration};

#[derive(Default)]
struct Driver {
    observe_quit: bool,
    quit: bool,
    interrupt_readonly: bool,
    readonly_warnings: usize,
    readonly_warning_time: Option<isize>,
    prepared: rust_vim::shell::PreparedFilters,
    now: Duration,
    timers: Vec<(Duration, TimerId)>,
}
impl Driver {
    fn deliver(&mut self, editor: &mut Editor, effects: Vec<Effect>) {
        if editor.history_restore_needs_preparation() {
            rv_view::ensure_cursor_visible(editor);
        }
        let mut pending = VecDeque::from(effects);
        while let Some(effect) = pending.pop_front() {
            let event = match effect {
                Effect::PrepareFilter { request, filter } => Event::FilterPrepared {
                    request,
                    result: self.prepared.prepare(request, &filter),
                },
                Effect::WarnReadonly { request } => {
                    if let Some(time) = self.readonly_warning_time {
                        editor.set_time(time);
                    }
                    self.readonly_warnings += 1;
                    Event::ReadonlyWarningDone {
                        request,
                        interrupted: self.interrupt_readonly,
                    }
                }
                Effect::RunFilter {
                    request,
                    command,
                    shell,
                    command_flag,
                    shellquote,
                    xquote,
                    xescape,
                    snapshot,
                    lines,
                    options,
                    mode,
                    shell_io,
                } => Event::FilterDone {
                    request,
                    result: if let Some(ready) = self.prepared.take(request) {
                        ready.run()
                    } else {
                        env::current_dir()
                            .map_err(|error| rv_core::IoError(error.to_string()))
                            .and_then(|cwd| {
                                rust_vim::shell::run_shell_io_snapshot_configured(
                                    rust_vim::fileio::ExpansionShell {
                                        program: &shell,
                                        command_flag: &command_flag,
                                        xquote: &xquote,
                                        xescape: &xescape,
                                    },
                                    &shellquote,
                                    &command,
                                    rust_vim::shell::FilterInput {
                                        snapshot: &snapshot,
                                        lines,
                                        options,
                                    },
                                    &cwd,
                                    rust_vim::fileio::ShellIoConfig {
                                        mode,
                                        options: &shell_io,
                                    },
                                )
                            })
                    },
                },
                Effect::RunShell {
                    request,
                    silence,
                    command,
                    shell,
                    command_flag,
                    shellquote,
                    xquote,
                    xescape,
                    ..
                } => Event::ShellDone {
                    request,
                    result: rust_vim::shell::run_captured_with_silence(
                        &command,
                        &shell,
                        &command_flag,
                        &shellquote,
                        &xquote,
                        &xescape,
                        silence,
                    ),
                },
                Effect::FormatHistoryTimes {
                    request,
                    now,
                    timestamps,
                } => Event::HistoryTimesFormatted {
                    request,
                    result: rust_vim::format_history_times(now, &timestamps),
                },

                Effect::ExpandOption {
                    request,
                    value,
                    identifiers,
                } => Event::OptionExpanded {
                    request,
                    result: rust_vim::fileio::expand_option_environment_with_identifiers(
                        &value,
                        &identifiers,
                        |name| env::var_os(name),
                        rust_vim::fileio::option_user_home,
                        rust_vim::fileio::ExpansionControl::default(),
                    ),
                },
                Effect::CompleteFilename {
                    request,
                    pattern,
                    context,
                } => {
                    let result = env::current_dir()
                        .map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            rust_vim::fileio::complete_filename_candidates_with_diagnostics(
                                &pattern,
                                &cwd,
                                &context,
                                rust_vim::fileio::ExpansionControl::default(),
                            )
                        });
                    match result {
                        Ok(completion) if completion.diagnostics.is_empty() => {
                            Event::FilenameCompletionDone {
                                request,
                                result: Ok(completion.candidates),
                            }
                        }
                        Ok(completion) => Event::FilenameCompletionWarned {
                            request,
                            candidates: completion.candidates,
                            diagnostics: completion.diagnostics,
                        },
                        Err(error) => Event::FilenameCompletionDone {
                            request,
                            result: Err(error),
                        },
                    }
                }
                Effect::ExpandFilename {
                    identifiers,
                    matching,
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
                            rust_vim::fileio::resolve_ex_filename_pattern_with_options(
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
                                &identifiers,
                                &matching,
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
                Effect::ExpandFilenameEnvironment {
                    request,
                    path,
                    identifiers,
                } => Event::FilenameResolved {
                    request,
                    result: rust_vim::fileio::resolve_filename_environment(
                        &path,
                        &identifiers,
                        Default::default(),
                    ),
                },
                Effect::ModifyFilename {
                    request,
                    path,
                    modifiers,
                    options,
                } => Event::FilenameResolved {
                    request,
                    result: env::current_dir()
                        .map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            let home_directory = env::var_os("HOME").map(std::path::PathBuf::from);
                            rust_vim::fileio::resolve_filename_modifiers_controlled(
                                &path,
                                &modifiers,
                                &cwd,
                                home_directory.as_deref(),
                                &options,
                                Default::default(),
                            )
                        }),
                },
                Effect::MatchFilename {
                    request,
                    path,
                    candidates,
                    ignore_case,
                    same_file,
                } => Event::FilenameResolved {
                    request,
                    result: env::current_dir()
                        .map(|cwd| {
                            rust_vim::fileio::match_filename_alias(
                                path,
                                &candidates,
                                &cwd,
                                ignore_case,
                                same_file,
                            )
                        })
                        .map_err(|error| rv_core::IoError(error.to_string())),
                },
                Effect::ResolveFilename { request, path } => Event::FilenameResolved {
                    request,
                    result: env::current_dir()
                        .map(|cwd| rust_vim::fileio::absolute_filename(&path, &cwd).into())
                        .map_err(|error| rv_core::IoError(error.to_string())),
                },
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                } => {
                    if let Some(format) =
                        rust_vim::fileio::file_read_initial_format(&path, options.clone())
                    {
                        pending
                            .extend(editor.handle(Event::FileReadInitialized { request, format }));
                    }
                    rust_vim::fileio::load_file_configured_event(request, &path, options)
                }
                Effect::LoadFile { request, path } => {
                    rust_vim::fileio::load_file_configured_event(request, &path, Default::default())
                }
                Effect::SaveFile {
                    request,
                    path,
                    snapshot,
                    options,
                } => {
                    if let Some(diagnostic) =
                        rust_vim::fileio::preflight_file_write_diagnostic(&path, &options)
                    {
                        Event::FileWriteRefused {
                            request,
                            diagnostic,
                        }
                    } else {
                        if rust_vim::fileio::file_write_initializes(&path, &options) {
                            pending.extend(editor.handle(Event::FileWriteInitialized { request }));
                        }
                        let result = rust_vim::fileio::save_file(&path, &snapshot, &options);
                        Event::FileSaved { request, result }
                    }
                }
                Effect::ScrollSubstituteConfirmation {
                    request,
                    snapshot,
                    cursor,
                    topline,
                    top_screen_row,
                    rows,
                    up,
                    metrics,
                } => {
                    let (topline, top_screen_row) =
                        rv_view::scroll_substitute_confirmation_with_metrics(
                            &snapshot,
                            cursor,
                            (topline, top_screen_row),
                            (metrics.columns, rows),
                            up,
                            metrics,
                        );
                    Event::SubstituteConfirmationScrolled {
                        request,
                        topline,
                        top_screen_row,
                    }
                }
                Effect::SetTimer { id, after } => {
                    self.timers.push((self.now + after, id));
                    continue;
                }
                Effect::SearchHighlights(request) => {
                    let Some(result) = request.run(|| false).transpose() else {
                        continue;
                    };
                    Event::SearchHighlighted {
                        request: request.id,
                        result,
                    }
                }
                Effect::CancelSearchHighlights => continue,
                Effect::ContinueInput => Event::ContinueInput,
                Effect::Quit if self.observe_quit => {
                    self.quit = true;
                    return;
                }
                effect => panic!("unexpected Ex fixture effect: {effect:?}"),
            };
            let effects = editor.handle(event);
            if editor.history_restore_needs_preparation() {
                rv_view::ensure_cursor_visible(editor);
            }
            pending.extend(effects);
            self.prepared.retain_pending(editor);
        }
    }
    fn advance(&mut self, editor: &mut Editor, elapsed: Duration) {
        self.now += elapsed;
        while let Some(index) = self
            .timers
            .iter()
            .position(|(deadline, _)| *deadline <= self.now)
        {
            let (_, id) = self.timers.remove(index);
            let effects = editor.handle(Event::Timer(id));
            self.deliver(editor, effects);
        }
    }
}
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().collect();
    let input = fs::read_to_string(&args[2])?;
    let program: Option<serde_json::Value> =
        if args.get(3).map(|arg| arg.as_os_str()) == Some(std::ffi::OsStr::new("--commands")) {
            Some(serde_json::from_str(&input)?)
        } else {
            None
        };
    let defer_startup_argument = program
        .as_ref()
        .is_some_and(|program| program["defer_startup_argument"].as_bool().unwrap_or(false));
    let startup_cursor = program
        .as_ref()
        .is_some_and(|program| program["startup_cursor"].as_bool().unwrap_or(false));
    let mut driver = Driver::default();
    let mut key_delay = Duration::ZERO;
    let mut finish_wait = Duration::ZERO;
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    rust_vim::app::apply_process_option_defaults(&mut editor);
    editor
        .set_option_default(
            "shell",
            rv_engine::OptionValue::Str(
                std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into()),
            ),
        )
        .expect("shell option");
    let directory = env::current_dir();
    if let Ok(directory) = &directory {
        editor.set_working_directory(directory.clone());
    }
    // 初期名が空なら、実際の無名初期バッファをそのまま使う。
    if !args[1].is_empty() {
        let path = rust_vim::fileio::startup_filename(std::path::Path::new(&args[1]), &directory?);
        let effects = if defer_startup_argument {
            editor.arm_startup_argument(path);
            Vec::new()
        } else if startup_cursor {
            editor.open_startup_file(path, None)
        } else {
            editor.open_file(path)
        };
        driver.deliver(&mut editor, effects);
    }
    let mut observed_options: Option<Vec<String>> = None;
    let mut observe_option_bytes = false;
    let mut byte_command_output = None;
    let mut observe_file_options = false;
    let mut observe_file_encoding_bytes = false;
    let mut observe_native_text = false;
    let mut observe_native_codepoints = false;
    let mut observe_register_bytes = false;
    let mut observe_message = false;
    let mut observe_output = false;
    let mut observe_range_confirmation = false;
    let mut observed_output = None;
    let mut observe_modified = false;
    let mut command_messages = None;
    let mut observe_roundtrip_warning = false;
    let mut finish_visual_observation = false;
    let mut physical_keys = false;
    let mut time_steps: Option<std::collections::BTreeMap<usize, isize>> = None;
    let keys = if args.get(3).map(|arg| arg.as_os_str()) == Some(std::ffi::OsStr::new("--commands"))
    {
        let program = program.as_ref().expect("command program");
        driver.observe_quit = program["observe_quit"].as_bool().unwrap_or(false);
        driver.interrupt_readonly = program["interrupt_readonly_warning"]
            .as_bool()
            .unwrap_or(false);
        driver.readonly_warning_time = program["readonly_warning_time"]
            .as_i64()
            .map(|time| isize::try_from(time).expect("readonly warning time"));
        observe_register_bytes = program["observe_register_bytes"].as_bool().unwrap_or(false);
        observe_native_text = program["observe_native_text"].as_bool().unwrap_or(false);
        observe_native_codepoints = program["observe_native_codepoints"]
            .as_bool()
            .unwrap_or(false);
        observe_message = program["observe_message"].as_bool().unwrap_or(false);
        observe_output = program["observe_output"].as_bool().unwrap_or(false);
        observe_range_confirmation = program["observe_range_confirmation"]
            .as_bool()
            .unwrap_or(false);
        observe_modified = program["observe_modified"].as_bool().unwrap_or(false);
        if program["observe_command_messages"]
            .as_bool()
            .unwrap_or(false)
        {
            command_messages = Some(Vec::new());
        }
        observe_roundtrip_warning = program["observe_roundtrip_warning"]
            .as_bool()
            .unwrap_or(false);
        observe_file_options = program["observe_file_options"].as_bool().unwrap_or(false);
        observe_file_encoding_bytes = program["observe_file_encoding_bytes"]
            .as_bool()
            .unwrap_or(false);
        observe_option_bytes = program["observe_option_bytes"].as_bool().unwrap_or(false);
        observed_options = program
            .get("observed_options")
            .map(|options| serde_json::from_value(options.clone()))
            .transpose()?;
        physical_keys = program["physical_keys"].as_bool().unwrap_or(false);
        time_steps = program
            .get("time_steps")
            .map(|steps| serde_json::from_value(steps.clone()))
            .transpose()?;
        key_delay = Duration::from_millis(program["key_delay_ms"].as_u64().unwrap_or(0));
        finish_wait = Duration::from_millis(program["finish_wait_ms"].as_u64().unwrap_or(0));
        finish_visual_observation = program["finish_visual_observation"]
            .as_bool()
            .unwrap_or(false);
        for (field, bytes) in [("registers", false), ("byte_registers", true)] {
            if let Some(registers) = program[field].as_array() {
                for register in registers {
                    let name = rv_engine::RegisterName::new(
                        register[0].as_str().unwrap().chars().next().unwrap(),
                    )
                    .unwrap();
                    assert!(
                        editor.set_register(
                            name,
                            rv_engine::Register {
                                text: if bytes {
                                    rv_core::ByteText::from_bytes(
                                        &serde_json::from_value::<Vec<u8>>(register[1].clone())?,
                                    )
                                } else {
                                    register[1].as_str().unwrap().into()
                                },
                                kind: match register[2].as_str().expect("register type") {
                                    "V" => rv_engine::RegisterKind::Linewise,
                                    kind if kind.starts_with('\u{16}') =>
                                        rv_engine::RegisterKind::Blockwise {
                                            width: kind
                                                .strip_prefix('\u{16}')
                                                .expect("block register type")
                                                .parse()
                                                .expect("block width"),
                                        },
                                    _ => rv_engine::RegisterKind::Charwise,
                                },
                            }
                        )
                    );
                }
            }
        }
        for command in program["commands"].as_array().unwrap() {
            if driver.quit {
                break;
            }
            let command = command.as_str().unwrap();
            let effects = if program["setup_as_keys"].as_bool().unwrap_or(false) {
                editor
                    .execute_normal(&format!(":{command}\r"), None, false, "")
                    .unwrap()
            } else {
                editor.execute_ex(command)
            };
            driver.deliver(&mut editor, effects);
            if let Some(messages) = &mut command_messages {
                messages.push(editor.message().map(str::to_owned).or_else(|| {
                    editor
                        .history_output()
                        .map(|output| output.raw_lines().join("\n"))
                }));
            }
        }
        if let Some(commands) = program["byte_commands"].as_array() {
            let mut outputs = Vec::new();
            for (index, command) in commands.iter().enumerate() {
                if driver.quit {
                    break;
                }
                if let Some(time) = program["byte_times"]
                    .get(index)
                    .and_then(serde_json::Value::as_i64)
                {
                    editor.set_time(isize::try_from(time).expect("byte command time"));
                }
                let warnings_before = driver.readonly_warnings;
                let bytes: Vec<u8> = serde_json::from_value(command.clone())?;
                let effects = editor.execute_ex_text(&rv_core::ByteText::from_bytes(&bytes));
                driver.deliver(&mut editor, effects);
                outputs.push(if let Some(output) = editor.history_output() {
                    output.message_lines().map_or_else(
                        || output.raw_lines().join("\n").into_bytes(),
                        |lines| {
                            lines
                                .iter()
                                .enumerate()
                                .fold(Vec::new(), |mut bytes, (index, line)| {
                                    if index > 0 {
                                        bytes.push(b'\n');
                                    }
                                    bytes.extend_from_slice(line.bytes());
                                    bytes
                                })
                        },
                    )
                } else {
                    editor.message_bytes().map_or_else(Vec::new, <[u8]>::to_vec)
                });
                if driver.readonly_warnings > warnings_before {
                    let output = outputs.last_mut().expect("byte command output");
                    if output.is_empty() {
                        output.extend_from_slice(rv_engine::READONLY_WARNING.as_bytes());
                    }
                }
            }
            byte_command_output = Some(outputs);
        }
        program["keys"].as_str().unwrap_or("").to_owned()
    } else {
        input
    };
    let terminal_keys: std::collections::BTreeMap<usize, ([u8; 2], u8)> = program
        .as_ref()
        .and_then(|input| input.get("terminal_keys"))
        .map(|keys| serde_json::from_value(keys.clone()))
        .transpose()?
        .unwrap_or_default();
    let modified_keys: std::collections::BTreeMap<usize, (char, u8)> = program
        .as_ref()
        .and_then(|input| input.get("modified_keys"))
        .map(|keys| serde_json::from_value(keys.clone()))
        .transpose()?
        .unwrap_or_default();
    let received_character_keys: std::collections::BTreeMap<usize, (char, u8)> = program
        .as_ref()
        .and_then(|input| input.get("received_character_keys"))
        .map(|keys| serde_json::from_value(keys.clone()))
        .transpose()?
        .unwrap_or_default();
    for (index, c) in keys.chars().enumerate() {
        if driver.quit {
            break;
        }
        driver.advance(&mut editor, key_delay);
        if let Some(steps) = &time_steps {
            if let Some(&time) = steps.get(&index) {
                editor.set_time(time);
            }
        } else {
            editor.set_time(rust_vim::unix_time());
        }
        let typed = match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            '\n' if !physical_keys => Key::Enter,
            '\x7f' if physical_keys => Key::Backspace,
            c => Key::Char(c),
        };
        let typed = terminal_keys
            .get(&index)
            .map_or(typed, |&(name, modifiers)| {
                Key::from_terminal_code(name, modifiers)
            });
        let typed = modified_keys
            .get(&index)
            .map_or(typed, |&(character, modifiers)| {
                Key::from_character(character, modifiers, true)
            });
        let typed = received_character_keys
            .get(&index)
            .map_or(typed, |&(character, modifiers)| {
                Key::received_character(character, modifiers)
            });
        let event = if c == '\x7f'
            && physical_keys
            && !terminal_keys.contains_key(&index)
            && !modified_keys.contains_key(&index)
            && !received_character_keys.contains_key(&index)
        {
            Event::TerminalInput {
                raw: vec![Key::Char(c)],
                key: typed,
            }
        } else {
            Event::Key(typed)
        };
        let effects = editor.handle(event);
        driver.deliver(&mut editor, effects);
        if observe_output && matches!(c, '\r' | '\n') {
            observed_output =
                if let Some(output) = editor.history_output() {
                    if let Some(lines) = output.message_lines() {
                        Some(lines.iter().enumerate().fold(
                            Vec::new(),
                            |mut bytes, (index, line)| {
                                if index > 0 {
                                    bytes.push(b'\n');
                                }
                                bytes.extend_from_slice(line.bytes());
                                bytes
                            },
                        ))
                    } else {
                        Some(output.raw_lines().join("\n").into_bytes())
                    }
                } else {
                    editor.message_bytes().map(<[u8]>::to_vec)
                };
        }
    }
    driver.advance(&mut editor, finish_wait);
    if finish_visual_observation && matches!(editor.mode(), rv_engine::Mode::Visual { .. }) {
        let effects = editor.handle(Event::Key(Key::Escape));
        driver.deliver(&mut editor, effects);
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
    let mut state = serde_json::json!({
        "text": editor.buffer().text(), "cursor": [line+1,byte+1],
        "marks": marks, "registers": registers,
    });
    if observe_register_bytes {
        let mut bytes = serde_json::Map::new();
        for name in "\"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#".chars() {
            let register = editor.register(rv_engine::RegisterName::new(name).unwrap());
            let kind = state["registers"][name.to_string()][1].clone();
            let text = register
                .as_ref()
                .map_or_else(Vec::new, |reg| reg.text.to_bytes());
            bytes.insert(name.to_string(), serde_json::json!([text, kind]));
            if let Some(register) =
                editor.register_for_buffer(rv_engine::RegisterName::new(name).unwrap())
            {
                state["registers"][name.to_string()][0] =
                    serde_json::json!(register.text.buffer_text());
            }
        }
        state["register_bytes"] = serde_json::Value::Object(bytes);
    }
    if observe_native_text {
        state["text"] = serde_json::json!(editor.buffer().snapshot().byte_text().buffer_text());
    }
    if observe_native_codepoints {
        let text = editor.buffer().snapshot().byte_text();
        let mut values = Vec::new();
        let mut at = 0;
        while at < text.len() {
            if let Some((value, length)) = text.raw_utf8_at(at) {
                values.push(if value == 10 { 0 } else { value });
                at += length;
            } else {
                let c = text.as_str()[at..].chars().next().unwrap();
                values.push(c as u32);
                at += c.len_utf8();
            }
        }
        state["text"] = serde_json::json!(values);
    }
    if observe_file_encoding_bytes {
        use std::os::unix::ffi::OsStrExt;
        let Some(rv_engine::OptionValue::Str(name)) = editor.option("fileencoding") else {
            unreachable!()
        };
        state["file_encoding_bytes"] = serde_json::json!(name.as_bytes());
    }
    if observe_file_options {
        let options = editor.file_options();
        let Some(rv_engine::OptionValue::Str(fenc)) = editor.option("fileencoding") else {
            unreachable!()
        };
        let ff = options.format.name();
        state["file_options"] = serde_json::json!({"ff":ff,"fenc":fenc.to_string_lossy(),"eol":i64::from(options.endofline),"bomb":i64::from(options.bom)});
    }
    if observe_roundtrip_warning {
        state["roundtrip_warning"] = serde_json::json!(
            editor
                .file_state()
                .is_some_and(|file| file.roundtrip_warning)
        );
    }
    if program.as_ref().is_some_and(|program| {
        program["observe_readonly_warnings"]
            .as_bool()
            .unwrap_or(false)
    }) {
        state["readonly_warnings"] = serde_json::json!(driver.readonly_warnings);
    }
    if observe_modified {
        state["modified"] = serde_json::json!(editor.is_modified());
    }
    if driver.observe_quit {
        state["quit"] = serde_json::json!(driver.quit);
    }
    if observe_output {
        if observe_range_confirmation && let Some(bytes) = editor.range_confirmation_bytes() {
            observed_output = Some(bytes.to_vec());
        }
        state["output"] = serde_json::json!(observed_output.unwrap_or_default());
    }
    if observe_message {
        state["message"] = serde_json::json!(editor.message());
    }
    if let Some(outputs) = byte_command_output {
        state["byte_command_output"] = serde_json::json!(outputs);
    }
    if let Some(messages) = command_messages {
        state["command_messages"] = serde_json::json!(messages);
    }
    if let Some(names) = observed_options {
        let value = |value: &rv_engine::OptionValue| match value {
            rv_engine::OptionValue::Bool(value) => serde_json::json!(i64::from(*value)),
            rv_engine::OptionValue::Int(value) => serde_json::json!(value),
            rv_engine::OptionValue::Str(value) => {
                use std::os::unix::ffi::OsStrExt;
                if observe_option_bytes {
                    serde_json::json!(value.as_bytes())
                } else {
                    serde_json::json!(value.to_string_lossy())
                }
            }
        };
        let options: std::collections::BTreeMap<_, _> = names
            .into_iter()
            .map(|name| {
                let local = value(editor.option(&name).expect("observed local option"));
                let global = value(editor.global_option(&name).expect("observed global option"));
                (name, serde_json::json!({"local":local,"global":global}))
            })
            .collect();
        state["options"] = serde_json::json!(options);
    }
    if time_steps.is_some() {
        state["history"] = serde_json::json!({
            "seq_cur": editor.buffer().undo_sequence(),
            "seq_last": editor.buffer().latest_undo_sequence(),
            "save_cur": editor.buffer().undo_save_number(),
            "save_last": editor.buffer().latest_undo_save_number(),
            "time_cur": editor.buffer().undo_time(),
        });
    }
    println!("{state}");
    Ok(())
}
