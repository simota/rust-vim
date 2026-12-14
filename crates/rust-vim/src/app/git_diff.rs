use rv_tui::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, Terminal, TerminalEvent};
use rv_view::GitDiff;
use std::{io, path::PathBuf, process::Command};

fn snapshot(paths: &[PathBuf]) -> io::Result<String> {
    let output = Command::new("git")
        .args([
            "-c",
            "core.quotePath=false",
            "--no-pager",
            "diff",
            "--no-color",
            "--no-prefix",
            "--no-ext-diff",
            "--no-textconv",
            "--",
        ])
        .args(paths)
        .output()
        .map_err(|err| io::Error::new(err.kind(), format!("git diff: {err}")))?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git diff ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

struct FileMenu {
    matches: Vec<usize>,
    selected: usize,
    query: Option<String>,
}

impl FileMenu {
    fn open(view: &GitDiff, top: usize, filter: bool) -> Option<Self> {
        let matches = view.matching_files("");
        (!matches.is_empty()).then(|| Self {
            matches,
            selected: view.file_index(top),
            query: filter.then(String::new),
        })
    }

    fn handle(&mut self, key: KeyEvent, view: &GitDiff, top: &mut usize) -> bool {
        let last = self.matches.len().saturating_sub(1);
        match key.code {
            KeyCode::Esc => return true,
            KeyCode::Enter => {
                if let Some(&i) = self.matches.get(self.selected) {
                    *top = view.file_row(i).unwrap();
                    return true;
                }
            }
            KeyCode::Down => self.selected = (self.selected + 1).min(last),
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            code if self.query.is_some() => {
                let filter = self.query.as_mut().unwrap();
                match code {
                    KeyCode::Char(c) if !c.is_control() => filter.push(c),
                    KeyCode::Backspace => {
                        filter.pop();
                    }
                    _ => return false,
                }
                self.matches = view.matching_files(filter);
                self.selected = 0;
            }
            KeyCode::Char('q' | 'f') => return true,
            KeyCode::Char('/') => self.query = Some(String::new()),
            KeyCode::Char('j') => self.selected = (self.selected + 1).min(last),
            KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            KeyCode::Char('g') | KeyCode::Home => self.selected = 0,
            KeyCode::Char('G') | KeyCode::End => self.selected = last,
            _ => {}
        }
        false
    }
}

pub(super) fn run(paths: &[PathBuf], editor: &mut rv_engine::Editor) -> io::Result<()> {
    let patch = snapshot(paths)?;
    let _terminal = Terminal::enter()?;
    let (mut cols, mut rows) = rv_tui::size()?;
    cols = rv_tui::narrow_physical_columns(cols).unwrap_or(cols);
    let mut split = None;
    let mut view = GitDiff::layout(&patch, cols, split);
    let mut previous = None;
    let mut top = 0usize;
    let mut menu: Option<FileMenu> = None;
    loop {
        let page = usize::from(rows.saturating_sub(1).max(1));
        let last = view.row_count().saturating_sub(page);
        top = top.min(view.row_count() - 1);
        let frame = if let Some(list) = &menu {
            view.render_files(rows, &list.matches, list.selected, list.query.as_deref())
        } else {
            view.render(top, rows)
        };
        rv_tui::draw_with_terminal_output(
            &mut io::stdout().lock(),
            previous.as_ref(),
            &frame,
            rv_tui::TerminalOutput {
                syntax_colors: Some(editor.syntax_colors()),
                ..Default::default()
            },
        )?;
        previous = Some(frame);
        match rv_tui::read()? {
            TerminalEvent::Resize(width, height) => {
                let line = view.source_line(top);
                if width != cols {
                    cols = width;
                    view = GitDiff::layout(&patch, cols, split);
                    top = view.first_row(line);
                }
                rows = height;
                previous = None;
            }
            TerminalEvent::Key(key) if key.kind == KeyEventKind::Release => {}
            TerminalEvent::Key(key)
                if key.code == KeyCode::Char('c')
                    && key.modifiers.contains(KeyModifiers::CONTROL) =>
            {
                break;
            }
            TerminalEvent::Key(key) => {
                if let Some(list) = &mut menu {
                    if list.handle(key, &view, &mut top) {
                        menu = None;
                    }
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('f' | '/') => {
                        menu = FileMenu::open(&view, top, key.code == KeyCode::Char('/'))
                    }
                    KeyCode::Char(']') => {
                        top = view.file_row(view.file_index(top) + 1).unwrap_or(top)
                    }
                    KeyCode::Char('[') => {
                        top = view
                            .file_row(view.file_index(top).saturating_sub(1))
                            .unwrap_or(top)
                    }
                    KeyCode::Char('t') => {
                        editor
                            .set_colorscheme(editor.syntax_colors().next_scheme())
                            .expect("built-in scheme");
                        previous = None;
                    }
                    KeyCode::Char('s') if cols >= 64 => {
                        let line = view.source_line(top);
                        split = Some(!view.is_split());
                        view = GitDiff::layout(&patch, cols, split);
                        top = view.first_row(line);
                    }
                    KeyCode::Char('n') => top = view.next_hunk(top),
                    KeyCode::Char('p') => top = view.previous_hunk(top),
                    KeyCode::Char('j') | KeyCode::Down => top = (top + 1).min(last.max(top)),
                    KeyCode::Char('k') | KeyCode::Up => top = top.saturating_sub(1),
                    KeyCode::Char(' ') | KeyCode::PageDown => top = (top + page).min(last.max(top)),
                    KeyCode::PageUp => top = top.saturating_sub(page),
                    KeyCode::Char('g') | KeyCode::Home => top = 0,
                    KeyCode::Char('G') | KeyCode::End => top = last,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_only_moves_the_diff_on_confirmation() {
        let view = GitDiff::new("diff --git a a\n@@ -1 +1 @@\n-a\n+b\ndiff --git b b", 80);
        let mut top = 2;
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        let mut menu = FileMenu::open(&view, top, false).unwrap();
        assert!(!menu.handle(key(KeyCode::Char('j')), &view, &mut top));
        assert!(menu.handle(key(KeyCode::Esc), &view, &mut top));
        assert_eq!(top, 2);
        let mut menu = FileMenu::open(&view, top, true).unwrap();
        for code in [
            KeyCode::Char('x'),
            KeyCode::Enter,
            KeyCode::Backspace,
            KeyCode::Char('b'),
        ] {
            assert!(!menu.handle(key(code), &view, &mut top));
        }
        assert!(menu.handle(key(KeyCode::Enter), &view, &mut top));
        assert_eq!(top, 4);
        assert!(FileMenu::open(&GitDiff::new("", 80), 0, false).is_none());
    }
}
