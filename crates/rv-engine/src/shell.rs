use crate::{Editor, Effect, RequestId};
pub(super) struct PendingShell {
    request: RequestId,
    shell: std::path::PathBuf,
}

/// Vim uses 122 as its reserved exec failure status on Unix.
pub fn shell_status_message(
    status: std::process::ExitStatus,
    shell: &std::path::Path,
) -> Option<String> {
    match status.code() {
        Some(0) => None,
        Some(122) => Some(format!("Cannot execute shell {}", shell.display())),
        Some(code) => Some(format!("shell returned {code}")),
        None => Some("Command terminated".into()),
    }
}

impl Editor {
    pub fn execute_shell(&mut self, command: &str) -> Result<Vec<Effect>, String> {
        self.execute_shell_os(std::ffi::OsStr::new(command))
    }
    pub fn execute_shell_os(&mut self, command: &std::ffi::OsStr) -> Result<Vec<Effect>, String> {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        if self.pending_shell.is_some()
            || self.pending_ex.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
        {
            return Err("前のコマンドの完了をお待ちください".into());
        }
        let mut expanded = Vec::new();
        let mut bytes = command.as_bytes().iter().copied().peekable();
        if command.is_empty() {
            expanded.extend_from_slice(
                self.last_shell_command
                    .as_ref()
                    .ok_or("前のシェルコマンドがありません")?
                    .as_bytes(),
            );
        }
        while let Some(byte) = bytes.next() {
            if byte == b'\\' && bytes.peek() == Some(&b'!') {
                bytes.next();
                expanded.push(b'!');
            } else if byte == b'!' {
                expanded.extend_from_slice(
                    self.last_shell_command
                        .as_ref()
                        .ok_or("前のシェルコマンドがありません")?
                        .as_bytes(),
                );
            } else {
                expanded.push(byte);
            }
        }
        let expanded = std::ffi::OsString::from_vec(expanded);
        self.last_shell_command = Some(expanded.clone());
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_shell = Some(PendingShell {
            request,
            shell: self.shell(),
        });
        let shellquote = match self.option("shellquote").expect("shellquote") {
            crate::OptionValue::Str(value) => value.clone(),
            _ => unreachable!("string option"),
        };
        Ok(vec![Effect::RunShell {
            request,
            command: expanded,
            shell: self.shell(),
            command_flag: self.shell_command_flag(),
            shellquote,
            xquote: self.shell_xquote(),
            xescape: self.shell_xescape(),
        }])
    }
    pub(super) fn finish_shell(
        &mut self,
        request: RequestId,
        result: Result<std::process::ExitStatus, rv_core::IoError>,
    ) -> Vec<Effect> {
        if self.pending_shell.as_ref().map(|pending| pending.request) != Some(request) {
            return Vec::new();
        }
        let pending = self.pending_shell.take().expect("matching shell request");
        self.message = match result {
            Ok(status) => shell_status_message(status, &pending.shell),
            Err(error) => Some(error.0),
        };
        let message = self.message.clone();
        let effects = self.drain_input();
        if self.message.is_none() {
            self.message = message;
        }
        effects
    }
}
