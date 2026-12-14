use std::{io, sync::mpsc, thread};

mod file_tree;
mod git_diff;
mod mode_message;

use crate::input::{InputState, RawInput, RawRead};
use rv_engine::{Editor, Effect, Event, Key};
use rv_tui::{DecodedInput, KeyCode, KeyModifiers, Terminal};
use rv_view::{Frame, Renderer};
use std::{
    cell::{Cell, RefCell},
    time::Duration,
};

type Message = io::Result<Event>;
const INPUT_BATCH_LIMIT: usize = 64;

pub(crate) fn submit_file_save(
    request: rv_engine::RequestId,
    path: std::path::PathBuf,
    snapshot: rv_core::Snapshot,
    options: rv_core::WriteOptions,
    sender: &mpsc::Sender<Message>,
) {
    let initialization_sender = sender.clone();
    spawn_worker(sender, move || {
        if let Some(diagnostic) = crate::fileio::preflight_file_write_diagnostic(&path, &options) {
            return Ok(Event::FileWriteRefused {
                request,
                diagnostic,
            });
        }
        if crate::fileio::file_write_initializes(&path, &options) {
            let _ = initialization_sender.send(Ok(Event::FileWriteInitialized { request }));
        }
        let result = crate::fileio::save_file(&path, &snapshot, &options);
        Ok(Event::FileSaved { request, result })
    });
}

fn submit(
    effect: Effect,
    sender: &mpsc::Sender<Message>,
    clipboard: &mpsc::Sender<Effect>,
    expansions: &crate::fileio::ExpansionRegistry,
    search: &crate::search::SearchService,
    prepared: &crate::shell::PreparedFilters,
) -> bool {
    match effect {
        Effect::ReadFileTree {
            request,
            root,
            expanded,
        } => {
            spawn_worker(sender, move || {
                Ok(Event::FileTreeReady {
                    request,
                    result: file_tree::read(&root, expanded).map_err(|e| e.to_string()),
                })
            });
        }
        Effect::StatFile { request, path } => {
            spawn_worker(sender, move || {
                Ok(Event::FileStat {
                    request,
                    result: crate::fileio::stat_file(&path),
                })
            });
        }
        Effect::PrepareFilter { request, filter } => {
            let result = prepared.prepare(request, &filter);
            let _ = sender.send(Ok(Event::FilterPrepared { request, result }));
        }
        Effect::WarnReadonly { request } => {
            let _ = sender.send(Ok(Event::ReadonlyWarningDone {
                request,
                interrupted: false,
            }));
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
        } => {
            let cwd = std::env::current_dir();
            let ready = prepared.take(request);
            spawn_worker(sender, move || {
                Ok(Event::FilterDone {
                    request,
                    result: if let Some(ready) = ready {
                        ready.run()
                    } else {
                        cwd.map_err(|error| rv_core::IoError(error.to_string()))
                            .and_then(|cwd| {
                                crate::shell::run_shell_io_snapshot_configured(
                                    crate::fileio::ExpansionShell {
                                        program: &shell,
                                        command_flag: &command_flag,
                                        xquote: &xquote,
                                        xescape: &xescape,
                                    },
                                    &shellquote,
                                    &command,
                                    crate::shell::FilterInput {
                                        snapshot: &snapshot,
                                        lines,
                                        options,
                                    },
                                    &cwd,
                                    crate::fileio::ShellIoConfig {
                                        mode,
                                        options: &shell_io,
                                    },
                                )
                            })
                    },
                })
            });
        }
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
        } => {
            spawn_worker(sender, move || {
                Ok(Event::ShellDone {
                    request,
                    result: crate::shell::run_captured_with_silence(
                        &command,
                        &shell,
                        &command_flag,
                        &shellquote,
                        &xquote,
                        &xescape,
                        silence,
                    ),
                })
            });
        }
        Effect::ReadQuickfix {
            request,
            source,
            errorformat,
            isfname,
            directory,
        } => {
            spawn_worker(sender, move || {
                Ok(Event::QuickfixRead {
                    request,
                    result: crate::quickfix::read(source, &errorformat, &isfname, directory),
                })
            });
        }
        Effect::SearchQuickfix {
            request,
            query,
            directory,
        } => {
            let lease = expansions.begin(request);
            let progress = sender.clone();
            spawn_worker(sender, move || {
                let result = lease.map_err(|error| error.0).and_then(|lease| {
                    crate::quickfix::vimgrep(
                        *query,
                        &directory,
                        lease.control(Duration::from_secs(10)),
                        |path| {
                            let _ = progress.send(Ok(Event::QuickfixSearchProgress {
                                request,
                                path: path.to_path_buf(),
                            }));
                        },
                    )
                });
                Ok(Event::QuickfixRead { request, result })
            });
        }
        Effect::FormatHistoryTimes {
            request,
            now,
            timestamps,
        } => {
            let sender = sender.clone();
            thread::spawn(move || {
                let result = crate::format_history_times(now, &timestamps);
                let _ = sender.send(Ok(Event::HistoryTimesFormatted { request, result }));
            });
        }

        Effect::SearchHighlights(request) => search.submit(request),
        Effect::ParseSyntax(_) => unreachable!("syntax effects are dispatched from the frame"),
        Effect::Lsp(_) => unreachable!("LSP effects are dispatched from the application loop"),
        Effect::CancelSearchHighlights => search.cancel(),
        Effect::Quit => return true,
        Effect::AppendJournal { .. }
        | Effect::ResetJournal { .. }
        | Effect::AcceptEditJournal { .. } => {
            unreachable!("journal effects are handled by the application loop")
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
            let (topline, top_screen_row) = rv_view::scroll_substitute_confirmation_with_metrics(
                &snapshot,
                cursor,
                (topline, top_screen_row),
                (metrics.columns, rows),
                up,
                metrics,
            );
            let _ = sender.send(Ok(Event::SubstituteConfirmationScrolled {
                request,
                topline,
                top_screen_row,
            }));
        }
        Effect::ContinueInput => {
            let _ = sender.send(Ok(Event::ContinueInput));
        }
        effect @ (Effect::ReadClipboard { .. } | Effect::SetClipboard { .. }) => {
            clipboard.send(effect).expect("clipboard worker");
        }
        Effect::RecoverFile {
            request,
            path,
            recovery,
            version,
        } => {
            spawn_worker(sender, move || {
                Ok(Event::FileSaved {
                    request,
                    result: crate::fileio::recover_file(&path, &recovery, version),
                })
            });
        }
        Effect::SaveFile {
            request,
            path,
            snapshot,
            options,
        } => {
            submit_file_save(request, path, snapshot, options, sender);
        }
        effect @ (Effect::CancelFilename { .. }
        | Effect::ExpandOption { .. }
        | Effect::CompleteFilename { .. }
        | Effect::ExpandFilename { .. }
        | Effect::ModifyFilename { .. }
        | Effect::ExpandFilenameEnvironment { .. }
        | Effect::ResolveFilename { .. }
        | Effect::MatchFilename { .. }) => {
            assert!(submit_filename(effect, sender, expansions).is_none());
        }
        Effect::LoadFileConfigured {
            request,
            path,
            options,
        } => {
            let initialization_sender = sender.clone();
            spawn_worker(sender, move || {
                if let Some(format) =
                    crate::fileio::file_read_initial_format(&path, options.clone())
                {
                    let _ = initialization_sender
                        .send(Ok(Event::FileReadInitialized { request, format }));
                }
                Ok(crate::fileio::load_file_configured_event(
                    request, &path, options,
                ))
            });
        }
        Effect::LoadFile { request, path } => {
            spawn_worker(sender, move || {
                Ok(crate::fileio::load_file_configured_event(
                    request,
                    &path,
                    Default::default(),
                ))
            });
        }
        Effect::SetTimer { id, after } => {
            spawn_worker(sender, move || {
                thread::sleep(after);
                Ok(Event::Timer(id))
            });
        }
    }
    false
}

pub(crate) fn filename_effect_request(effect: &Effect) -> Option<Option<rv_engine::RequestId>> {
    match effect {
        Effect::CancelFilename { .. } => Some(None),
        Effect::ExpandOption { request, .. }
        | Effect::CompleteFilename { request, .. }
        | Effect::ExpandFilename { request, .. }
        | Effect::ModifyFilename { request, .. }
        | Effect::ExpandFilenameEnvironment { request, .. }
        | Effect::ResolveFilename { request, .. }
        | Effect::MatchFilename { request, .. } => Some(Some(*request)),
        _ => None,
    }
}
pub(crate) fn submit_filename(
    effect: Effect,
    sender: &mpsc::Sender<Message>,
    expansions: &crate::fileio::ExpansionRegistry,
) -> Option<Effect> {
    match effect {
        Effect::CancelFilename { request } => expansions.cancel(request),
        Effect::ExpandOption {
            request,
            value,
            identifiers,
        } => {
            let lease = expansions.begin(request);
            spawn_worker(sender, move || {
                let result = lease.and_then(|lease| {
                    let control = lease.control(std::time::Duration::from_secs(10));
                    crate::fileio::expand_option_environment_with_identifiers(
                        &value,
                        &identifiers,
                        |name| std::env::var_os(name),
                        crate::fileio::option_user_home,
                        control,
                    )
                });
                Ok(Event::OptionExpanded { request, result })
            });
        }
        Effect::CompleteFilename {
            request,
            pattern,
            context,
        } => {
            let lease = expansions.begin(request);
            let cwd = std::env::current_dir();
            spawn_worker(sender, move || {
                let result = lease.and_then(|lease| {
                    cwd.map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            crate::fileio::complete_filename_candidates_with_diagnostics(
                                &pattern,
                                &cwd,
                                &context,
                                lease.control(std::time::Duration::from_secs(10)),
                            )
                        })
                });
                Ok(match result {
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
                })
            });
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
            let lease = expansions.begin(request);
            let cwd = std::env::current_dir();

            spawn_worker(sender, move || {
                let result = lease.and_then(|lease| {
                    cwd.map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            crate::fileio::resolve_ex_filename_pattern_with_options(
                                &pattern,
                                &cwd,
                                crate::fileio::ExpansionShell {
                                    program: &shell,
                                    command_flag: &command_flag,
                                    xquote: &shell_xquote,
                                    xescape: &shell_xescape,
                                },
                                |name| std::env::var_os(name),
                                lease.control(std::time::Duration::from_secs(10)),
                                &identifiers,
                                &matching,
                            )
                        })
                });
                Ok(match result {
                    Ok(crate::fileio::FilenameExpansion::Resolved(path)) => {
                        Event::FilenameResolved {
                            request,
                            result: Ok(path),
                        }
                    }
                    Ok(crate::fileio::FilenameExpansion::Skipped) => {
                        Event::FilenameExpansionSkipped { request }
                    }
                    Ok(crate::fileio::FilenameExpansion::Warned { path, warning }) => {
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
                })
            });
        }
        Effect::ExpandFilenameEnvironment {
            request,
            path,
            identifiers,
        } => {
            let lease = expansions.begin(request);
            spawn_worker(sender, move || {
                let result = lease.and_then(|lease| {
                    crate::fileio::resolve_filename_environment(
                        &path,
                        &identifiers,
                        lease.control(std::time::Duration::from_secs(10)),
                    )
                });
                Ok(Event::FilenameResolved { request, result })
            });
        }
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
            options,
        } => {
            let cwd = std::env::current_dir();
            let home_directory = std::env::var_os("HOME").map(std::path::PathBuf::from);
            let lease = expansions.begin(request);
            spawn_worker(sender, move || {
                Ok(Event::FilenameResolved {
                    request,
                    result: lease.and_then(|lease| {
                        cwd.map_err(|error| rv_core::IoError(error.to_string()))
                            .and_then(|cwd| {
                                crate::fileio::resolve_filename_modifiers_controlled(
                                    &path,
                                    &modifiers,
                                    &cwd,
                                    home_directory.as_deref(),
                                    &options,
                                    lease.control(std::time::Duration::from_secs(10)),
                                )
                            })
                    }),
                })
            });
        }
        Effect::MatchFilename {
            request,
            path,
            candidates,
            ignore_case,
            same_file,
        } => {
            let cwd = std::env::current_dir();
            spawn_worker(sender, move || {
                Ok(Event::FilenameResolved {
                    request,
                    result: cwd
                        .map(|cwd| {
                            crate::fileio::match_filename_alias(
                                path,
                                &candidates,
                                &cwd,
                                ignore_case,
                                same_file,
                            )
                        })
                        .map_err(|error| rv_core::IoError(error.to_string())),
                })
            });
        }
        Effect::ResolveFilename { request, path } => {
            let cwd = std::env::current_dir();
            spawn_worker(sender, move || {
                Ok(Event::FilenameResolved {
                    request,
                    result: cwd
                        .map(|cwd| crate::fileio::absolute_filename(&path, &cwd).into())
                        .map_err(|error| rv_core::IoError(error.to_string())),
                })
            });
        }
        effect => return Some(effect),
    }
    None
}

pub(crate) fn spawn_worker(
    sender: &mpsc::Sender<Message>,
    work: impl FnOnce() -> Message + Send + 'static,
) {
    let sender = sender.clone();
    thread::spawn(move || {
        // 終了済みのエディタには通知先がない。
        let _ = sender.send(work());
    });
}

fn terminal_modifiers(modifiers: KeyModifiers) -> u8 {
    let mut mask = 0;
    for (flag, bit) in [
        (KeyModifiers::SHIFT, 2),
        (KeyModifiers::CONTROL, 4),
        (KeyModifiers::ALT, 8),
        (KeyModifiers::META, 16),
    ] {
        if modifiers.contains(flag) {
            mask |= bit;
        }
    }
    mask
}
fn normalize_key(code: KeyCode, modifiers: KeyModifiers) -> Option<Key> {
    let special = match code {
        KeyCode::Left if !modifiers.is_empty() => Some(*b"kl"),
        KeyCode::Right if !modifiers.is_empty() => Some(*b"kr"),
        KeyCode::Up if !modifiers.is_empty() => Some(*b"ku"),
        KeyCode::Down if !modifiers.is_empty() => Some(*b"kd"),
        KeyCode::Home => Some(*b"kh"),
        KeyCode::End => Some(*b"@7"),
        KeyCode::PageUp => Some(*b"kP"),
        KeyCode::PageDown => Some(*b"kN"),
        KeyCode::Insert => Some(*b"kI"),
        KeyCode::Delete => Some(*b"kD"),
        KeyCode::BackTab => Some(*b"kB"),
        KeyCode::F(n @ 1..=9) => Some([b'k', b'0' + n]),
        KeyCode::F(10) => Some(*b"k;"),
        KeyCode::F(n @ 11..=19) => Some([b'F', b'0' + n - 10]),
        KeyCode::F(n @ 20..=37) => Some([b'F', b'A' + n - 20]),
        _ => None,
    };
    if let Some(name) = special {
        let mask = terminal_modifiers(modifiers);
        return Some(Key::from_terminal_code(
            name,
            if code == KeyCode::BackTab {
                mask & !2
            } else {
                mask
            },
        ));
    }
    if let KeyCode::Char(c) = code
        && (modifiers.intersects(KeyModifiers::SHIFT | KeyModifiers::META)
            || modifiers.contains(KeyModifiers::CONTROL | KeyModifiers::ALT)
            || ((!c.is_ascii() || c == '?') && modifiers.contains(KeyModifiers::CONTROL)))
    {
        return Some(Key::from_character(c, terminal_modifiers(modifiers), true));
    }
    let alt = modifiers.contains(KeyModifiers::ALT);
    let key = match code {
        KeyCode::Esc => Key::Escape,
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Tab => Key::Char('\t'),
        KeyCode::Left if modifiers.is_empty() => Key::Left,
        KeyCode::Right if modifiers.is_empty() => Key::Right,
        KeyCode::Up if modifiers.is_empty() => Key::Up,
        KeyCode::Down if modifiers.is_empty() => Key::Down,
        KeyCode::Char(c)
            if modifiers.contains(KeyModifiers::CONTROL)
                && !modifiers.contains(KeyModifiers::ALT) =>
        {
            let control = match c {
                'a'..='z' | '@'..='_' => (c.to_ascii_uppercase() as u8) & 0x1f,
                // crosstermは端末の0x1c〜0x1fをCtrl-4〜7として通知する。
                '4'..='7' => c as u8 - b'4' + 0x1c,
                ' ' => 0,
                '?' => 0x7f,
                _ => return None,
            };
            match control {
                b'\r' => Key::Enter,
                0x1b => Key::Escape,
                0x7f => Key::Backspace,
                byte => Key::Char(char::from(byte)),
            }
        }
        KeyCode::Char(c)
            if modifiers.contains(KeyModifiers::ALT)
                && !modifiers.contains(KeyModifiers::CONTROL) =>
        {
            Key::Alt(c)
        }
        KeyCode::Char(c) if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
            Key::Char(c)
        }
        _ => return None,
    };
    let key = if alt {
        match key {
            Key::Enter => Key::Alt('\r'),
            Key::Backspace => Key::Alt('\u{7f}'),
            Key::Escape => Key::Alt('\u{1b}'),
            Key::Char(c) => Key::Alt(c),
            key => key,
        }
    } else {
        key
    };
    Some(key)
}

fn normalize_kitty_key(key: rv_tui::KeyEvent) -> Option<Key> {
    if key.kind == rv_tui::KeyEventKind::Release {
        return None;
    }
    let modifiers = terminal_modifiers(key.modifiers);
    if modifiers != 0 {
        let character = match key.code {
            KeyCode::Char(character) => Some(character),
            KeyCode::Tab => Some('\t'),
            KeyCode::Enter => Some('\r'),
            KeyCode::Esc => Some('\x1b'),
            KeyCode::Backspace => Some('\x7f'),
            _ => None,
        };
        if let Some(character) = character {
            return Some(Key::from_character(character, modifiers, false));
        }
    }
    normalize_key(key.code, key.modifiers)
}

fn initial_shell(value: Option<std::ffi::OsString>) -> std::ffi::OsString {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let value = value
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "/bin/sh".into());
    let mut bytes = Vec::new();
    for &byte in value.as_bytes() {
        if byte == b' ' {
            bytes.push(b'\\');
        }
        bytes.push(byte);
    }
    std::ffi::OsString::from_vec(bytes)
}

fn buffer_clock_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

pub fn run(
    args: impl IntoIterator<Item = std::ffi::OsString>,
    mut editor: Editor,
) -> io::Result<()> {
    editor.observe_input_buffer();
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    editor.set_resolved_home_directory(
        home.as_ref()
            .and_then(|path| std::fs::canonicalize(path).ok()),
    );
    editor.set_home_directory(home.clone());
    let StartupPaths {
        clean,
        explorer,
        guide,
        git_diff,
        theme,
        list_themes,
        config,
        files: arguments,
        viminfo,
    } = startup_paths(args, home.clone().map(std::path::PathBuf::into_os_string))?;
    if list_themes {
        use std::io::Write;
        let mut out = io::stdout().lock();
        for name in rv_engine::SyntaxColors::schemes() {
            writeln!(out, "{name}")?;
        }
        return Ok(());
    }
    editor
        .set_colorscheme(&theme)
        .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))?;
    if git_diff {
        return git_diff::run(&arguments, &mut editor);
    }
    if !clean {
        editor
            .set_option_default("wildmenu", rv_engine::OptionValue::Bool(true))
            .expect("wildmenu option");
    }
    if guide {
        editor.enable_guide();
    }
    if let Some(path) = viminfo {
        editor
            .set_option("viminfofile", rv_engine::OptionValue::Str(path))
            .expect("viminfofile option");
    }
    let file = arguments.first().cloned();
    if arguments.is_empty() {
        editor.show_intro();
    }
    editor.set_startup_arguments(arguments);
    editor.set_oldfiles(Vec::new());
    editor.set_startup_file_report_name(file.clone());
    let source = config.as_deref().map(crate::config::open_config);
    let directory = std::env::current_dir();
    if let Ok(directory) = &directory {
        editor.set_working_directory(directory.clone());
    }
    // Vim's private directory for temporary files (the output of :make).
    let temp_directory = tempfile::Builder::new().prefix("rv").tempdir().ok();
    if let Some(temp) = &temp_directory {
        editor.set_temp_directory(temp.path().to_path_buf());
    }
    let (file, queued_files) = if let Some(path) = file {
        let directory = directory?;
        let queued_files = editor
            .startup_arguments()
            .iter()
            .skip(1)
            .map(|path| crate::fileio::startup_filename(path, &directory))
            .collect::<Vec<_>>();
        (
            Some(crate::fileio::startup_filename(&path, &directory)),
            queued_files,
        )
    } else {
        (None, Vec::new())
    };
    editor = editor.with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor.set_viewport_sync(rv_view::update_topline);
    #[cfg(feature = "lua")]
    if let Some(path) = std::env::var_os("RUST_VIM_LUA").filter(|path| !path.is_empty()) {
        let source = std::fs::read_to_string(&path)?;
        let plugin =
            rv_script::Plugin::load(&path.to_string_lossy(), &source).map_err(io::Error::other)?;
        editor = editor.with_script_hook(std::rc::Rc::new(plugin));
    }

    apply_process_option_defaults(&mut editor);
    crate::input::configure_terminal_profile(&mut editor);
    editor
        .set_option_default(
            "shell",
            rv_engine::OptionValue::Str(initial_shell(std::env::var_os("SHELL"))),
        )
        .expect("shell option");
    let (cols, rows) = rv_tui::size()?;
    editor.handle(Event::Resize { cols, rows });
    editor.set_time(crate::unix_time());
    let config = config.unwrap_or_default();
    let mut startup = match source {
        Some(Ok(Some(source))) => crate::config::Startup::from_config(config, source, file),
        Some(Err(error)) => crate::config::Startup::new(
            config,
            vec![crate::config::ConfigEntry::Diagnostic {
                line: 0,
                message: error.0,
            }],
            file,
        ),
        _ => crate::config::Startup::new(config, Vec::new(), file),
    };
    let (sender, receiver) = mpsc::channel::<Message>();
    let journals = crate::journal::JournalService::new(sender.clone());
    editor.enable_journaling();
    editor.set_startup_print_buffering(true);
    let startup_output = crate::startup_terminal::poll(
        &mut startup,
        &mut editor,
        cols,
        rows,
        (&sender, &receiver),
        &journals,
    )?;
    editor.set_startup_print_buffering(false);
    let startup_effects = startup_output.effects;
    let printed_stdout = startup.take_printed_stdout();
    let finish = |terminal: Option<Terminal>| {
        use io::Write;
        let entered_screen = terminal.is_some();
        drop(terminal);
        journals.finish();
        if printed_stdout.is_empty() {
            return Ok(());
        }
        let mut out = io::stdout().lock();
        if entered_screen {
            out.write_all(b"\r\n")?;
        }
        out.write_all(&printed_stdout)?;
        out.flush()
    };
    if matches!(startup_effects.as_slice(), [Effect::Quit]) {
        return finish(None);
    }
    for path in queued_files {
        editor.add_buffer(path);
    }
    if let Some(path) = crate::viminfo::startup_path(&editor, home.as_deref()) {
        editor.set_oldfiles(crate::viminfo::oldfiles(&path).unwrap_or_default());
    }
    let (cols, rows) = rv_tui::size()?;
    if editor.dimensions() != (cols, rows) {
        editor.handle(Event::Resize { cols, rows });
    }
    let terminal = Terminal::enter()?;
    let _resize_signals = crate::resize_signals::ResizeSignals::install()?;
    let input = RefCell::new(InputReader {
        raw: RawInput::open()?,
        state: startup_output.input.unwrap_or_default(),
        readonly_typeahead: Default::default(),
        typeahead: Default::default(),
        eof: false,
        prefer_input: true,
        input_needed: true,
        message_signals: Default::default(),
        signal_as_escape: true,
        ignore_startup_signal: false,
        signal_event: false,
    });
    input.borrow_mut().message_signals.sync(true)?;
    #[cfg(feature = "lsp")]
    let lsp = std::env::var_os("RUST_VIM_LSP_SERVER")
        .filter(|program| !program.is_empty())
        .map(|program| {
            crate::lsp_transport::Server::spawn(
                &program,
                std::env::current_dir().ok().as_deref(),
                sender.clone(),
            )
        })
        .transpose()?;
    #[cfg(feature = "lsp")]
    if lsp.is_some() {
        editor.enable_lsp();
    }
    let clipboard = crate::clipboard::ClipboardService::new(sender.clone());
    let search = crate::search::SearchService::new(sender.clone());
    #[cfg(feature = "syntax")]
    let syntax = crate::syntax::SyntaxService::new(sender.clone());
    let expansions = crate::fileio::ExpansionRegistry::default();
    let deferred_shell_ack = Cell::new(false);
    let shell_ack_input = Cell::new(None);
    let prepared = crate::shell::PreparedFilters::default();
    let preparations = RefCell::new(crate::preparation::PreparationTasks::default());
    let submit = |effect, editor: &mut Editor, wait_after_shell: bool| {
        if let Effect::Lsp(request) = effect {
            #[cfg(feature = "lsp")]
            if let Some(server) = &lsp {
                server.submit(request);
            }
            #[cfg(not(feature = "lsp"))]
            drop(request);
            return false;
        }

        if matches!(
            effect,
            Effect::AppendJournal { .. }
                | Effect::ResetJournal { .. }
                | Effect::AcceptEditJournal { .. }
        ) {
            #[cfg(feature = "syntax")]
            syntax.observe(&effect);
            journals.submit(effect);
            return false;
        }
        let startup_load = match &effect {
            Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                editor.is_startup_argument_load(*request)
            }
            _ => false,
        };
        if startup_load {
            let (request, path, options) = match effect {
                Effect::LoadFile { request, path } => (request, path, Default::default()),
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                } => (request, path, options),
                _ => unreachable!("startup load effect"),
            };
            spawn_worker(&sender, move || {
                Ok(crate::fileio::load_startup_argument_event(
                    request, &path, options,
                ))
            });
            false
        } else if let Effect::PrepareFilter { request, filter } = effect {
            let result = (|| {
                let (cols, rows) = rv_tui::size()?;
                let mut frame = Frame::new(cols, rows);
                Renderer::default().render(editor, &mut frame);
                rv_tui::draw_with_terminal_output(
                    &mut io::stdout(),
                    None,
                    &frame,
                    terminal_output(editor),
                )?;
                let mut input = input.borrow_mut();
                let raw = RawInput::from_fd(&input.raw)?;
                input.refresh(editor);
                let buffered = input.drain_typeahead();
                preparations
                    .borrow_mut()
                    .start(request, filter, raw, buffered, &sender)?;
                input.prefer_input = false;
                Ok(())
            })();
            if let Err(error) = result {
                let _ = sender.send(Err(error));
            }
            false
        } else if let Effect::WarnReadonly { request } = effect {
            let result = (|| {
                let (cols, rows) = rv_tui::size()?;
                let mut frame = Frame::new(cols, rows);
                Renderer::default().render(editor, &mut frame);
                rv_tui::draw_with_terminal_output(
                    &mut io::stdout(),
                    None,
                    &frame,
                    terminal_output(editor),
                )?;
                let prefetched_interrupt = input.borrow_mut().prefetch_readonly_typeahead()?;
                let mut interrupted = prefetched_interrupt
                    || crate::readonly_warning::wait(
                        &input.borrow().raw,
                        Duration::from_millis(1002),
                    )?;
                if !interrupted && editor.readonly_read_report_delay(request) {
                    interrupted = crate::readonly_warning::wait(
                        &input.borrow().raw,
                        Duration::from_millis(1006),
                    )?;
                }
                input.borrow_mut().finish_readonly_typeahead(interrupted);
                Ok(interrupted)
            })();
            let _ = sender.send(result.map(|interrupted| Event::ReadonlyWarningDone {
                request,
                interrupted,
            }));
            input.borrow_mut().prefer_input = false;
            false
        } else if let Effect::RunShell {
            request,
            silence,
            warn_modified,
            save_error,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
        } = effect
        {
            let leave_screen = editor.output_terminal_override(*b"te").map(<[u8]>::to_vec);
            let enter_screen = editor.output_terminal_override(*b"ti").map(<[u8]>::to_vec);
            let terminal_output = terminal_output(editor);
            let cursor_address = terminal_output.cursor_address.map(<[u8]>::to_vec);
            let reset_attributes = terminal_output.reset_attributes.map(<[u8]>::to_vec);
            let bold_attributes = terminal_output.bold_attributes.map(<[u8]>::to_vec);
            let foreground_color = terminal_output.foreground_color.map(<[u8]>::to_vec);
            let color_count = terminal_output.color_count;
            let original_size = rv_tui::size().unwrap_or_else(|_| editor.dimensions());
            let response = crate::shell::run_interactive_with_display(
                &terminal,
                crate::fileio::ExpansionShell {
                    program: &shell,
                    command_flag: &command_flag,
                    xquote: &xquote,
                    xescape: &xescape,
                },
                &shellquote,
                std::ffi::OsStr::new(&command),
                crate::shell::ShellDisplay {
                    silence,
                    warn_modified,
                    save_error: save_error.as_deref(),
                    screen: rv_tui::CookedScreen {
                        leave: leave_screen.as_deref(),
                        enter: enter_screen.as_deref(),
                    },
                    output: rv_tui::TerminalOutput {
                        cursor_address: cursor_address.as_deref(),
                        reset_attributes: reset_attributes.as_deref(),
                        bold_attributes: bold_attributes.as_deref(),
                        color_count,
                        foreground_color: foreground_color.as_deref(),
                        ..rv_tui::TerminalOutput::default()
                    },
                    mac: editor.file_options().format == rv_engine::FileFormat::Mac,
                },
                || {
                    let mut input = input.borrow_mut();
                    input.refresh(editor);
                    let size = rv_tui::size().unwrap_or(original_size);
                    let bottom_row =
                        (enter_screen.as_deref() == Some(&[])).then_some(size.1.saturating_sub(1));
                    input.acknowledge(editor, size != original_size, bottom_row)
                },
            );
            let (event, next_key) = match response {
                Ok(response) => {
                    let event = if silence == rv_engine::ExSilence::Inherit
                        || (silence == rv_engine::ExSilence::Messages
                            && shell.as_os_str().is_empty())
                    {
                        Event::ShellDoneAcknowledged {
                            request,
                            result: response.result,
                        }
                    } else {
                        Event::ShellDone {
                            request,
                            result: response.result,
                        }
                    };
                    (event, response.next_key)
                }
                Err(error) => (
                    Event::ShellDone {
                        request,
                        result: Err(rv_core::IoError(error.to_string())),
                    },
                    None,
                ),
            };
            let _ = sender.send(Ok(event));
            if let Ok((cols, rows)) = rv_tui::size()
                && (!wait_after_shell || (cols, rows) != editor.dimensions())
            {
                let _ = sender.send(Ok(Event::Resize { cols, rows }));
            }
            let shell_screen = match (enter_screen.as_deref(), leave_screen.as_deref()) {
                (None, None | Some([])) => Some(mode_message::ShellAckScreen::Alternate),
                (Some([]), None | Some([])) => Some(mode_message::ShellAckScreen::Retained),
                _ => None,
            };
            shell_ack_input.set(shell_screen.zip(next_key.as_ref().and_then(|key| {
                decoded_key(key.clone()).filter(|key| matches!(key, Key::Char(':' | '/' | '?')))
            })));
            input.borrow_mut().resume_after_shell(next_key);
            false
        } else if let Effect::RunFilter {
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
        } = effect
        {
            let mut acknowledge = || {
                if mode == rv_engine::ShellIoMode::Write && editor.global_is_active() {
                    deferred_shell_ack.set(true);
                    return Ok(None);
                }
                let mut input = input.borrow_mut();
                input.refresh(editor);
                input.acknowledge(editor, false, None)
            };
            let mut read = |wait, maximum| input.borrow_mut().raw.read_packet(wait, maximum);
            // Vim 8.2 restores ui_inchar_undo only in GUI builds. The fixed
            // Linux terminal reference discards the child's unused raw bytes.
            let mut unread = |_: &[u8]| {};
            let response = if let Some(ready) = prepared.take(request) {
                crate::shell::run_prepared_filter_interactive(
                    &terminal,
                    ready,
                    crate::shell::ShellIoInput {
                        read: &mut read,
                        unread: &mut unread,
                        acknowledge: &mut acknowledge,
                    },
                )
            } else {
                crate::shell::run_shell_io_interactive_configured_with_input(
                    &terminal,
                    crate::fileio::ExpansionShell {
                        program: &shell,
                        command_flag: &command_flag,
                        xquote: &xquote,
                        xescape: &xescape,
                    },
                    &shellquote,
                    &command,
                    crate::shell::FilterInput {
                        snapshot: &snapshot,
                        lines,
                        options,
                    },
                    crate::fileio::ShellIoConfig {
                        mode,
                        options: &shell_io,
                    },
                    crate::shell::ShellIoInput {
                        read: &mut read,
                        unread: &mut unread,
                        acknowledge: &mut acknowledge,
                    },
                )
            };
            let (result, next_key) = match response {
                Ok(response) => (response.result, response.next_key),
                Err(error) => (Err(rv_core::IoError(error.to_string())), None),
            };
            // Native checks for interrupts after the child, before reading its
            // output, then clears got_int so the result can still be applied.
            input.borrow().message_signals.take();
            if let Err(error) = input.borrow_mut().prefetch_readonly_typeahead() {
                let _ = sender.send(Err(error));
                return false;
            }
            let _ = sender.send(Ok(Event::FilterDone { request, result }));
            if let Ok((cols, rows)) = rv_tui::size() {
                let _ = sender.send(Ok(Event::Resize { cols, rows }));
            }
            input.borrow_mut().resume_after_shell(next_key);
            false
        } else {
            submit(
                effect,
                &sender,
                clipboard.sender(),
                &expansions,
                &search,
                &prepared,
            )
        }
    };
    editor.set_buffer_clock_seconds(buffer_clock_seconds());
    if explorer && editor.file_tree().is_none() {
        for effect in editor.toggle_file_tree() {
            submit(effect, &mut editor, false);
        }
    }
    for effect in startup_effects {
        if submit(effect, &mut editor, false) {
            return finish(Some(terminal));
        }
    }
    let journal_checked = Cell::new(false);
    let find_edit_journal = |startup: &crate::config::Startup, editor: &mut Editor| {
        if startup.is_complete() && !journal_checked.replace(true) {
            journals.find(editor.take_edit_journal_target());
        }
    };
    find_edit_journal(&startup, &mut editor);
    input.borrow_mut().refresh(&mut editor);
    let first = input.borrow_mut().key();
    let initial_command_line = matches!(first, Some(Event::Key(Key::Char(':' | '/' | '?'))));
    if let Some(event) = first {
        editor.set_buffer_clock_seconds(buffer_clock_seconds());
        let lookahead = input.borrow().has_terminal_lookahead(&event);
        for effect in startup.handle_with_terminal_lookahead(&mut editor, event, lookahead) {
            if submit(effect, &mut editor, false) {
                return finish(Some(terminal));
            }
        }
    }
    let mut renderer = Renderer::default();
    if initial_command_line {
        renderer.begin_startup_command_line();
    }
    let mut previous = None;
    let mut frame = Frame::new(cols, rows);
    let mut out = io::stdout();
    let mut narrow_columns = rv_tui::narrow_physical_columns(cols);
    let mut mode_message = mode_message::ModeMessage::default();
    prepared.retain_pending(&editor);
    renderer.prepare_interactive(&mut editor);
    #[cfg(feature = "syntax")]
    frame.track_syntax_viewports(true);
    #[cfg(feature = "lsp")]
    for effect in editor.refresh_lsp() {
        submit(effect, &mut editor, false);
    }
    renderer.render(&editor, &mut frame);
    #[cfg(feature = "syntax")]
    syntax.refresh(&mut editor, &frame);
    let opening_name = editor.opening_file_report_name().map(|name| {
        rv_view::history_line_cells(name, cols, editor.ambiwidth(), &[]).collect::<Vec<_>>()
    });
    let mut opening_report_on_narrow_screen = narrow_columns.is_some()
        && (opening_name.is_some()
            || editor
                .history_output()
                .is_some_and(rv_engine::HistoryOutput::opening_file_report));
    let startup_cursor_query = (rows >= 3
        && editor.insert_uses_escape_termcodes()
        && editor
            .history_output()
            .is_none_or(rv_engine::HistoryOutput::opening_file_report))
    .then(|| editor.output_terminal_code(*b"u7"))
    .flatten()
    .filter(|request| !request.is_empty())
    .map(|request| rv_tui::StartupCursorQuery {
        request,
        check_width: editor.should_probe_ambiwidth(),
    });
    if let Some(query) = startup_cursor_query {
        input
            .borrow_mut()
            .state
            .expect_startup_cursor_reports(query.check_width, true);
    }
    mode_message.draw(
        &mut out,
        &editor,
        &mut previous,
        &mut frame,
        rv_tui::TerminalOutput {
            opening_file_report_name: opening_name.as_deref(),
            startup_cursor_query,
            ..terminal_output(&editor)
        },
        true,
    )?;
    loop {
        find_edit_journal(&startup, &mut editor);
        let pager_event = loop {
            if !mode_message.waiting() {
                break None;
            }
            let event = input.borrow_mut().read_mode_pager_input(&mut editor)?;
            let Event::DirectKey(key) = event else {
                break Some(event);
            };
            match mode_message.respond(&mut out, &editor, &frame, key)? {
                mode_message::PagerResponse::Wait => {}
                mode_message::PagerResponse::Continue => break None,
                mode_message::PagerResponse::Quit { command_line } => {
                    input.borrow_mut().discard_pending_terminal_keys()?;
                    if command_line {
                        for effect in startup.handle(&mut editor, Event::Interrupt) {
                            if submit(effect, &mut editor, false) {
                                return finish(Some(terminal));
                            }
                        }
                        break Some(Event::Key(Key::Char(':')));
                    }
                    break Some(Event::Interrupt);
                }
            }
        };
        let mut event = match pager_event {
            Some(event) => event,
            None => next_event_with_preparation(
                &receiver,
                &sender,
                &input,
                &mut editor,
                true,
                &preparations,
                &prepared,
            )?
            .expect("blocking input"),
        };
        let mut handled = 0;
        let mut transition_hide = None;
        let mut shell_restore_rows = None;
        loop {
            if let Event::Resize { cols, rows } = event {
                mode_message.discard_output_background();
                let physical = rv_tui::narrow_physical_columns(cols);
                if physical.is_some()
                    && narrow_columns.is_none()
                    && previous
                        .as_ref()
                        .is_some_and(|frame| frame.dimensions() == editor.dimensions())
                {
                    mode_message.preserve_completion_page(&editor);
                }
                // A narrow opening report can leave text outside the logical frame.
                if std::mem::take(&mut opening_report_on_narrow_screen)
                    || (cols, rows) == editor.dimensions() && physical != narrow_columns
                {
                    previous = None;
                }
                narrow_columns = physical;
            }
            let continuation = event == Event::ContinueInput;
            let terminal_cursor_report = matches!(&event, Event::TerminalCursorPosition { .. });
            editor.set_time(crate::unix_time());
            let redraw = editor.screen_redraw_generation();
            let geometry = editor.screen_geometry_generation();
            let diagnostic = (editor.command_line().is_some()
                && editor.has_completion_input_diagnostic())
            .then(|| {
                let (cols, rows) = editor.dimensions();
                let mut diagnostic = Frame::new(cols, rows);
                renderer.render(&editor, &mut diagnostic);
                let output = editor
                    .command_completion_output()
                    .expect("completion diagnostic");
                let scrolled = output.shown().max(output.minimum_scroll())
                    + editor.command_line_display_rows().saturating_sub(1);
                (diagnostic, scrolled)
            });
            let diagnostic_scroll = diagnostic.as_ref().map(|(_, scrolled)| *scrolled);
            let previous_hide = editor.output_terminal_override(*b"vi").map(<[u8]>::to_vec);
            let show_was_empty = editor.output_terminal_override(*b"ve") == Some(&[]);
            let lookahead = input.borrow().has_terminal_lookahead(&event);
            let previous_mode = editor.mode();
            let command_was_open = editor.command_line().is_some();
            // Emit the file report before buffered keys can open the next command line.
            let completed_narrow_edit = mode_message.completes_narrow_edit(&event);
            let enters_command = matches!(
                &event,
                Event::Key(Key::Enter)
                    | Event::TerminalInput {
                        key: Key::Enter,
                        ..
                    }
            );
            if enters_command
                && command_was_open
                && mode_message.displaying_opening_file_confirmation()
            {
                // Draw the command's physical wrapping before restoring the opening body.
                renderer.render_with_message_background(
                    &editor,
                    &mut frame,
                    mode_message.command_background(&editor),
                );
                mode_message.draw(
                    &mut out,
                    &editor,
                    &mut previous,
                    &mut frame,
                    terminal_output(&editor),
                    true,
                )?;
            }
            let pending_numbered_redraw = (enters_command && narrow_columns.is_some())
                .then(|| mode_message.command_before_numbered_redraw(&editor))
                .flatten();
            let resolved_narrow_edit = match &event {
                Event::FilenameResolved { request, .. } => Some(*request),
                _ => None,
            };
            let narrow_edit = if enters_command {
                mode_message.narrow_edit_command(&editor)
            } else {
                None
            };
            let completion_before = editor.completion_generation();
            let shell_ack_command = match &event {
                Event::Key(key) | Event::TerminalInput { key, .. } => shell_ack_input
                    .take()
                    .filter(|(_, queued)| queued == key)
                    .map(|(screen, _)| screen),
                _ => None,
            };
            let displayed_output = mode_message.displays_output(&editor);
            if mode_message.tracks_completion_page() {
                editor.track_completion_page_changes();
            }
            let previous_body = (narrow_columns.is_some()
                && previous_mode == rv_engine::Mode::Normal)
                .then(|| (mode_message::body_id(&editor), editor.buffer().line_count()));
            editor.set_buffer_clock_seconds(buffer_clock_seconds());
            let effects = startup.handle_with_terminal_lookahead(&mut editor, event, lookahead);
            let numbered_redraw =
                mode_message.begin_numbered_redraw(&editor, pending_numbered_redraw);
            mode_message.resume_narrow_edit(&editor, resolved_narrow_edit, &effects);
            if let Some(command) = narrow_edit {
                mode_message.begin_narrow_edit(&editor, command, &effects);
            }
            let completion = editor.completion_generation();
            let redraw_completion =
                narrow_columns.is_some() && completion.is_some() && completion != completion_before;
            if command_was_open {
                mode_message.finish_command(&mut editor, &mut previous);
            } else if let Some(screen) = shell_ack_command
                && editor.command_line().is_some()
            {
                mode_message.begin_command_after_shell_ack(&mut editor, screen);
            } else if displayed_output {
                mode_message.continue_from_output(&mut editor, previous.as_ref());
            }
            mode_message.show_search_preview(&mut editor, &mut previous);
            if previous_mode != rv_engine::Mode::Insert && editor.mode() == rv_engine::Mode::Insert
            {
                let opened_line = previous_body.is_some_and(|(id, count)| {
                    mode_message::body_id(&editor) == id
                        && count.checked_add(1) == Some(editor.buffer().line_count())
                });
                mode_message.enter(&mut out, &editor, previous.as_mut(), opened_line)?;
            }
            if editor.output_terminal_override(*b"vi") == Some(&[])
                && editor.output_terminal_override(*b"ve") == Some(&[])
            {
                // Vim already hid the cursor for the command that emptied both
                // capabilities, using the previous hide command.
                if !show_was_empty && previous_hide.as_deref() != Some(&[]) {
                    transition_hide = Some(previous_hide);
                }
            } else {
                transition_hide = None;
            }
            let dismissed_listing = editor.take_dismissed_completion_listing();
            if let Some(listing) = dismissed_listing.as_ref() {
                mode_message.finish_completion_listing(
                    &mut out,
                    &editor,
                    &mut previous,
                    listing,
                    terminal_output(&editor),
                )?;
            }
            let mut waited_for_diagnostic = false;
            let redraw_requested = editor.screen_redraw_generation() != redraw
                && editor.screen_geometry_generation() == geometry;
            let diagnostic_to_redraw = diagnostic.is_some()
                && editor.command_line().is_none()
                && editor.history_output().is_none()
                && editor.message().is_none();
            if editor.completion_cancellation_pending() {
                let (cols, rows) = editor.dimensions();
                let mut diagnostic = Frame::new(cols, rows);
                renderer.render(&editor, &mut diagnostic);
                rv_tui::draw_with_terminal_output(
                    &mut out,
                    previous.as_ref(),
                    &diagnostic,
                    terminal_output(&editor),
                )?;
                input.borrow_mut().wait_for_diagnostic_redraw()?;
                editor.finish_completion_cancellation();
                previous = Some(diagnostic);
                waited_for_diagnostic = true;
            } else if redraw_requested {
                opening_report_on_narrow_screen = false;
                if diagnostic_to_redraw
                    && effects
                        .iter()
                        .all(|effect| matches!(effect, Effect::ContinueInput))
                    && let Some((mut diagnostic, _)) = diagnostic
                {
                    let (_, rows) = diagnostic.dimensions();
                    diagnostic.set_cursor(Some((0, rows.saturating_sub(1))));
                    rv_tui::draw_with_terminal_output(
                        &mut out,
                        previous.as_ref(),
                        &diagnostic,
                        terminal_output(&editor),
                    )?;
                    input.borrow_mut().wait_for_diagnostic_redraw()?;
                    waited_for_diagnostic = true;
                }
                if editor.option_report_clears_on_redraw() {
                    rv_view::render(&editor, &mut frame);
                    rv_tui::draw_with_terminal_output(
                        &mut out,
                        previous.as_ref(),
                        &frame,
                        terminal_output(&editor),
                    )?;
                    editor.clear_message();
                }
                previous = None;
            }
            renderer.prepare_interactive(&mut editor);
            for effect in effects {
                let wait_after_shell = diagnostic_to_redraw
                    && matches!(effect, Effect::RunShell { silence, save_error: None, .. }
                        if silence != rv_engine::ExSilence::Inherit);
                if let Effect::RunFilter {
                    mode: rv_engine::ShellIoMode::Replace,
                    shell_io,
                    ..
                } = &effect
                    && shell_io.silence != rv_engine::ExSilence::Inherit
                {
                    renderer.render(&editor, &mut frame);
                    let (_, rows) = frame.dimensions();
                    frame.set_cursor(Some((0, rows.saturating_sub(1))));
                    rv_tui::draw_with_terminal_output(
                        &mut out,
                        previous.as_ref(),
                        &frame,
                        terminal_output(&editor),
                    )?;
                    previous = Some(frame.clone());
                } else if matches!(
                    effect,
                    Effect::RunShell {
                        silence: rv_engine::ExSilence::Inherit,
                        ..
                    } | Effect::RunShell {
                        silence: rv_engine::ExSilence::Messages,
                        save_error: Some(_),
                        ..
                    } | Effect::RunFilter { .. }
                        | Effect::WarnReadonly { .. }
                ) || matches!(
                    &effect,
                    Effect::RunShell { silence: rv_engine::ExSilence::Messages, shell, .. }
                        if shell.as_os_str().is_empty()
                ) {
                    previous = None;
                } else if let Effect::RunShell { request, .. } = &effect
                    && let Some(previous) = previous.as_mut()
                {
                    let (cols, rows) = previous.dimensions();
                    let scroll = editor.plain_shell_command_line_scroll(*request);
                    for row in 0..usize::from(rows).min(scroll) as u16 {
                        for col in 0..cols {
                            previous.set_cell(col, row, Default::default());
                        }
                    }
                }
                if submit(effect, &mut editor, wait_after_shell) {
                    return finish(Some(terminal));
                }
                if wait_after_shell {
                    let (cols, rows) = rv_tui::size()?;
                    let mut blank = Frame::new(cols, rows);
                    blank.set_cursor(Some((0, 0)));
                    rv_tui::draw_with_terminal_output(
                        &mut out,
                        None,
                        &blank,
                        terminal_output(&editor),
                    )?;
                    input.borrow_mut().wait_for_diagnostic_redraw()?;
                    previous = None;
                    if !redraw_requested
                        && editor.dimensions() == (cols, rows)
                        && let Some(scrolled) = diagnostic_scroll
                        && scrolled <= usize::from(rows.saturating_sub(5))
                    {
                        shell_restore_rows = Some(scrolled as u16);
                    }
                    waited_for_diagnostic = true;
                }
            }
            let redraw_cursor_report = terminal_cursor_report
                && redraw_requested
                && previous_mode == rv_engine::Mode::Normal
                && editor.command_line().is_none()
                && editor.history_output().is_none();
            handled += 1;
            if continuation
                || dismissed_listing.is_some()
                || waited_for_diagnostic
                || completed_narrow_edit
                || redraw_cursor_report
                || numbered_redraw
                || redraw_completion
                || mode_message.shell_command_error()
                || editor.normal_interrupt_hint_visible()
                || handled == INPUT_BATCH_LIMIT
                || (deferred_shell_ack.get() && !editor.global_is_active())
            {
                break;
            }
            match next_event_with_preparation(
                &receiver,
                &sender,
                &input,
                &mut editor,
                false,
                &preparations,
                &prepared,
            )? {
                Some(next) => event = next,
                None => break,
            }
        }
        if deferred_shell_ack.get() && !editor.global_is_active() && !editor.command_is_pending() {
            deferred_shell_ack.set(false);
            let next_key = crate::shell::wait_for_ack_with(&terminal, || {
                let mut input = input.borrow_mut();
                input.refresh(&mut editor);
                input.acknowledge(&mut editor, false, None)
            })?;
            previous = None;
            input.borrow_mut().resume_after_shell(next_key);
        }
        #[cfg(feature = "lsp")]
        for effect in editor.refresh_lsp() {
            submit(effect, &mut editor, false);
        }
        preparations.borrow_mut().retain_pending(&editor);
        prepared.retain_pending(&editor);
        renderer.prepare_interactive(&mut editor);
        renderer.render_with_message_background(
            &editor,
            &mut frame,
            mode_message.command_background(&editor),
        );
        if let Some(rows) = shell_restore_rows {
            // Native still owns a full logical screen after reentering the
            // terminal. Only the rows exposed by message scroll are redrawn.
            let mut logical_screen = frame.clone();
            for row in 0..rows {
                for col in 0..frame.dimensions().0 {
                    logical_screen.set_cell(col, row, Default::default());
                }
            }
            previous = Some(logical_screen);
        }
        let mut output = terminal_output(&editor);
        if let Some(hide) = &transition_hide {
            output.hide_cursor = hide.as_deref();
        }
        // An intermediate frame in a long input burst is not a message-page update.
        let idle = handled < INPUT_BATCH_LIMIT || !input.borrow().has_buffered_terminal_input();
        mode_message.draw(&mut out, &editor, &mut previous, &mut frame, output, idle)?;
        #[cfg(feature = "syntax")]
        syntax.refresh(&mut editor, &frame);
        if mode_message.take_shell_command_error() {
            // Keep the error visible before the first body redraw. Ordinary
            // input remains queued, and a resize redraws at the new dimensions.
            input
                .borrow_mut()
                .wait_for_diagnostic_redraw_until(crate::resize_signals::pending)?;
            editor.clear_message();
            editor.request_terminal_redraw();
            if !crate::resize_signals::pending() {
                renderer.render(&editor, &mut frame);
                mode_message.draw(
                    &mut out,
                    &editor,
                    &mut previous,
                    &mut frame,
                    terminal_output(&editor),
                    true,
                )?;
            }
        }
    }
}

pub(crate) fn terminal_output(editor: &Editor) -> rv_tui::TerminalOutput<'_> {
    rv_tui::TerminalOutput {
        synchronized_output: true,
        clear_screen: editor.output_terminal_override(*b"cl"),
        cursor_address: editor.output_terminal_override(*b"cm"),
        clear_to_end_of_line: editor.output_terminal_override(*b"ce"),
        hide_cursor: editor.output_terminal_override(*b"vi"),
        show_cursor: editor.output_terminal_override(*b"ve"),
        reset_attributes: editor.output_terminal_override(*b"me"),
        bold_attributes: editor.output_terminal_override(*b"md"),
        reverse_attributes: editor.output_terminal_override(*b"mr"),
        color_count: editor.configured_color_count(),
        syntax_colors: Some(editor.syntax_colors()),
        foreground_color: color_capability(editor, *b"AF", *b"Sf"),
        background_color: color_capability(editor, *b"AB", *b"Sb"),
        opening_file_report_name: None,
        startup_cursor_query: None,
    }
}

fn color_capability(editor: &Editor, preferred: [u8; 2], fallback: [u8; 2]) -> Option<&[u8]> {
    let configured = editor.output_terminal_override(preferred);
    if configured == Some(&[]) {
        return editor.output_terminal_code(fallback).or(configured);
    }
    configured
}

pub(crate) fn decoded_key(decoded: DecodedInput) -> Option<Key> {
    match decoded_event(decoded)? {
        Event::Key(key) | Event::TerminalInput { key, .. } => Some(key),
        _ => None,
    }
}
pub(crate) fn decoded_event(decoded: DecodedInput) -> Option<Event> {
    if let DecodedInput::RawTermcode { bytes, decoded } = decoded {
        let Event::Key(key) = decoded_event(*decoded)? else {
            unreachable!("terminal candidate")
        };
        let raw = match std::str::from_utf8(&bytes) {
            Ok(text) => text
                .chars()
                .map(|c| match c {
                    '\x1b' => Key::Escape,
                    '\r' => Key::Enter,
                    c => Key::Char(c),
                })
                .collect(),
            Err(_) => bytes
                .into_iter()
                .map(|byte| match byte {
                    27 => Key::Escape,
                    13 => Key::Enter,
                    byte => Key::Char(char::from(byte)),
                })
                .collect(),
        };
        return Some(Event::TerminalInput { raw, key });
    }
    let key = match decoded {
        DecodedInput::RawTermcode { .. } => unreachable!("unwrapped terminal candidate"),
        DecodedInput::Paste(bytes) => {
            return Some(Event::Paste(rv_core::ByteText::from_bytes(&bytes)));
        }
        DecodedInput::CursorPositionReport { row, column } => {
            return Some(Event::TerminalCursorPosition { row, column });
        }
        DecodedInput::Key(key) => normalize_key(key.code, key.modifiers)?,
        DecodedInput::KittyKey(key) => normalize_kitty_key(key)?,
        DecodedInput::FocusGained => return Some(Event::FocusGained),
        DecodedInput::FocusLost => return None,
        DecodedInput::InvalidByte(byte) => Key::Char(char::from(byte)),
        DecodedInput::NativeCodepoint(value) => Key::Native(rv_core::NativeCodepoint::new(value)?),
        DecodedInput::Termcode {
            name: [242, byte],
            modifiers,
        } => Key::received_character(char::from(byte), terminal_modifiers(modifiers)),
        DecodedInput::Termcode {
            name: [255, b'X'],
            modifiers,
        } => normalize_key(KeyCode::Char('\0'), modifiers)?,
        DecodedInput::Termcode { name, modifiers } => {
            Key::from_terminal_code(name, terminal_modifiers(modifiers))
        }
    };
    Some(Event::Key(key))
}

struct InputReader {
    raw: RawInput,
    state: InputState,
    readonly_typeahead: std::collections::VecDeque<u8>,
    typeahead: crate::input::typeahead::Typeahead,
    eof: bool,
    prefer_input: bool,
    input_needed: bool,
    message_signals: crate::message_signals::MessageSignals,
    signal_as_escape: bool,
    ignore_startup_signal: bool,
    signal_event: bool,
}
impl InputReader {
    fn refresh(&mut self, editor: &mut Editor) {
        self.state.refresh(editor);
        if let Some(events) = editor.take_input_buffer_events() {
            self.state.apply_terminal_events(&events);
            let queued =
                rv_tui::InputDecoder::native_bytes_len(self.readonly_typeahead.make_contiguous())
                    + self.state.native_pending_len();
            self.typeahead.observe(events, queued);
        } else {
            self.typeahead.settle(editor);
        }
        self.signal_as_escape = editor.history_output().is_some_and(|output| output.more());
        self.ignore_startup_signal = editor
            .history_output()
            .is_some_and(|output| output.starts_on_blank_screen() && !output.more());
        self.input_needed = editor.input_buffer_needs_key();
    }
    fn drain_typeahead(&mut self) -> Vec<u8> {
        self.readonly_typeahead
            .drain(..)
            .chain(self.typeahead.ui.drain(..))
            .collect()
    }
    fn prefetch_readonly_typeahead(&mut self) -> io::Result<bool> {
        let maximum = 4096usize.saturating_sub(self.typeahead.ui.len());
        if maximum > 0 {
            match self.raw.read_packet(Some(Duration::ZERO), maximum) {
                Ok(RawRead::Bytes(bytes)) => self.typeahead.ui.extend(bytes),
                Ok(RawRead::Eof | RawRead::Timeout) => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        let interrupted =
            crate::input::contains_interrupt(self.readonly_typeahead.make_contiguous())
                || crate::input::contains_interrupt(self.typeahead.ui.make_contiguous());
        if interrupted {
            self.readonly_typeahead.clear();
            self.typeahead.interrupt();
        }
        Ok(interrupted)
    }
    fn finish_readonly_typeahead(&mut self, interrupted: bool) {
        if interrupted {
            self.readonly_typeahead.clear();
            self.typeahead.interrupt();
        }
    }
    fn wait_for_diagnostic_redraw(&mut self) -> io::Result<()> {
        self.wait_for_diagnostic_redraw_until(|| false)
    }
    fn wait_for_diagnostic_redraw_until(
        &mut self,
        should_resume: impl Fn() -> bool,
    ) -> io::Result<()> {
        if self.prefetch_readonly_typeahead()?
            || crate::readonly_warning::wait_until(
                &self.raw,
                Duration::from_millis(1006),
                should_resume,
            )?
        {
            self.interrupt_packet(true)?;
        }
        Ok(())
    }
    fn resume_after_shell(&mut self, key: Option<DecodedInput>) {
        if let Some(key) = key {
            self.state.prepend(key);
        }
        // Deliver the queued completion before resuming buffered terminal input.
        self.prefer_input = false;
    }
    fn key(&mut self) -> Option<Event> {
        if let Some(read) = &self.state.direct_read {
            let key = read.key?;
            self.state.direct_read = None;
            return Some(Event::DirectKey(key));
        }
        self.state
            .buffer_literal_protocol(&mut self.readonly_typeahead);
        if let Some(width) = self.state.begin_direct_read() {
            self.typeahead.consume_key(width);
            return None;
        }
        let (event, width) = self.state.pop_event_native()?;
        self.typeahead.delivered(width);
        Some(if std::mem::take(&mut self.signal_event) {
            Event::Interrupt
        } else {
            event
        })
    }
    fn has_terminal_lookahead(&self, event: &Event) -> bool {
        matches!(
            event,
            Event::Key(_)
                | Event::DirectKey(_)
                | Event::TerminalInput { .. }
                | Event::TerminalFragment { .. }
                | Event::ReparseTerminalInput { .. }
                | Event::ReparseTerminalSpan { .. }
        ) && self.has_buffered_terminal_input()
    }
    fn has_buffered_terminal_input(&self) -> bool {
        self.state.has_ready()
            || !self.readonly_typeahead.is_empty()
            || !self.typeahead.ui.is_empty()
    }
    fn interrupt_packet(&mut self, signal: bool) -> io::Result<()> {
        self.readonly_typeahead.clear();
        self.typeahead.interrupt();
        self.signal_event = signal && !self.signal_as_escape;
        if signal && self.signal_as_escape {
            self.state.interrupt_packet();
        } else {
            self.state.typed_interrupt_packet();
        }
        // got_int drains ui_inchar until empty before delivering Ctrl-C.
        // More retains its existing one-packet Escape response.
        if !signal || self.signal_event {
            self.drain_interrupted_raw()?;
        }
        Ok(())
    }
    fn drain_interrupted_raw(&mut self) -> io::Result<()> {
        loop {
            match self.raw.read_packet(Some(Duration::ZERO), 4096) {
                Ok(RawRead::Bytes(_)) => {}
                Ok(RawRead::Timeout | RawRead::Eof) => return Ok(()),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }
    fn take_interrupt_signal(&self) -> bool {
        self.message_signals.take() && !self.ignore_startup_signal
    }
    fn fill_ui(&mut self, wait: Option<Duration>, interrupts: bool) -> io::Result<(bool, bool)> {
        let maximum = if self.message_signals.pending() && !self.ignore_startup_signal {
            4096
        } else {
            4096usize.saturating_sub(self.typeahead.ui.len())
        };
        if maximum == 0 {
            return Ok((false, false));
        }
        match self.raw.read_packet(wait, maximum) {
            Ok(RawRead::Bytes(bytes)) => {
                if self.take_interrupt_signal() {
                    self.interrupt_packet(true)?;
                    return Ok((true, false));
                }
                if interrupts && crate::input::contains_interrupt(&bytes) {
                    self.interrupt_packet(false)?;
                    return Ok((true, false));
                }
                self.typeahead.ui.extend(bytes);
                Ok((false, false))
            }
            Ok(RawRead::Eof) => Ok((false, true)),
            Ok(RawRead::Timeout) => Ok((false, false)),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok((false, false)),
            Err(error) => Err(error),
        }
    }
    fn read(&mut self, wait: Option<Duration>) -> io::Result<bool> {
        if self.state.direct_read.is_some() {
            return self.read_direct_key(wait);
        }
        let buffered = !self.readonly_typeahead.is_empty()
            || !self.typeahead.ui.is_empty()
            || self.state.native_pending_len() > 0
            || self.typeahead.pending() > 0;
        // Incomplete decoder bytes belong to a blocked inchar. Wait for its
        // next read or deadline; ready typebuf and runnable input can break now.
        let runnable = !self.input_needed;
        let decoded = self.state.has_ready()
            || !self.readonly_typeahead.is_empty()
            || !self.typeahead.ui.is_empty();
        if (decoded || (buffered && runnable)) && self.take_interrupt_signal() {
            self.interrupt_packet(true)?;
            return Ok(true);
        }
        if !self.input_needed {
            return self.fill_ui(wait, true).map(|(interrupted, _)| interrupted);
        }
        if self.eof && !buffered {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "terminal input closed",
            ));
        }
        if buffered && self.fill_ui(Some(Duration::ZERO), true)?.0 {
            return Ok(true);
        }
        if self.readonly_typeahead.is_empty() {
            if self.typeahead.ui.is_empty() {
                let (interrupted, eof) =
                    self.fill_ui(wait, self.state.physical_ctrl_c_interrupts())?;
                if interrupted {
                    return Ok(true);
                }
                if eof {
                    self.state.finish();
                    self.eof = true;
                    return Ok(true);
                }
            }
            let limit = self.typeahead.limit(self.state.native_pending_len());
            if limit > 0 && !self.typeahead.ui.is_empty() {
                self.state.begin_native_read();
            }
            self.readonly_typeahead.extend(
                self.typeahead
                    .ui
                    .drain(..limit.min(self.typeahead.ui.len())),
            );
            // vgetorpeek calls ui_breakcheck again after inchar fills typebuf.
            if !self.readonly_typeahead.is_empty() && self.fill_ui(Some(Duration::ZERO), true)?.0 {
                return Ok(true);
            }
        }
        if let Some(byte) = self.readonly_typeahead.pop_front() {
            self.state.push(&[byte]);
            Ok(true)
        } else {
            Ok(false)
        }
    }
    fn read_direct_key(&mut self, wait: Option<Duration>) -> io::Result<bool> {
        if self.take_interrupt_signal() {
            return self.interrupt_direct_read();
        }
        let read = self
            .state
            .direct_read
            .as_mut()
            .expect("direct terminal read");
        if read.key.is_some() {
            return Ok(true);
        }
        // The retained typebuf suffix is read only after this direct key.
        let limit = read.read_limit();
        let result = if self.typeahead.ui.is_empty() {
            self.raw.read_packet(wait, limit)
        } else {
            Ok(RawRead::Bytes(
                self.typeahead
                    .ui
                    .drain(..limit.min(self.typeahead.ui.len()))
                    .collect(),
            ))
        };
        if self.take_interrupt_signal() {
            return self.interrupt_direct_read();
        }
        let read = self
            .state
            .direct_read
            .as_mut()
            .expect("direct terminal read");
        match result {
            Ok(RawRead::Bytes(bytes)) if crate::input::contains_interrupt(&bytes) => {
                return self.interrupt_direct_read();
            }
            Ok(RawRead::Bytes(bytes)) => read.push(&bytes),
            Ok(RawRead::Timeout) => read.expire(),
            Ok(RawRead::Eof) => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "terminal input closed",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Ok(false),
            Err(error) => return Err(error),
        }
        Ok(read.key.is_some())
    }
    fn interrupt_direct_read(&mut self) -> io::Result<bool> {
        let mut read = self.state.direct_read.take().expect("direct terminal read");
        self.discard_pending_terminal_keys()?;
        read.key = Some(Key::Escape);
        self.state.direct_read = Some(read);
        Ok(true)
    }
    fn discard_pending_terminal_keys(&mut self) -> io::Result<()> {
        self.readonly_typeahead.clear();
        self.typeahead.interrupt();
        self.state.discard_packet();
        self.drain_interrupted_raw()
    }
    fn pop_unmapped(&mut self) -> Option<DecodedInput> {
        let (key, width) = self.state.pop_native()?;
        self.typeahead.consume_key(width);
        Some(key)
    }
    fn read_mode_pager_input(&mut self, editor: &mut Editor) -> io::Result<Event> {
        let reclaimed = editor.reclaim_terminal_input();
        self.typeahead.reclaim_terminal(reclaimed);
        self.state.reclaim_terminal_bytes();
        self.refresh(editor);
        self.signal_as_escape = true;
        self.input_needed = true;
        loop {
            if let Some(decoded) = self.pop_unmapped()
                && let Some(key) = decoded_key(decoded)
            {
                return Ok(Event::DirectKey(key));
            }
            if crate::resize_signals::take() {
                let (cols, rows) = rv_tui::size()?;
                return Ok(Event::Resize { cols, rows });
            }
            let pending = self.state.needs_timeout();
            let wait = if pending {
                editor.terminal_input_timeout()
            } else {
                Some(Duration::from_millis(5))
            };
            if !self.read(wait)? && pending {
                self.state.expire_pending();
            }
        }
    }
    fn acknowledge(
        &mut self,
        editor: &mut Editor,
        clear_before_prompt: bool,
        bottom_row: Option<u16>,
    ) -> io::Result<Option<DecodedInput>> {
        let count = editor.reclaim_terminal_input();
        self.typeahead.reclaim_terminal(count);
        self.state.reclaim_terminal_bytes();
        let timeout = editor.terminal_input_timeout();
        self.input_needed = true;
        use std::io::Write;
        let mut attributes = rustix::termios::tcgetattr(&self.raw)?;
        attributes.make_raw();
        rustix::termios::tcsetattr(
            &self.raw,
            rustix::termios::OptionalActions::Now,
            &attributes,
        )?;
        let mut out = io::stdout();
        if clear_before_prompt {
            let reset = editor.output_terminal_code(*b"me").unwrap_or_default();
            for code in [*b"se", *b"ue", *b"ZR", *b"Te"]
                .into_iter()
                .filter_map(|name| editor.output_terminal_code(name))
                .filter(|&code| code != reset)
            {
                out.write_all(code)?;
            }
            out.write_all(reset)?;
            out.write_all(editor.output_terminal_code(*b"cl").unwrap_or_default())?;
        }
        if let Some(row) = bottom_row {
            rv_tui::move_cursor(&mut out, 0, row, editor.output_terminal_override(*b"cm"))?;
        }
        if !clear_before_prompt || bottom_row.is_some() {
            out.write_all(b"\r\n")?;
        }
        out.write_all(b"Press ENTER or type command to continue")?;
        out.flush()?;
        let acknowledged = editor.acknowledge_generated_input();
        self.refresh(editor);
        self.input_needed = true;
        if acknowledged {
            return Ok(None);
        }
        loop {
            if let Some(key) = self.pop_unmapped() {
                match decoded_key(key.clone()).map(|key| editor.external_acknowledgement(key)) {
                    Some(rv_engine::ExternalAcknowledgement::Ignore) | None => continue,
                    Some(rv_engine::ExternalAcknowledgement::Consume) => return Ok(None),
                    Some(rv_engine::ExternalAcknowledgement::Replay) => return Ok(Some(key)),
                }
            }
            let wait = if self.state.needs_timeout() {
                timeout
            } else {
                None
            };
            if !self.read(wait)? && self.state.needs_timeout() {
                self.state.expire_pending();
            }
        }
    }
}

fn next_event_with_preparation(
    receiver: &mpsc::Receiver<Message>,
    sender: &mpsc::Sender<Message>,
    input: &RefCell<InputReader>,
    editor: &mut Editor,
    blocking: bool,
    preparations: &RefCell<crate::preparation::PreparationTasks>,
    prepared: &crate::shell::PreparedFilters,
) -> io::Result<Option<Event>> {
    loop {
        preparations.borrow_mut().retain_pending(editor);
        if !preparations.borrow().busy() {
            return next_event(receiver, sender, input, editor, blocking);
        }
        let mut input = input.borrow_mut();
        input.refresh(editor);
        if let Some(Effect::SetTimer { id, after }) = input.state.timer(editor) {
            spawn_worker(sender, move || {
                thread::sleep(after);
                Ok(Event::Timer(id))
            });
        }
        match receiver.try_recv() {
            Ok(result) => {
                let event = result?;
                let request = match &event {
                    Event::FilterPrepared { request, .. }
                    | Event::FilterPreparationInterrupted { request, .. } => Some(*request),
                    _ => None,
                };
                if let Some(request) = request
                    && let Some(buffered) = preparations
                        .borrow_mut()
                        .finish(request, editor, prepared)?
                {
                    input.readonly_typeahead.extend(buffered);
                }
                if let Event::Timer(id) = event
                    && input.state.expire(id)
                {
                    if input.state.escape_preview_visible() {
                        editor.set_insert_escape_preview(true);
                        input.prefer_input = true;
                        return Ok(Some(event));
                    }
                    continue;
                }
                input.prefer_input = false;
                return Ok(Some(event));
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                return Err(io::Error::other("event channel closed"));
            }
        }
        // The installed handler owns resize notifications; geometry polling
        // must not turn the same signal into a second resize event.
        let resize_notified = crate::resize_signals::take();
        let (cols, rows) = rv_tui::size()?;
        if resize_notified
            || (!crate::resize_signals::active() && (cols, rows) != editor.dimensions())
        {
            return Ok(Some(Event::Resize { cols, rows }));
        }
        if !blocking {
            return Ok(None);
        }
        drop(input);
        thread::sleep(Duration::from_millis(5));
    }
}

fn next_event(
    receiver: &mpsc::Receiver<Message>,
    sender: &mpsc::Sender<Message>,
    input: &RefCell<InputReader>,
    editor: &mut Editor,
    blocking: bool,
) -> io::Result<Option<Event>> {
    loop {
        let mut input = input.borrow_mut();
        input.refresh(editor);
        if (input.prefer_input || input.state.needs_timeout())
            && input.read(Some(Duration::ZERO))?
            && input.state.needs_timeout()
        {
            continue;
        }
        if let Some(effect) = input.state.timer(editor) {
            let Effect::SetTimer { id, after } = effect else {
                unreachable!("input timer")
            };
            spawn_worker(sender, move || {
                thread::sleep(after);
                Ok(Event::Timer(id))
            });
        }
        if input.prefer_input
            && let Some(event) = input.key()
        {
            input.prefer_input = false;
            return Ok(Some(event));
        }
        match receiver.try_recv() {
            Ok(result) => {
                let event = result?;
                // The decoder can hold Esc while checking for an arrow or
                // a cursor report, before the engine sees any input.
                if let Event::Timer(id) = event
                    && editor.ctrl_x_timer_is_waiting(id)
                    && (input.state.needs_timeout() || input.state.has_ready())
                {
                    continue;
                }
                if let Event::Timer(id) = event
                    && (editor.mapping_timer_is_waiting(id)
                        || input.state.input_timer_is_waiting(id))
                    && input.message_signals.take()
                {
                    input.interrupt_packet(true)?;
                    input.prefer_input = false;
                    return Ok(input.key());
                }
                if let Event::Timer(id) = event
                    && input.state.expire(id)
                {
                    if input.state.escape_preview_visible() {
                        editor.set_insert_escape_preview(true);
                        input.prefer_input = true;
                        return Ok(Some(event));
                    }
                    continue;
                }
                input.prefer_input = true;
                return Ok(Some(event));
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                return Err(io::Error::other("event channel closed"));
            }
        }
        if let Some(event) = input.key() {
            input.prefer_input = false;
            return Ok(Some(event));
        }
        // The installed handler owns resize notifications; geometry polling
        // must not turn the same signal into a second resize event.
        let resize_notified = crate::resize_signals::take();
        let (cols, rows) = rv_tui::size()?;
        if resize_notified
            || (!crate::resize_signals::active() && (cols, rows) != editor.dimensions())
        {
            return Ok(Some(Event::Resize { cols, rows }));
        }
        // A bounded idle poll lets worker completions join the same event loop.
        // This interval is independent of the terminal-code deadline.
        let wait = if blocking {
            Duration::from_millis(5)
        } else {
            Duration::ZERO
        };
        if !input.read(Some(wait))? {
            if editor.set_mapping_wait_preview(true) {
                return Ok(Some(Event::ContinueInput));
            }
            if !blocking {
                return Ok(None);
            }
        }
    }
}

struct StartupPaths {
    explorer: bool,
    clean: bool,
    guide: bool,
    git_diff: bool,
    theme: String,
    list_themes: bool,
    config: Option<std::path::PathBuf>,
    files: Vec<std::path::PathBuf>,
    viminfo: Option<std::ffi::OsString>,
}

fn startup_paths(
    args: impl IntoIterator<Item = std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> io::Result<StartupPaths> {
    let home = home.map(std::path::PathBuf::from);
    let mut config = home
        .as_ref()
        .map(|home| home.join(".config/rust-vim/init.vim"));
    let mut explorer = false;
    let mut guide = false;
    let mut git_diff = false;
    let mut theme = None;
    let mut clean = false;
    let mut list_themes = false;
    let mut viminfo = None;
    let mut files = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--" {
            files.extend(args.map(std::path::PathBuf::from));
            break;
        }
        if arg == "--theme" {
            theme = Some(
                args.next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "--themeにはテーマ名が必要です")
                    })?,
            );
        } else if arg == "--list-themes" {
            list_themes = true;
        } else if arg == "--git-diff" {
            git_diff = true;
        } else if arg == "--explorer" {
            explorer = true;
        } else if arg == "--guide" {
            guide = true;
        } else if arg == "-u" || arg == "-i" {
            let value = args.next().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    if arg == "-u" {
                        "-uには設定ファイル名が必要です"
                    } else {
                        "-iには履歴ファイル名が必要です"
                    },
                )
            })?;
            if arg == "-u" {
                clean = value == "NONE";
                config = (!clean).then(|| value.into());
            } else {
                viminfo = Some(value);
            }
        } else {
            files.push(arg.into());
        }
    }
    let theme = theme.unwrap_or_else(|| if clean { "classic" } else { "default" }.into());
    Ok(StartupPaths {
        clean,
        explorer,
        guide,
        git_diff,
        theme,
        list_themes,
        config,
        files,
        viminfo,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn theme_flags_respect_clean_startup_and_literal_paths() {
        let parse =
            |args: &[&str]| super::startup_paths(args.iter().map(std::ffi::OsString::from), None);
        assert!(!parse(&[]).unwrap().clean);
        assert_eq!(parse(&[]).unwrap().theme, "default");
        assert_eq!(parse(&["-u", "NONE"]).unwrap().theme, "classic");
        let args = parse(&[
            "--git-diff",
            "--theme",
            "nord",
            "-u",
            "NONE",
            "--",
            "--list-themes",
        ])
        .unwrap();
        assert_eq!(args.theme, "nord");
        assert!(args.clean && args.git_diff && !args.list_themes);
        assert_eq!(args.files, [std::path::PathBuf::from("--list-themes")]);
        assert!(parse(&["--theme"]).is_err());
    }

    #[test]
    fn startup_configuration_path_and_disable_are_explicit() {
        let parse = |args: &[&str], home: Option<&str>| {
            super::startup_paths(
                args.iter().map(std::ffi::OsString::from),
                home.map(Into::into),
            )
            .map(|paths| (paths.config, paths.files))
        };
        assert_eq!(
            parse(&["input"], Some("/home/example")).unwrap(),
            (
                Some("/home/example/.config/rust-vim/init.vim".into()),
                vec!["input".into()]
            )
        );
        assert_eq!(
            parse(&["-u", "NONE", "input"], Some("/home/example")).unwrap(),
            (None, vec!["input".into()])
        );
        assert_eq!(
            parse(&["-u", "init.vim", "--", "-u"], None).unwrap(),
            (Some("init.vim".into()), vec!["-u".into()])
        );
        assert!(parse(&["-u"], None).is_err());
        assert_eq!(parse(&[], None).unwrap(), (None, Vec::new()));
    }
    #[test]
    fn guide_flag_respects_end_of_options() {
        let parse = |args: &[&str]| {
            super::startup_paths(args.iter().map(std::ffi::OsString::from), None).unwrap()
        };
        assert!(parse(&["--guide", "input"]).guide);
        let literal = parse(&["--", "--guide"]);
        assert!(!literal.guide);
        assert_eq!(literal.files, [std::path::PathBuf::from("--guide")]);
    }

    #[test]
    fn git_diff_accepts_paths_and_respects_end_of_options() {
        let parse = |args: &[&str]| {
            super::startup_paths(args.iter().map(std::ffi::OsString::from), None).unwrap()
        };
        let diff = parse(&["--git-diff", "src", "--", "-u"]);
        assert!(diff.git_diff);
        assert_eq!(diff.files, ["src", "-u"].map(std::path::PathBuf::from));
        let literal = parse(&["--", "--git-diff"]);
        assert!(!literal.git_diff);
        assert_eq!(literal.files, [std::path::PathBuf::from("--git-diff")]);
    }

    #[test]
    fn startup_retains_each_raw_filename_in_order() {
        use std::ffi::OsString;
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let paths = super::startup_paths(
            [
                OsString::from("one"),
                OsString::from_vec(b"raw\xff name".to_vec()),
                OsString::from("-u"),
                OsString::from("NONE"),
                OsString::from("--"),
                OsString::from("-u"),
                OsString::from("last"),
            ],
            None,
        )
        .unwrap();
        let names: Vec<_> = paths
            .files
            .into_iter()
            .map(|file| file.as_os_str().as_bytes().to_vec())
            .collect();
        assert_eq!(names, [b"one".as_slice(), b"raw\xff name", b"-u", b"last"]);
    }

    #[test]
    fn startup_selects_default_explicit_or_disabled_viminfo() {
        let parse = |args: &[&str]| {
            super::startup_paths(
                args.iter().map(std::ffi::OsString::from),
                Some("/home/example".into()),
            )
        };
        assert_eq!(parse(&[]).unwrap().viminfo, None);
        let explicit = parse(&["-i", "history", "--", "-i"]).unwrap();
        assert_eq!(explicit.viminfo, Some("history".into()));
        assert_eq!(explicit.files, [std::path::PathBuf::from("-i")]);
        assert_eq!(parse(&["-i", "NONE"]).unwrap().viminfo, Some("NONE".into()));
        assert!(parse(&["-i"]).is_err());
    }

    fn submit(effect: Effect, sender: &mpsc::Sender<Message>) -> bool {
        let (clipboard, _) = mpsc::channel();
        super::submit(
            effect,
            sender,
            &clipboard,
            &crate::fileio::ExpansionRegistry::default(),
            &crate::search::SearchService::new(sender.clone()),
            &crate::shell::PreparedFilters::default(),
        )
    }
    use super::*;
    use rv_engine::TimerId;
    use std::time::Duration;

    #[test]
    fn raw_terminal_control_keys_reach_mapping_resolution() {
        for (c, expected) in [
            ('a', 1),
            ('x', 24),
            ('z', 26),
            ('4', 28),
            ('5', 29),
            ('6', 30),
            ('7', 31),
            (' ', 0),
        ] {
            assert_eq!(
                normalize_key(KeyCode::Char(c), KeyModifiers::CONTROL),
                Some(Key::Char(char::from(expected))),
                "{c:?}"
            );
        }
        for (c, expected) in [
            ('m', Key::Enter),
            ('[', Key::Escape),
            ('?', Key::Char('\x7f')),
            ('h', Key::Char('\x08')),
            ('j', Key::Char('\n')),
        ] {
            assert_eq!(
                normalize_key(KeyCode::Char(c), KeyModifiers::CONTROL),
                Some(expected),
                "{c:?}"
            );
        }
        assert_eq!(
            normalize_key(KeyCode::Char('8'), KeyModifiers::CONTROL),
            None
        );
    }

    #[test]
    fn search_effect_is_dispatched_to_the_owned_worker() {
        let (sender, receiver) = mpsc::channel();
        let (clipboard, _) = mpsc::channel();
        let expansions = crate::fileio::ExpansionRegistry::default();
        let search = crate::search::SearchService::new(sender.clone());
        let mut editor = Editor::with_text("foo".into());
        editor
            .set_option("hls", rv_engine::OptionValue::Bool(true))
            .unwrap();
        editor.set_search_pattern("foo".into());
        for effect in editor.handle(Event::Resize { cols: 80, rows: 24 }) {
            assert!(!super::submit(
                effect,
                &sender,
                &clipboard,
                &expansions,
                &search,
                &crate::shell::PreparedFilters::default(),
            ));
        }
        let result = receiver
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        editor.handle(result);
        assert!(editor.search_highlights().unwrap().contains(0));
        assert!(!super::submit(
            Effect::CancelSearchHighlights,
            &sender,
            &clipboard,
            &expansions,
            &search,
            &crate::shell::PreparedFilters::default(),
        ));
    }

    #[test]
    fn modifier_worker_returns_relative_value_and_absolute_identity() {
        let (sender, receiver) = mpsc::channel();
        let cwd = std::env::current_dir().unwrap();
        let (clipboard, _) = mpsc::channel();
        let expansions = crate::fileio::ExpansionRegistry::default();
        let search = crate::search::SearchService::new(sender.clone());
        assert!(!super::submit(
            Effect::ModifyFilename {
                request: rv_engine::RequestId(20),
                path: "worker-relative".into(),
                modifiers: ":p:.".into(),
                options: Default::default(),
            },
            &sender,
            &clipboard,
            &expansions,
            &search,
            &crate::shell::PreparedFilters::default(),
        ));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::FilenameResolved {
                request: rv_engine::RequestId(20),
                result: Ok(rv_engine::ResolvedFilename {
                    value: "worker-relative".into(),
                    absolute: cwd.join("worker-relative")
                })
            }
        );
    }

    #[test]
    fn filename_worker_returns_the_matching_request_and_absolute_path() {
        let (sender, receiver) = mpsc::channel();
        let cwd = std::env::current_dir().unwrap();
        let path = std::path::PathBuf::from("worker-name|literal");
        assert!(!submit(
            Effect::ResolveFilename {
                request: rv_engine::RequestId(19),
                path: path.clone()
            },
            &sender
        ));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::FilenameResolved {
                request: rv_engine::RequestId(19),
                result: Ok(cwd.join(path).into())
            }
        );
    }

    #[test]
    fn file_worker_returns_a_load_event() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("input");
        std::fs::write(&path, b"worker\n").unwrap();
        let (sender, receiver) = mpsc::channel();
        assert!(!submit(
            Effect::LoadFile {
                request: rv_engine::RequestId(7),
                path
            },
            &sender
        ));
        let Event::FileLoadedConfigured {
            request,
            result,
            empty_buffer,
        } = receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap()
        else {
            panic!("file event");
        };
        assert_eq!(request, rv_engine::RequestId(7));
        assert_eq!(result.unwrap().text, "worker".into());
        assert!(!empty_buffer);
    }

    #[test]
    fn worker_and_typed_events_share_the_same_queue() {
        let (sender, receiver) = mpsc::channel();
        sender.send(Ok(Event::Key(Key::Escape))).unwrap();
        spawn_worker(&sender, || Ok(Event::Resize { cols: 10, rows: 5 }));
        assert_eq!(receiver.recv().unwrap().unwrap(), Event::Key(Key::Escape));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::Resize { cols: 10, rows: 5 }
        );
    }

    #[test]
    fn clipboard_requests_keep_their_values_and_order_on_the_worker_channel() {
        let (sender, _) = mpsc::channel();
        let (clipboard, requests) = mpsc::channel();
        let read = Effect::ReadClipboard {
            request: rv_engine::RequestId(91),
            clipboard: rv_engine::Clipboard::Clipboard,
        };
        let write = Effect::SetClipboard {
            request: rv_engine::RequestId(92),
            clipboard: rv_engine::Clipboard::Primary,
            value: rv_engine::Register {
                text: "synthetic".into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        };
        assert!(!super::submit(
            read.clone(),
            &sender,
            &clipboard,
            &crate::fileio::ExpansionRegistry::default(),
            &crate::search::SearchService::new(sender.clone()),
            &crate::shell::PreparedFilters::default(),
        ));
        assert!(!super::submit(
            write.clone(),
            &sender,
            &clipboard,
            &crate::fileio::ExpansionRegistry::default(),
            &crate::search::SearchService::new(sender.clone()),
            &crate::shell::PreparedFilters::default(),
        ));
        assert_eq!(requests.recv().unwrap(), read);
        assert_eq!(requests.recv().unwrap(), write);
    }

    #[test]
    fn cancellation_effect_interrupts_the_registered_expansion_worker() {
        let temp = tempfile::tempdir().unwrap();
        let started = temp.path().join("started");
        let finished = temp.path().join("finished");
        let pattern = format!(
            "`touch {}; sleep 3; touch {}; printf candidate`",
            started.display(),
            finished.display()
        );
        let (sender, receiver) = mpsc::channel();
        let (clipboard, _) = mpsc::channel();
        let expansions = crate::fileio::ExpansionRegistry::default();
        let request = rv_engine::RequestId(101);
        assert!(!super::submit(
            Effect::ExpandFilename {
                identifiers: Box::default(),
                matching: Box::default(),
                shell: "/bin/sh".into(),
                command_flag: "-c".into(),
                shell_xquote: "".into(),
                shell_xescape: "".into(),
                request,
                pattern: pattern.into()
            },
            &sender,
            &clipboard,
            &expansions,
            &crate::search::SearchService::new(sender.clone()),
            &crate::shell::PreparedFilters::default(),
        ));
        let before = std::time::Instant::now();
        while !started.exists() {
            assert!(before.elapsed() < Duration::from_secs(2));
            thread::sleep(Duration::from_millis(5));
        }
        assert!(!super::submit(
            Effect::CancelFilename { request },
            &sender,
            &clipboard,
            &expansions,
            &crate::search::SearchService::new(sender.clone()),
            &crate::shell::PreparedFilters::default(),
        ));
        let event = receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
        assert!(
            matches!(event, Event::FilenameResolved { request: id, result: Err(_) } if id == request)
        );
        assert!(!finished.exists());
    }

    #[test]
    fn input_continuations_use_the_event_channel() {
        let (sender, receiver) = mpsc::channel();
        assert!(!submit(Effect::ContinueInput, &sender));
        assert_eq!(receiver.try_recv().unwrap().unwrap(), Event::ContinueInput);
    }

    #[test]
    fn timer_completion_uses_the_event_channel() {
        let (sender, receiver) = mpsc::channel();
        assert!(!submit(
            Effect::SetTimer {
                id: TimerId(42),
                after: Duration::from_millis(1)
            },
            &sender
        ));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::Timer(TimerId(42))
        );
        assert!(submit(Effect::Quit, &sender));
    }
}

#[cfg(test)]
mod raw_tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};
    #[test]
    fn eof_delivers_the_incomplete_character_before_reporting_closed_input() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        };
        peer.write_all(&[0xc3]).unwrap();
        drop(peer);
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.state.pop().is_none());
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.state.pop(), Some(DecodedInput::InvalidByte(195)));
        assert_eq!(
            reader.read(Some(Duration::ZERO)).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }
}

#[cfg(test)]
mod input_fairness_tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};
    #[test]
    fn a_busy_worker_queue_cannot_starve_a_physical_interrupt() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let input = RefCell::new(InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        });
        let (sender, receiver) = mpsc::channel();
        sender.send(Ok(Event::ContinueInput)).unwrap();
        sender.send(Ok(Event::ContinueInput)).unwrap();
        peer.write_all(&[3]).unwrap();
        let mut editor = Editor::default();
        let first = next_event(&receiver, &sender, &input, &mut editor, false).unwrap();
        let second = next_event(&receiver, &sender, &input, &mut editor, false).unwrap();
        assert!([first.clone(), second.clone()].contains(&Some(Event::Key(Key::Char('\x03')))));
        assert!([first, second].contains(&Some(Event::ContinueInput)));
    }
}

#[cfg(test)]
mod shell_resume_tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn shell_completion_precedes_the_ack_key_and_its_remaining_input() {
        let (source, _peer) = UnixStream::pair().unwrap();
        let mut reader = InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        };
        reader.state.push(b":wq\r");
        let colon = reader.state.pop().unwrap();
        reader.resume_after_shell(Some(colon));
        let input = RefCell::new(reader);
        let (sender, receiver) = mpsc::channel();
        sender
            .send(Ok(Event::Resize { cols: 80, rows: 24 }))
            .unwrap();
        let mut editor = Editor::default();
        assert!(matches!(
            next_event(&receiver, &sender, &input, &mut editor, false).unwrap(),
            Some(Event::Resize { .. })
        ));
        assert_eq!(
            next_event(&receiver, &sender, &input, &mut editor, false).unwrap(),
            Some(Event::Key(Key::Char(':')))
        );
        assert_eq!(
            next_event(&receiver, &sender, &input, &mut editor, false).unwrap(),
            Some(Event::Key(Key::Char('w')))
        );
    }
}

#[cfg(test)]
mod readonly_typeahead_tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};

    #[test]
    fn readonly_wait_retains_raw_typeahead_for_resume_but_drops_it_on_interrupt() {
        for interrupted in [false, true] {
            let (source, mut peer) = UnixStream::pair().unwrap();
            let mut reader = InputReader {
                raw: RawInput::from_fd(source).unwrap(),
                state: InputState::default(),
                readonly_typeahead: Default::default(),
                typeahead: Default::default(),
                eof: false,
                prefer_input: true,
                input_needed: true,
                message_signals: Default::default(),
                signal_as_escape: true,
                ignore_startup_signal: false,
                signal_event: false,
            };
            peer.write_all(b"Z\x1b").unwrap();
            reader.prefetch_readonly_typeahead().unwrap();
            assert_eq!(
                reader.raw.read_packet(Some(Duration::ZERO), 1).unwrap(),
                RawRead::Timeout
            );
            reader.finish_readonly_typeahead(interrupted);
            if interrupted {
                assert!(!reader.read(Some(Duration::ZERO)).unwrap());
                assert!(reader.key().is_none());
            } else {
                let mut editor = Editor::with_text("abc".into());
                editor.observe_input_buffer();
                reader.refresh(&mut editor);
                assert!(reader.read(Some(Duration::ZERO)).unwrap());
                let key = reader.key().unwrap();
                assert_eq!(key, Event::Key(Key::Char('Z')));
                editor.handle(key);
                reader.refresh(&mut editor);
                assert!(reader.read(Some(Duration::ZERO)).unwrap());
                let pending = reader.key().unwrap();
                assert_eq!(
                    pending,
                    Event::TerminalFragment {
                        id: 1,
                        raw: vec![Key::Escape],
                        candidate: rv_engine::TerminalCandidate::Pending
                    }
                );
                editor.handle(pending);
                reader.refresh(&mut editor);
                assert_eq!(editor.buffer().text(), "abc");
                assert_eq!(editor.queued_keys().count(), 1);
                reader.state.expire_pending();
                let key = reader.key().unwrap();
                assert_eq!(
                    key,
                    Event::ReparseTerminalSpan {
                        ids: vec![1],
                        raw: vec![],
                        pieces: vec![rv_engine::TerminalInputPiece {
                            id: 2,
                            raw: vec![Key::Escape],
                            candidate: rv_engine::TerminalCandidate::Literal
                        }]
                    }
                );
                editor.handle(key);
                reader.refresh(&mut editor);
                assert!(editor.queued_keys().next().is_none());
                assert_eq!(editor.buffer().text(), "abc");
                assert_eq!(reader.typeahead.pending(), 0);
            }
        }
    }
    #[test]
    fn prefetched_interrupt_is_not_replayed_after_the_readonly_warning() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        };
        peer.write_all(b"j\x03x").unwrap();
        reader.prefetch_readonly_typeahead().unwrap();
        assert!(reader.readonly_typeahead.is_empty());
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.key().is_none());
    }
    #[test]
    fn prefetched_modified_ctrl_c_interrupts_the_readonly_warning() {
        for sequence in [
            b"\x1b[27;5;99~".as_slice(),
            b"\x1b[27;5;67~",
            b"\x1b[99;5u",
            b"\x1b[67;5u",
        ] {
            let (source, mut peer) = UnixStream::pair().unwrap();
            let mut reader = InputReader {
                raw: RawInput::from_fd(source).unwrap(),
                state: InputState::default(),
                readonly_typeahead: Default::default(),
                typeahead: Default::default(),
                eof: false,
                prefer_input: true,
                input_needed: true,
                message_signals: Default::default(),
                signal_as_escape: true,
                ignore_startup_signal: false,
                signal_event: false,
            };
            peer.write_all(sequence).unwrap();
            assert!(reader.prefetch_readonly_typeahead().unwrap());
            assert!(reader.readonly_typeahead.is_empty());
            assert!(!reader.read(Some(Duration::ZERO)).unwrap());
            assert!(reader.key().is_none());
        }
    }
    #[test]
    fn prefetched_eof_still_delivers_an_incomplete_character_before_closing() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        };
        peer.write_all(&[0xc3]).unwrap();
        drop(peer);
        reader.prefetch_readonly_typeahead().unwrap();
        reader.prefetch_readonly_typeahead().unwrap();
        reader.finish_readonly_typeahead(false);
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.state.pop().is_none());
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.state.pop(), Some(DecodedInput::InvalidByte(195)));
    }
}

#[cfg(test)]
mod packet_interrupt_tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};
    #[test]
    fn a_physical_interrupt_discards_both_sides_of_its_raw_packet() {
        for code in [
            b"\x03".as_slice(),
            b"\x1b[27;5;99~",
            b"\x1b[27;5;67~",
            b"\x1b[99;5u",
            b"\x1b[67;5u",
        ] {
            for prefix in [b"x".as_slice(), b"iZ", b"xx", b":s/a/Z/\r"] {
                for suffix in [b"".as_slice(), b"x", b"iY\x1b"] {
                    let (source, mut peer) = UnixStream::pair().unwrap();
                    let mut reader = InputReader {
                        raw: RawInput::from_fd(source).unwrap(),
                        state: InputState::default(),
                        readonly_typeahead: Default::default(),
                        typeahead: Default::default(),
                        eof: false,
                        prefer_input: true,
                        input_needed: true,
                        message_signals: Default::default(),
                        signal_as_escape: true,
                        ignore_startup_signal: false,
                        signal_event: false,
                    };
                    peer.write_all(&[prefix, code, suffix].concat()).unwrap();
                    assert!(reader.read(Some(Duration::ZERO)).unwrap());
                    assert_eq!(
                        reader.key(),
                        Some(Event::Key(Key::Char('\x03'))),
                        "{prefix:?}/{code:?}/{suffix:?}"
                    );
                    assert!(!reader.read(Some(Duration::ZERO)).unwrap());
                    assert!(reader.key().is_none());
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod raw_packet_queue_tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};
    fn reader(source: UnixStream) -> InputReader {
        InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        }
    }
    #[test]
    fn literal_protocol_sees_the_already_read_typeahead_packet() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        let mut editor = Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
        editor.observe_input_buffer();
        for c in [':', '"', 'q', '\x16'] {
            editor.handle(Event::Key(Key::Char(c)));
        }
        reader.refresh(&mut editor);
        peer.write_all(b"\x1b[97;5uZ").unwrap();
        for _ in 0..32 {
            if let Some(event) = reader.key() {
                editor.handle(event);
                reader.refresh(&mut editor);
                if editor
                    .command_line_text()
                    .unwrap()
                    .to_bytes()
                    .ends_with(b"Z")
                {
                    break;
                }
            } else {
                reader.read(Some(Duration::ZERO)).unwrap();
            }
        }
        assert_eq!(editor.command_line_text().unwrap().to_bytes(), b"\"q\x01Z");
        assert!(reader.readonly_typeahead.is_empty());
    }
    pub(crate) fn verify_startup_signal_wait() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        let mut editor = Editor::default();
        editor.show_startup_output(vec!["file information".into()], None);
        reader.refresh(&mut editor);
        reader.message_signals.sync(true).unwrap();
        // SAFETY: this isolated test owns the SIGINT handler; no other test runs here.
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        peer.write_all(b"\r").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Key(Key::Enter)));
        assert!(!reader.message_signals.pending());
    }
    pub(crate) fn verify_os_signal_input() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        let mut editor = Editor::with_text("a".repeat(1000));
        editor.observe_input_buffer();
        reader.refresh(&mut editor);
        reader.message_signals.sync(true).unwrap();
        let signal = || {
            // SAFETY: this isolated process owns its signal handler and sends
            // SIGINT only to the current thread, without other running tests.
            assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        };
        signal();
        signal();
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.key().is_none());
        assert!(reader.message_signals.pending());
        peer.write_all(b"jiZ").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Interrupt));
        assert!(reader.key().is_none());
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        assert!(!reader.message_signals.pending());

        for size in [4095, 4096, 4097, 8192] {
            signal();
            peer.write_all(&vec![b'x'; size]).unwrap();
            assert!(reader.read(Some(Duration::ZERO)).unwrap());
            assert_eq!(reader.key(), Some(Event::Interrupt));
            assert!(!reader.read(Some(Duration::ZERO)).unwrap(), "{size}");
            assert!(reader.key().is_none());
        }

        reader.state.push(b"\x1b");
        let Some(Effect::SetTimer { id, .. }) = reader.state.timer(&mut editor) else {
            panic!("pending Escape")
        };
        signal();
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        let pending = reader.key().unwrap();
        assert!(
            matches!(&pending, Event::TerminalFragment { raw, candidate: rv_engine::TerminalCandidate::Pending, .. } if raw == &vec![Key::Escape])
        );
        editor.handle(pending);
        reader.refresh(&mut editor);
        assert_eq!(editor.queued_keys().count(), 1);
        assert!(reader.message_signals.pending());
        assert!(reader.state.input_timer_is_waiting(id));
        peer.write_all(b"j").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Interrupt));
        editor.handle(Event::Interrupt);
        reader.refresh(&mut editor);
        assert!(editor.queued_keys().next().is_none());
        assert!(!reader.state.expire(id));
        assert!(reader.key().is_none());

        editor.set_register(
            rv_engine::RegisterName::new('a').unwrap(),
            rv_engine::Register {
                text: "l".repeat(300).into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        );
        for key in ['@', 'a'] {
            reader.typeahead.delivered(1);
            editor.handle(Event::Key(Key::Char(key)));
            reader.refresh(&mut editor);
        }
        assert!(!reader.input_needed);
        assert!(reader.typeahead.pending() > 0);
        signal();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Interrupt));
        editor.handle(Event::Interrupt);
        reader.refresh(&mut editor);
        assert_eq!(editor.queued_keys().count(), 0);
        assert_eq!(reader.typeahead.pending(), 0);
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
    }
    pub(crate) fn verify_generated_signal_input() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        let mut editor = Editor::with_text("abc".into());
        editor.observe_input_buffer();
        for (lhs, rhs) in [("Q", "Z"), ("ZX", "M")] {
            editor
                .set_mapping(
                    &[rv_engine::MappingMode::Insert],
                    lhs.chars().map(Key::Char).collect(),
                    rhs.chars().map(Key::Char).collect(),
                    true,
                )
                .unwrap();
        }
        for key in "3iAQ".chars() {
            reader.typeahead.delivered(1);
            editor.handle(Event::Key(Key::Char(key)));
            reader.refresh(&mut editor);
        }
        assert!(reader.input_needed);
        assert!(reader.typeahead.pending() > 0);
        reader.message_signals.sync(true).unwrap();
        // SAFETY: the existing signal test calls this helper only inside its
        // isolated child process, after restoring its previous test handler.
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.message_signals.pending());
        assert!(reader.key().is_none());
        assert!(editor.set_mapping_wait_preview(true));
        peer.write_all(b"j").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Interrupt));
        editor.handle(Event::Interrupt);
        reader.refresh(&mut editor);
        assert_eq!(editor.buffer().text(), "Aabc");
        assert_eq!(editor.cursor(), (0, 0));
        assert_eq!(editor.queued_keys().count(), 0);
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.key().is_none());
    }
    pub(crate) fn verify_generated_signal_timer() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        let mut editor = Editor::with_text("abc\nnext".into());
        editor.observe_input_buffer();
        for (lhs, rhs) in [("Q", "Z"), ("ZX", "M")] {
            editor
                .set_mapping(
                    &[rv_engine::MappingMode::Insert],
                    lhs.chars().map(Key::Char).collect(),
                    rhs.chars().map(Key::Char).collect(),
                    true,
                )
                .unwrap();
        }
        let mut deadline = None;
        for key in "3iAQ".chars() {
            reader.typeahead.delivered(1);
            for effect in editor.handle(Event::Key(Key::Char(key))) {
                if let Effect::SetTimer { id, .. } = effect {
                    deadline = Some(id);
                }
            }
            reader.refresh(&mut editor);
        }
        let deadline = deadline.expect("mapping wait deadline");
        reader.message_signals.sync(true).unwrap();
        // SAFETY: the existing isolated signal child owns the installed handler.
        assert_eq!(unsafe { libc::raise(libc::SIGINT) }, 0);
        let input = RefCell::new(reader);
        let (sender, receiver) = mpsc::channel();
        let preview = next_event(&receiver, &sender, &input, &mut editor, false)
            .unwrap()
            .unwrap();
        assert_eq!(preview, Event::ContinueInput);
        editor.handle(preview);
        let stale = Event::Timer(rv_engine::TimerId(deadline.0 + 1));
        sender.send(Ok(stale.clone())).unwrap();
        assert_eq!(
            next_event(&receiver, &sender, &input, &mut editor, false).unwrap(),
            Some(stale.clone())
        );
        editor.handle(stale);
        assert!(input.borrow().message_signals.pending());
        sender.send(Ok(Event::Timer(deadline))).unwrap();
        assert_eq!(
            next_event(&receiver, &sender, &input, &mut editor, false).unwrap(),
            Some(Event::Interrupt)
        );
        editor.handle(Event::Interrupt);
        assert_eq!(editor.buffer().text(), "Aabc\nnext");
        assert_eq!(editor.queued_keys().count(), 0);
        peer.write_all(b"j").unwrap();
        let event = next_event(&receiver, &sender, &input, &mut editor, false)
            .unwrap()
            .unwrap();
        assert_eq!(event, Event::Key(Key::Char('j')));
        editor.handle(event);
        assert_eq!(editor.cursor(), (1, 0));
    }
    #[test]
    fn ready_mapping_suffix_precedes_a_temporary_wait_preview() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let reader = RefCell::new(reader(source));
        let mut editor = Editor::with_text("abc".into());
        for (lhs, rhs) in [("Q", "Z"), ("ZX", "M")] {
            editor
                .set_mapping(
                    &[rv_engine::MappingMode::Insert],
                    lhs.chars().map(Key::Char).collect(),
                    rhs.chars().map(Key::Char).collect(),
                    true,
                )
                .unwrap();
        }
        for key in "iAQ".chars() {
            editor.handle(Event::Key(Key::Char(key)));
        }
        assert!(editor.input_buffer_needs_key());
        peer.write_all(b"X").unwrap();
        let (sender, receiver) = mpsc::channel();
        let event = next_event(&receiver, &sender, &reader, &mut editor, false)
            .unwrap()
            .unwrap();
        assert_eq!(event, Event::Key(Key::Char('X')));
        assert_eq!(editor.mapping_wait_preview(), None);
        editor.handle(event);
        assert_eq!(editor.buffer().text(), "AMabc");
    }
    #[test]
    fn a_later_interrupt_preempts_both_raw_and_decoded_typeahead() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        peer.write_all(b"xy").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        peer.write_all(b"z\x03iZ").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Key(Key::Char('\x03'))));
        assert!(reader.key().is_none());
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
    }
    #[test]
    fn buffered_bytes_are_decoded_only_after_terminal_settings_are_refreshed() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = reader(source);
        peer.write_all(b"q\x1b[999~").unwrap();
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Key(Key::Char('q'))));
        let mut editor = Editor::default();
        editor.set_terminal_code(*b"zz", b"\x1b[999~".to_vec());
        reader.state.refresh(&editor);
        for _ in 0..6 {
            assert!(reader.read(Some(Duration::ZERO)).unwrap());
        }
        assert!(
            matches!(reader.state.pop(), Some(DecodedInput::RawTermcode { decoded, .. }) if matches!(*decoded, DecodedInput::Termcode {
                name: [b'z', b'z'],
                ..
            }))
        );
        assert!(reader.state.pop().is_none());
    }
}

#[cfg(test)]
mod generated_typeahead_tests {
    use super::*;
    use std::{io::Write, os::unix::net::UnixStream};
    #[test]
    fn runnable_macro_input_keeps_the_ui_buffer_full_until_vgetc_needs_more() {
        let (source, mut peer) = UnixStream::pair().unwrap();
        let mut reader = InputReader {
            raw: RawInput::from_fd(source).unwrap(),
            state: InputState::default(),
            readonly_typeahead: Default::default(),
            typeahead: Default::default(),
            eof: false,
            prefer_input: true,
            input_needed: true,
            message_signals: Default::default(),
            signal_as_escape: true,
            ignore_startup_signal: false,
            signal_event: false,
        };
        let mut editor = Editor::with_text("a".repeat(1000));
        editor.observe_input_buffer();
        editor.set_register(
            rv_engine::RegisterName::new('a').unwrap(),
            rv_engine::Register {
                text: "l".repeat(300).into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        );
        for key in ['@', 'a'] {
            reader.typeahead.delivered(1);
            editor.handle(Event::Key(Key::Char(key)));
            reader.refresh(&mut editor);
        }
        assert!(editor.cursor().1 > 0 && editor.cursor().1 < 300);
        assert!(
            editor
                .queued_keys()
                .any(|key| key.source == rv_engine::KeySource::Macro)
        );
        peer.write_all(&[vec![b'x'; 4096], vec![3]].concat())
            .unwrap();
        assert!(!reader.read(Some(Duration::ZERO)).unwrap());
        assert!(reader.key().is_none());
        assert_eq!(reader.typeahead.ui.len(), 4096);
        editor.handle(Event::ContinueInput);
        reader.refresh(&mut editor);
        assert_eq!(editor.cursor(), (0, 300));
        assert!(reader.read(Some(Duration::ZERO)).unwrap());
        assert_eq!(reader.key(), Some(Event::Key(Key::Char('\x03'))));
        assert_eq!(editor.buffer().text(), "a".repeat(1000));
    }
}

#[cfg(test)]
mod named_arrow_tests {
    use super::*;
    #[test]
    fn named_arrows_reach_the_editor_as_keys() {
        for (name, key, bytes) in [
            (*b"kl", Key::Left, b"\x1bOD"),
            (*b"kr", Key::Right, b"\x1bOC"),
            (*b"ku", Key::Up, b"\x1bOA"),
            (*b"kd", Key::Down, b"\x1bOB"),
        ] {
            assert_eq!(
                decoded_event(DecodedInput::Termcode {
                    name,
                    modifiers: KeyModifiers::NONE
                }),
                Some(Event::Key(key))
            );
            let mut input = InputState::default();
            input.push(&bytes[..1]);
            assert!(input.pop().is_none());
            input.push(&bytes[1..]);
            assert_eq!(
                decoded_event(input.pop().unwrap()),
                Some(Event::TerminalInput {
                    raw: bytes
                        .iter()
                        .map(|byte| if *byte == 27 {
                            Key::Escape
                        } else {
                            Key::Char(char::from(*byte))
                        })
                        .collect(),
                    key
                })
            );
        }
    }
}

#[cfg(test)]
mod special_key_transport_tests {
    use super::*;
    #[test]
    fn named_special_keys_are_delivered_instead_of_discarded() {
        for (name, modifiers) in [
            (*b"k1", KeyModifiers::NONE),
            (*b"#2", KeyModifiers::NONE),
            (*b"ku", KeyModifiers::ALT),
            (*b"kh", KeyModifiers::SHIFT),
        ] {
            assert!(
                decoded_event(DecodedInput::Termcode { name, modifiers }).is_some(),
                "{name:?}"
            );
        }
    }
}

#[cfg(test)]
mod special_protocol_normalization_tests {
    use super::*;
    #[test]
    fn protocol_and_named_keys_use_the_same_special_identity() {
        for (code, modifiers, name, mask) in [
            (KeyCode::Home, KeyModifiers::SHIFT, *b"#2", 0),
            (KeyCode::Left, KeyModifiers::CONTROL, [253, 85], 0),
            (KeyCode::Up, KeyModifiers::ALT, *b"ku", 8),
            (KeyCode::F(13), KeyModifiers::NONE, *b"F3", 0),
            (KeyCode::F(1), KeyModifiers::META, *b"k1", 16),
            (KeyCode::BackTab, KeyModifiers::SHIFT, *b"kB", 0),
        ] {
            assert_eq!(
                normalize_key(code, modifiers),
                Some(Key::Special {
                    name,
                    modifiers: mask
                })
            );
        }
        assert_eq!(
            decoded_event(DecodedInput::Termcode {
                name: *b"kb",
                modifiers: KeyModifiers::CONTROL
            }),
            Some(Event::Key(Key::Special {
                name: *b"kb",
                modifiers: 4
            }))
        );
        assert_eq!(
            decoded_event(DecodedInput::Termcode {
                name: [253, 65],
                modifiers: KeyModifiers::NONE
            }),
            Some(Event::Key(Key::Up))
        );
    }
}

#[cfg(test)]
mod initial_shell_tests {
    use std::{
        ffi::OsString,
        os::unix::ffi::{OsStrExt, OsStringExt},
    };
    #[test]
    fn initial_shell_escapes_spaces_but_keeps_other_bytes_and_uses_the_default_when_empty() {
        for (value, expected) in [
            (None, b"/bin/sh".as_slice()),
            (Some(b"".as_slice()), b"/bin/sh"),
            (
                Some(b"/tmp/raw-\xff shell\t\\\"".as_slice()),
                b"/tmp/raw-\xff\\ shell\t\\\"",
            ),
            (Some(b"/bin/bash -e".as_slice()), b"/bin/bash\\ -e"),
        ] {
            assert_eq!(
                super::initial_shell(value.map(|v| OsString::from_vec(v.to_vec()))).as_bytes(),
                expected
            );
        }
    }
}

/// Option defaults Vim derives from the process rather than its option table.
/// Shared with the differential drivers so they observe the same defaults.
pub fn apply_process_option_defaults(editor: &mut Editor) {
    // Vim's 'modeline' default is off when the real user is root.
    if rustix::process::getuid().is_root() {
        editor
            .set_option_default("modeline", rv_engine::OptionValue::Bool(false))
            .expect("modeline option");
    }
}
