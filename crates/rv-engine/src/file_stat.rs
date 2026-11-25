use crate::{BufferId, Editor, Effect, Key, OptionValue, RequestId, WindowId};
use rv_core::{FileMeta, IoError};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
};

struct StatRequest {
    buffer: BufferId,
    path: PathBuf,
    baseline: Option<FileMeta>,
}

struct FileChange {
    request: StatRequest,
    observed: Option<FileMeta>,
}

#[derive(PartialEq, Eq)]
struct ObservedFile {
    path: PathBuf,
    baseline: Option<FileMeta>,
    observed: Option<FileMeta>,
}

#[derive(Default)]
pub(super) struct FileStatus {
    requests: HashMap<RequestId, StatRequest>,
    seen: HashMap<BufferId, ObservedFile>,
    changes: VecDeque<FileChange>,
    prompt: Option<FilePrompt>,
    reload: Option<(RequestId, usize, WindowId)>,
}

struct FilePrompt {
    request: StatRequest,
    warning: String,
}

impl Editor {
    pub(super) fn request_file_stats(&mut self) -> Vec<Effect> {
        self.file_status.requests.clear();
        let mut seen = HashSet::new();
        let mut effects = Vec::new();
        for window in self.windows.values() {
            let buffer = window.buffer;
            if !seen.insert(buffer) {
                continue;
            }
            let Some(file) = self.files.get(&buffer) else {
                continue;
            };
            self.next_request = self
                .next_request
                .checked_add(1)
                .expect("request ID overflow");
            let request = RequestId(self.next_request);
            self.file_status.requests.insert(
                request,
                StatRequest {
                    buffer,
                    path: file.path.clone(),
                    baseline: file.meta.clone(),
                },
            );
            effects.push(Effect::StatFile {
                request,
                path: file.path.clone(),
            });
        }
        effects
    }

    fn stat_still_current(&self, request: &StatRequest) -> bool {
        self.files
            .get(&request.buffer)
            .is_some_and(|file| file.path == request.path && file.meta == request.baseline)
            && self
                .windows
                .values()
                .any(|window| window.buffer == request.buffer)
    }

    pub(super) fn finish_file_stat(
        &mut self,
        id: RequestId,
        result: Result<Option<FileMeta>, IoError>,
    ) {
        let Some(request) = self.file_status.requests.remove(&id) else {
            return;
        };
        if !self.stat_still_current(&request) {
            return;
        }
        let Ok(observed) = result else {
            return;
        };
        if observed == request.baseline {
            self.file_status.seen.remove(&request.buffer);
            return;
        }
        let state = ObservedFile {
            path: request.path.clone(),
            baseline: request.baseline.clone(),
            observed: observed.clone(),
        };
        if self.file_status.seen.get(&request.buffer) == Some(&state) {
            return;
        }
        self.file_status.seen.insert(request.buffer, state);
        self.file_status
            .changes
            .push_back(FileChange { request, observed });
    }

    pub(super) fn present_file_change(&mut self) -> Vec<Effect> {
        if self.file_change_active() || self.command_is_pending() {
            return Vec::new();
        }
        while let Some(change) = self.file_status.changes.pop_front() {
            let request = change.request;
            if !self.stat_still_current(&request) {
                continue;
            }
            let name = self.file_report_name(&request.path);
            if change.observed.is_none() {
                self.report_message(format!("E211: File \"{name}\" no longer available"));
                return Vec::new();
            }
            let modified = self.buffer_is_modified(request.buffer);
            if !modified
                && self
                    .buffer_options
                    .get(&request.buffer)
                    .and_then(|options| options.get("autoread"))
                    == Some(&OptionValue::Bool(true))
            {
                return self.reload_reported_file(request);
            }
            let warning = if request.baseline.is_none() {
                format!("W13: Warning: File \"{name}\" has been created after editing started")
            } else if modified {
                format!(
                    "W12: Warning: File \"{name}\" has changed and the buffer was changed in Vim as well"
                )
            } else {
                format!("W11: Warning: File \"{name}\" has changed since editing started")
            };
            self.report_message(warning.clone());
            self.file_status.prompt = Some(FilePrompt { request, warning });
            return Vec::new();
        }
        Vec::new()
    }

    pub fn file_change_warning(&self) -> Option<&str> {
        self.file_status
            .prompt
            .as_ref()
            .map(|prompt| prompt.warning.as_str())
    }

    pub(super) fn file_change_active(&self) -> bool {
        self.file_status.prompt.is_some()
    }

    pub(super) fn answer_file_change(&mut self, key: Key) -> Option<Vec<Effect>> {
        self.file_status.prompt.as_ref()?;
        let reload = matches!(key, Key::Char('l' | 'L'));
        if !reload
            && !matches!(
                key,
                Key::Char('o' | 'O' | ' ' | '\x03') | Key::Escape | Key::Enter
            )
        {
            return Some(Vec::new());
        }
        let prompt = self.file_status.prompt.take().expect("file change prompt");
        self.clear_message();
        if reload && self.stat_still_current(&prompt.request) {
            return Some(self.reload_reported_file(prompt.request));
        }
        Some(Vec::new())
    }

    fn reload_reported_file(&mut self, request: StatRequest) -> Vec<Effect> {
        let window = if self.windows[self.active_window].buffer == request.buffer {
            self.active_window
        } else if let Some((window, _)) = self
            .windows
            .iter()
            .find(|(_, pane)| pane.buffer == request.buffer)
        {
            window
        } else {
            return Vec::new();
        };
        let tab = self
            .tabs
            .iter()
            .position(|tab| tab.layout.contains(window))
            .expect("window tab");
        let previous = (self.active_tab, self.active_window);
        (self.active_tab, self.active_window) = (tab, window);
        let effects = self.start_load(request.path, true, None);
        (self.active_tab, self.active_window) = previous;
        self.file_status.reload = Some((RequestId(self.next_request), tab, window));
        effects
    }

    pub(super) fn file_stat_reload_view(&self, request: RequestId) -> Option<(usize, WindowId)> {
        self.file_status
            .reload
            .and_then(|(expected, tab, window)| (request == expected).then_some((tab, window)))
    }

    pub(super) fn finish_file_stat_reload(&mut self, request: RequestId) {
        if self.file_stat_reload_view(request).is_some() {
            self.file_status.reload = None;
        }
    }
}
