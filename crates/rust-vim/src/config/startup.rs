use super::ConfigEntry;
use rv_engine::{Editor, Effect, Event, Key};
use std::{collections::VecDeque, path::PathBuf};

/// Serializes sourced Ex commands and the subsequent argument-file load.
pub struct Startup {
    path: PathBuf,
    entries: VecDeque<ConfigEntry>,
    active_line: Option<usize>,
    messages: Vec<String>,
    reports: Vec<String>,
    file: Option<PathBuf>,
    opening_file: bool,
    complete: bool,
    held_input: VecDeque<Event>,
}
impl Startup {
    pub fn new(path: PathBuf, entries: Vec<ConfigEntry>, file: Option<PathBuf>) -> Self {
        Self {
            path,
            entries: entries.into(),
            active_line: None,
            messages: Vec::new(),
            reports: Vec::new(),
            file,
            opening_file: false,
            complete: false,
            held_input: VecDeque::new(),
        }
    }
    pub fn is_complete(&self) -> bool {
        self.complete
    }
    fn capture_message(&mut self, editor: &Editor) {
        if self.active_line.is_some()
            && (!editor.command_is_pending() || editor.command_needs_response())
            && !editor.edit_file_report_visible()
            && let Some(message) = editor.message()
            && self.messages.last().is_none_or(|last| last != message)
        {
            self.messages.push(message.into());
        }
    }
    pub fn poll(&mut self, editor: &mut Editor) -> Vec<Effect> {
        if self.complete {
            return Vec::new();
        }
        self.capture_message(editor);
        if editor.command_is_pending() {
            return Vec::new();
        }
        let mut effects = Vec::new();
        for _ in 0..64 {
            if let Some(line) = self.active_line.take() {
                for message in self.messages.drain(..) {
                    self.reports
                        .push(format!("{}:{line}: {message}", self.path.display()));
                }
            }
            match self.entries.pop_front() {
                Some(ConfigEntry::Diagnostic { line, message }) => {
                    self.reports.push(if line == 0 {
                        message
                    } else {
                        format!("{}:{line}: {message}", self.path.display())
                    });
                }
                Some(ConfigEntry::Command { line, text }) => {
                    self.active_line = Some(line);
                    let next = editor.execute_script_ex(&text);
                    let quit = next.contains(&Effect::Quit);
                    effects.extend(next);
                    self.capture_message(editor);
                    if quit {
                        self.complete = true;
                        return effects;
                    }
                    if editor.command_is_pending() {
                        return effects;
                    }
                }
                None => {
                    if let Some(path) = self.file.take() {
                        let buffer = editor
                            .window(editor.active_window_id())
                            .expect("active window")
                            .buffer_id();
                        let named = editor
                            .buffer_number(buffer)
                            .and_then(|number| editor.buffer_name_by_number(number))
                            .is_some();
                        let meta = if !named && editor.buffer().version() != 0 {
                            match std::fs::metadata(&path) {
                                Ok(meta) => Some(rv_core::FileMeta {
                                    modified: meta.modified().ok(),
                                    len: meta.len(),
                                }),
                                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                                Err(error) => {
                                    self.reports.push(format!("{}: {error}", path.display()));
                                    None
                                }
                            }
                        } else {
                            None
                        };
                        let next = editor.open_startup_file(path, meta);
                        if !next.is_empty() {
                            self.opening_file = true;
                            effects.extend(next);
                            return effects;
                        }
                    }
                    if self.opening_file && !self.reports.is_empty() {
                        if let Some(message) = editor.message() {
                            self.reports.push(message.into());
                        }
                        self.opening_file = false;
                    }
                    self.complete = true;
                    editor.show_output(std::mem::take(&mut self.reports));
                    effects.extend(self.release_input(editor));
                    return effects;
                }
            }
        }
        effects.push(Effect::ContinueInput);
        effects
    }
    fn release_input(&mut self, editor: &mut Editor) -> Vec<Effect> {
        let mut effects = Vec::new();
        while !editor.command_needs_response() {
            let Some(event) = self.held_input.pop_front() else {
                break;
            };
            effects.extend(editor.handle(event));
            if effects.contains(&Effect::Quit) {
                break;
            }
        }
        effects
    }
    pub fn handle(&mut self, editor: &mut Editor, event: Event) -> Vec<Effect> {
        if !self.complete {
            match event {
                Event::Interrupt
                | Event::TerminalKey(Key::Char('\x03'))
                | Event::Key(Key::Char('\x03')) => {
                    self.entries.clear();
                    if let Some(line) = self.active_line {
                        self.reports.push(format!(
                            "{}:{line}: 設定の実行を中断しました",
                            self.path.display()
                        ));
                    }
                }
                Event::TerminalKey(_) | Event::Key(_) if !editor.command_needs_response() => {
                    self.held_input.push_back(event);
                    return Vec::new();
                }
                _ => {}
            }
        }
        let mut effects = editor.handle(event);
        if effects.contains(&Effect::Quit) {
            self.complete = true;
            return effects;
        }
        effects.extend(self.poll(editor));
        if self.complete {
            effects.extend(self.release_input(editor));
        }
        effects
    }
}
