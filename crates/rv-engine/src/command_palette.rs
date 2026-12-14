use crate::{Editor, Effect, Key, SyntaxColors};

#[derive(Clone, Debug)]
pub struct PaletteEntry {
    pub command: String,
    pub label: &'static str,
    pub run: bool,
}

impl PaletteEntry {
    fn new(name: &str) -> Self {
        let (label, run) = match name {
            "write" => ("Save file", true),
            "Explorer" => ("Toggle file tree", true),
            "edit" => ("Open file", false),
            "enew" => ("New buffer", true),
            "quit" => ("Close window", true),
            "wq" => ("Save and quit", true),
            "undo" => ("Undo change", true),
            "split" => ("Split horizontally", true),
            "vsplit" => ("Split vertically", true),
            "tabnew" => ("New tab", true),
            "tabnext" => ("Next tab", true),
            "tabprevious" => ("Previous tab", true),
            "buffers" => ("List buffers", true),
            "buffer" => ("Switch buffer", false),
            "bnext" => ("Next buffer", true),
            "bprevious" => ("Previous buffer", true),
            "nohlsearch" => ("Clear search highlights", true),
            "substitute" => ("Find and replace", false),
            "set" => ("Change options", false),
            "colorscheme" => ("Choose color theme", false),
            "lspdefinition" => ("Go to definition", true),
            "lsphover" => ("Show documentation", true),
            "lspreferences" => ("Find references", true),
            "lspdiagnostics" => ("Show diagnostics", true),
            "cnext" => ("Next quickfix item", true),
            "cprevious" => ("Previous quickfix item", true),
            _ => ("", false),
        };
        Self {
            command: name.into(),
            label,
            run,
        }
    }

    fn score(&self, query: &str) -> Option<(u8, usize)> {
        let name = self.command.to_ascii_lowercase();
        let label = self.label.to_ascii_lowercase();
        if name == query || name.strip_prefix("colorscheme ") == Some(query) {
            return Some((0, 0));
        }
        for (rank, field) in [&name, &label].into_iter().enumerate() {
            if field.starts_with(query) {
                return Some((1, rank));
            }
        }
        let text = format!("{label} {name}");
        if let Some(start) = text.find(query) {
            return Some((2, start));
        }
        let mut rest = text.as_str();
        let mut gaps = 0;
        for ch in query.chars().filter(|c| *c != ' ') {
            let i = rest.find(ch)?;
            gaps += i;
            rest = &rest[i + ch.len_utf8()..];
        }
        Some((3, gaps))
    }
}

#[derive(Clone, Debug)]
pub struct CommandPalette {
    entries: Vec<PaletteEntry>,
    matches: Vec<usize>,
    query: String,
    selected: usize,
}

impl CommandPalette {
    pub fn query(&self) -> &str {
        &self.query
    }
    pub fn selected(&self) -> usize {
        self.selected
    }
    pub fn items(&self) -> impl ExactSizeIterator<Item = &PaletteEntry> {
        self.matches.iter().map(|&i| &self.entries[i])
    }

    pub(super) fn append(&mut self, text: &str) {
        self.query.extend(text.chars().filter(|c| !c.is_control()));
        self.filter();
    }

    fn filter(&mut self) {
        let typed = self.query.trim().trim_start_matches(':');
        let query = typed.to_ascii_lowercase();
        self.selected = 0;
        if query.is_empty() {
            self.matches = (0..self.entries.len()).collect();
            return;
        }
        let mut scores: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| Some((entry.command != typed, entry.score(&query)?, i)))
            .collect();
        scores.sort_unstable();
        self.matches = scores.into_iter().map(|(_, _, i)| i).collect();
    }
}

impl Editor {
    pub fn command_palette(&self) -> Option<&CommandPalette> {
        self.command_palette.as_ref()
    }

    pub fn open_command_palette(&mut self, names: impl Iterator<Item = &'static str>) {
        let mut entries: Vec<_> = names
            .filter(|&name| name != "palette")
            .map(PaletteEntry::new)
            .collect();
        entries.sort_by_key(|entry| entry.label.is_empty());
        entries.extend(SyntaxColors::schemes().map(|name| PaletteEntry {
            command: format!("colorscheme {name}"),
            label: "Theme",
            run: true,
        }));
        self.command_palette = Some(CommandPalette {
            matches: (0..entries.len()).collect(),
            entries,
            query: String::new(),
            selected: 0,
        });
    }

    pub(super) fn palette_key(&mut self, key: Key) -> Vec<Effect> {
        let menu = self.command_palette.as_mut().unwrap();
        let count = menu.matches.len();
        match key {
            Key::Escape | Key::Char('\x03') => self.command_palette = None,
            Key::Up | Key::Char('\x10') if count > 0 => {
                menu.selected = (menu.selected + count - 1) % count;
            }
            Key::Down | Key::Char('\x0e') if count > 0 => {
                menu.selected = (menu.selected + 1) % count;
            }
            Key::Backspace | Key::Char('\x08') => {
                menu.query.pop();
                menu.filter();
            }
            Key::Char('\x15') => {
                menu.query.clear();
                menu.filter();
            }
            Key::Enter | Key::Char('\n' | '\t') if count > 0 => {
                let entry = &menu.entries[menu.matches[menu.selected]];
                let run = entry.run && key != Key::Char('\t');
                let mut command = entry.command.clone();
                self.command_palette = None;
                if !run && !matches!(command.as_str(), "substitute" | "!") {
                    command.push(' ');
                }
                self.start_ex_prompt(&command);
                if run {
                    return self.consume_key(Key::Enter);
                }
            }
            Key::Char(c) if !c.is_control() => {
                menu.query.push(c);
                menu.filter();
            }
            _ => {}
        }
        Vec::new()
    }
}
