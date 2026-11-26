use crate::{Editor, Effect, Event, Key, TimerId};
use std::time::Duration;

impl Editor {
    pub fn insert_uses_escape_termcodes(&self) -> bool {
        self.option("esckeys") == Some(&crate::OptionValue::Bool(true))
    }

    pub fn insert_treats_escape_as_key(&self) -> bool {
        self.mode() == crate::Mode::Insert && !self.insert_uses_escape_termcodes()
    }

    /// Native vgetc temporarily hides Insert while a lone Escape remains undecided.
    pub fn insert_escape_preview_allowed(&self) -> bool {
        self.mode() == crate::Mode::Insert
            && self.insert_uses_escape_termcodes()
            && self.normal_frames.is_empty()
            && !self.macro_active
            && self.terminal_input_timeout().is_some()
    }
    pub fn insert_escape_preview(&self) -> bool {
        self.insert_escape_preview && self.insert_escape_preview_allowed()
    }
    pub fn set_insert_escape_preview(&mut self, visible: bool) {
        self.insert_escape_preview = visible && self.insert_escape_preview_allowed();
    }

    /// Install caller-owned terminal data without overwriting explicit codes.
    pub fn set_terminal_code_profile<'a>(
        &mut self,
        initial: impl IntoIterator<Item = ([u8; 2], &'a [u8])>,
        resets: impl IntoIterator<Item = ([u8; 2], &'a [u8])>,
    ) {
        let own = |(name, bytes): ([u8; 2], &[u8])| {
            let end = bytes
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(bytes.len());
            (name, bytes[..end].to_vec())
        };
        self.initial_terminal_codes = initial.into_iter().map(own).collect();
        self.reset_terminal_codes = resets.into_iter().map(own).collect();
    }
    pub fn reset_terminal_code(&mut self, name: [u8; 2]) -> Result<(), String> {
        let bytes = self
            .default_terminal_code(name)
            .ok_or("E522: Not found in termcap")?
            .to_vec();
        self.set_terminal_code(name, bytes);
        Ok(())
    }

    pub fn default_terminal_code(&self, name: [u8; 2]) -> Option<&[u8]> {
        self.reset_terminal_codes.get(&name).map(Vec::as_slice)
    }

    pub fn set_terminal_code(&mut self, name: [u8; 2], mut bytes: Vec<u8>) {
        if let Some(end) = bytes.iter().position(|byte| *byte == 0) {
            bytes.truncate(end);
        }
        self.terminal_codes.insert(name, bytes);
    }
    pub fn terminal_code(&self, name: [u8; 2]) -> Option<&[u8]> {
        self.terminal_codes
            .get(&name)
            .or_else(|| self.initial_terminal_codes.get(&name))
            .map(Vec::as_slice)
    }
    pub fn terminal_codes(&self) -> impl Iterator<Item = ([u8; 2], &[u8])> {
        self.terminal_codes
            .iter()
            .map(|(name, bytes)| (*name, bytes.as_slice()))
    }

    pub fn effective_terminal_codes(&self) -> impl Iterator<Item = ([u8; 2], &[u8])> {
        self.initial_terminal_codes
            .iter()
            .filter(|(name, _)| !self.terminal_codes.contains_key(*name))
            .chain(self.terminal_codes.iter())
            .map(|(name, bytes)| (*name, bytes.as_slice()))
    }

    pub fn terminal_input_timeout(&self) -> Option<Duration> {
        let enabled = ["timeout", "ttimeout"]
            .into_iter()
            .any(|name| matches!(self.option(name), Some(crate::OptionValue::Bool(true))));
        enabled.then_some(self.ttimeoutlen.unwrap_or(self.timeoutlen))
    }

    /// Allocate a deadline for the caller-owned raw termcode decoder.
    pub fn terminal_input_timer(&mut self) -> Option<Effect> {
        let after = self.terminal_input_timeout()?;
        self.next_timer = self.next_timer.checked_add(1).expect("timer ID overflow");
        Some(Effect::SetTimer {
            id: TimerId(self.next_timer),
            after,
        })
    }

    pub fn set_ttimeoutlen(&mut self, after: Duration) {
        self.set_option(
            "ttimeoutlen",
            crate::OptionValue::Int(i64::try_from(after.as_millis()).unwrap_or(i64::MAX)),
        )
        .expect("nonnegative timeout");
    }

    pub fn set_timeoutlen(&mut self, after: Duration) {
        self.set_option(
            "timeoutlen",
            crate::OptionValue::Int(i64::try_from(after.as_millis()).unwrap_or(i64::MAX)),
        )
        .expect("nonnegative timeout");
    }
    pub fn use_timeoutlen_for_terminal(&mut self) {
        self.set_option("ttimeoutlen", crate::OptionValue::Int(-1))
            .expect("timeout fallback");
    }

    pub(super) fn terminal_key(&mut self, key: Key) -> Vec<Effect> {
        if key == Key::Char('\x03') {
            self.pending_escape = None;
            return self.handle(Event::Key(key));
        }
        let mut effects = Vec::new();
        if self.pending_escape.take().is_some() {
            let alt = match key {
                Key::Char(c) => Some(c),
                Key::Enter => Some('\r'),
                Key::Backspace => Some('\u{7f}'),
                _ => None,
            };
            if let Some(c) = alt {
                return self.handle(Event::Key(Key::Alt(c)));
            }
            effects.extend(self.handle(Event::Key(Key::Escape)));
        }
        if key == Key::Escape {
            if self.insert_treats_escape_as_key() {
                effects.extend(self.handle(Event::Key(key)));
                return effects;
            }
            self.next_timer = self.next_timer.checked_add(1).expect("timer ID overflow");
            let id = TimerId(self.next_timer);
            self.pending_escape = Some(id);
            effects.push(Effect::SetTimer {
                id,
                after: self.ttimeoutlen.unwrap_or(self.timeoutlen),
            });
        } else {
            effects.extend(self.handle(Event::Key(key)));
        }
        effects
    }
}
