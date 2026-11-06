use crate::{Editor, Effect, Event, Key, TimerId};
use std::time::Duration;

impl Editor {
    pub fn set_ttimeoutlen(&mut self, after: Duration) {
        self.ttimeoutlen = Some(after);
    }

    pub fn set_timeoutlen(&mut self, after: Duration) {
        self.timeoutlen = after;
    }
    pub fn use_timeoutlen_for_terminal(&mut self) {
        self.ttimeoutlen = None;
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
