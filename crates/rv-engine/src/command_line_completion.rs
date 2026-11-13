use crate::Editor;
use rv_core::ByteText;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandLineCompletion {
    Unavailable,
    Literal,
    Matches {
        start: usize,
        matches: Vec<ByteText>,
    },
}

pub(super) struct Cycle {
    start: usize,
    end: usize,
    original: ByteText,
    matches: Vec<ByteText>,
    index: usize,
}

impl Editor {
    pub(super) fn complete_command_line_tab(&mut self, backwards: bool) -> bool {
        let Some(command) = self.command_line.as_ref() else {
            return false;
        };
        let cursor = self
            .command_line_cursor
            .unwrap_or(command.len())
            .min(command.len());
        let mut cycle = if let Some(mut cycle) = self.command_completion.take() {
            let count = cycle.matches.len() + 1;
            cycle.index = if backwards {
                (cycle.index + count - 1) % count
            } else {
                (cycle.index + 1) % count
            };
            cycle
        } else {
            let Some(handler) = self.ex_handler.clone() else {
                return false;
            };
            let (start, matches) =
                match handler.complete_command_line(self, &command.as_str()[..cursor]) {
                    CommandLineCompletion::Unavailable => {
                        self.reprint_raw_command_line_echo();
                        return false;
                    }
                    CommandLineCompletion::Literal => (
                        cursor,
                        vec![if backwards { "<S-Tab>" } else { "\t" }.into()],
                    ),
                    CommandLineCompletion::Matches { start, matches } => (start, matches),
                };
            if matches.is_empty() || start > cursor || !command.as_str().is_char_boundary(start) {
                return true;
            }
            let index = if backwards { matches.len() - 1 } else { 0 };
            Cycle {
                start,
                end: cursor,
                original: command.slice(start..cursor),
                matches,
                index,
            }
        };
        let replacement = cycle.matches.get(cycle.index).unwrap_or(&cycle.original);
        if replacement.has_raw_bytes()
            || self
                .command_line
                .as_ref()
                .is_some_and(|command| command.has_raw_bytes())
        {
            self.prepare_raw_completion_echo();
        }
        let command = self.command_line.as_mut().expect("command completion");
        if cycle.end > command.len() || !command.as_str().is_char_boundary(cycle.end) {
            return true;
        }
        command.replace_range(cycle.start..cycle.end, replacement);
        cycle.end = cycle.start + replacement.len();
        self.command_line_cursor = Some(cycle.end);
        if cycle.matches.len() > 1 {
            self.command_completion = Some(cycle);
        }
        self.redraw_command_line_echo();
        self.sync_command_line_cursor();
        true
    }
}
