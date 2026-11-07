use crate::{Editor, Effect, RequestId};
impl Editor {
    pub fn execute_shell(&mut self, command: &str) -> Result<Vec<Effect>, String> {
        if self.pending_shell.is_some()
            || self.pending_ex.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
        {
            return Err("前のコマンドの完了をお待ちください".into());
        }
        let mut expanded = String::new();
        let mut chars = command.chars().peekable();
        if command.is_empty() {
            expanded = self
                .last_shell_command
                .clone()
                .ok_or("前のシェルコマンドがありません")?;
        }
        while let Some(ch) = chars.next() {
            if ch == '\\' && chars.peek() == Some(&'!') {
                chars.next();
                expanded.push('!');
            } else if ch == '!' {
                expanded.push_str(
                    self.last_shell_command
                        .as_deref()
                        .ok_or("前のシェルコマンドがありません")?,
                );
            } else {
                expanded.push(ch);
            }
        }
        self.last_shell_command = Some(expanded.clone());
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_shell = Some(request);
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
        if self.pending_shell != Some(request) {
            return Vec::new();
        }
        self.pending_shell = None;
        self.message = match result {
            Ok(status) if status.success() => None,
            Ok(status) => Some(format!("shell returned {status}")),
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
