use crate::{Editor, Effect, FileCommand, Key, RequestId, SplitDirection};
use std::path::{Path, PathBuf};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    pub path: PathBuf,
    pub depth: usize,
    pub directory: bool,
    pub expanded: bool,
    pub status: Option<char>,
}

struct Row {
    index: usize,
    parent: Option<usize>,
    has_sibling: bool,
}

struct Filter {
    query: String,
    previous: usize,
    first: usize,
}

#[derive(Default)]
pub struct FileTree {
    pub root: PathBuf,
    pub entries: Vec<TreeEntry>,
    pub selected: usize,
    pub focused: bool,
    pub pending: Option<RequestId>,
    pub error: Option<String>,
    pub hide_dotfiles: bool,
    pub help: Option<usize>,
    open: bool,
    width: Option<u16>,
    rows: Vec<Row>,
    window_prefix: Option<Key>,
    first: usize,
    filter: Option<Filter>,
    reveal: Option<PathBuf>,
}

impl FileTree {
    pub const HELP: &[(&str, &str)] = &[
        ("Enter", "Open/fold"),
        ("h l", "Fold/open"),
        ("s v", "Split H/V"),
        ("t", "New tab"),
        ("/", "Filter"),
        ("f", "Reveal %"),
        (".", "Dotfiles"),
        ("C", "Fold all"),
        ("+ -", "Resize"),
        ("r", "Refresh"),
        ("g G", "Top/end"),
        ("^U ^D", "Half page"),
        ("^X →", "Editor"),
        ("^X ←", "To tree"),
        ("Tab", "Editor"),
        ("^W h", "To tree"),
        ("q", "Close"),
    ];

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn entry(&self, row: usize) -> Option<&TreeEntry> {
        self.rows.get(row).map(|r| &self.entries[r.index])
    }

    pub fn branches(&self, row: usize) -> impl Iterator<Item = bool> + '_ {
        std::iter::successors(self.rows.get(row), |r| r.parent.map(|i| &self.rows[i]))
            .take_while(|r| r.parent.is_some())
            .map(|r| r.has_sibling)
    }

    pub fn query(&self) -> Option<&str> {
        self.filter.as_ref().map(|filter| filter.query.as_str())
    }

    pub fn first_visible(&self, height: usize) -> usize {
        self.first
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(height))
            .min(self.len().saturating_sub(height))
    }

    fn select(&mut self, row: usize, height: usize) {
        self.selected = row.min(self.len().saturating_sub(1));
        self.first = self.first_visible(height);
    }

    fn update_rows(&mut self, target: Option<&Path>, height: usize) {
        let query = self.query().unwrap_or_default().to_lowercase();
        self.rows.clear();
        let mut selected = None;
        let mut ancestors: Vec<usize> = Vec::new();
        for (i, entry) in self.entries.iter().enumerate() {
            let path = entry.path.strip_prefix(&self.root).unwrap();
            if self.hide_dotfiles
                && path
                    .iter()
                    .any(|name| name.as_encoded_bytes().starts_with(b"."))
            {
                continue;
            }
            if !query.is_empty() && !path.to_string_lossy().to_lowercase().contains(&query) {
                continue;
            }
            if target == Some(entry.path.as_path()) {
                selected = Some(self.rows.len());
            }
            let depth = if self.filter.is_some() {
                0
            } else {
                entry.depth
            };
            if let Some(&sibling) = ancestors.get(depth) {
                self.rows[sibling].has_sibling = true;
            }
            ancestors.truncate(depth);
            self.rows.push(Row {
                index: i,
                parent: ancestors.last().copied(),
                has_sibling: false,
            });
            ancestors.push(self.rows.len() - 1);
        }
        self.select(selected.unwrap_or(self.selected), height);
    }

    fn edit_query(&mut self, key: Key, height: usize) {
        let query = &mut self.filter.as_mut().unwrap().query;
        match key {
            Key::Backspace | Key::Char('\x08') => {
                if let Some((i, _)) = query.grapheme_indices(true).next_back() {
                    query.truncate(i);
                }
            }
            Key::Char('\x15') => query.clear(),
            Key::Char(c) if !c.is_control() => query.push(c),
            _ => return,
        }
        self.selected = 0;
        self.update_rows(None, height);
    }

    fn end_filter(&mut self, accept: bool, height: usize) {
        if let Some(filter) = self.filter.take() {
            let path = self.entry(self.selected).map(|e| e.path.clone());
            self.selected = filter.previous;
            self.first = filter.first;
            self.update_rows(if accept { path.as_deref() } else { None }, height);
        }
    }
}

impl Editor {
    pub fn file_tree(&self) -> Option<&FileTree> {
        self.file_tree.as_ref().filter(|t| t.open)
    }

    pub fn file_tree_width(&self) -> u16 {
        if let Some(tree) = self.file_tree()
            && self.cols >= 40
            && self.rows >= 5
        {
            tree.width
                .unwrap_or_else(|| (self.cols / 3).clamp(18, 40))
                .min(self.cols - 22)
        } else {
            0
        }
    }

    pub fn file_tree_height(&self) -> usize {
        usize::from(
            self.rows
                .saturating_sub(self.tab_line_rows() + 3 + u16::from(self.rows >= 10)),
        )
    }

    pub(super) fn tree_focused(&self) -> bool {
        self.file_tree().is_some_and(|tree| tree.focused)
    }

    pub(super) fn focus_tree(&mut self, focused: bool) {
        let height = self.file_tree_height();
        if let Some(tree) = &mut self.file_tree {
            tree.focused = focused;
            if !focused {
                tree.help = None;
                tree.window_prefix = None;
                tree.end_filter(false, height);
            }
        }
    }

    pub fn toggle_file_tree(&mut self) -> Vec<Effect> {
        self.request_terminal_redraw();
        if self.file_tree().is_some() {
            self.focus_tree(false);
            let tree = self.file_tree.as_mut().unwrap();
            tree.open = false;
            tree.pending = None;
            tree.reveal = None;
            return Vec::new();
        }
        if self.cols < 40 || self.rows < 5 {
            self.report_message("Explorer needs at least 40 columns and 5 rows".into());
            return Vec::new();
        }
        let Some(root) = self.working_directory.clone() else {
            self.report_message("Explorer: no working directory".into());
            return Vec::new();
        };
        let tree = self.file_tree.get_or_insert_with(|| FileTree {
            root,
            ..Default::default()
        });
        tree.open = true;
        tree.focused = true;
        self.refresh_file_tree(None)
    }

    fn refresh_file_tree(&mut self, toggle: Option<usize>) -> Vec<Effect> {
        let tree = self.file_tree.as_mut().unwrap();
        let mut expanded: Vec<_> = tree
            .entries
            .iter()
            .enumerate()
            .filter(|(i, e)| e.expanded != (toggle == Some(*i)))
            .map(|(_, e)| e.path.clone())
            .collect();
        if let Some(path) = &tree.reveal {
            expanded.extend(
                path.ancestors()
                    .skip(1)
                    .take_while(|p| *p != tree.root)
                    .map(Path::to_owned),
            );
        }
        self.request_tree_entries(expanded)
    }

    fn request_tree_entries(&mut self, expanded: Vec<PathBuf>) -> Vec<Effect> {
        let tree = self.file_tree.as_mut().unwrap();
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        tree.pending = Some(request);
        tree.error = None;
        vec![Effect::ReadFileTree {
            request,
            root: tree.root.clone(),
            expanded,
        }]
    }

    pub(super) fn finish_file_tree(
        &mut self,
        request: RequestId,
        result: Result<Vec<TreeEntry>, String>,
    ) {
        let height = self.file_tree_height();
        let Some(tree) = self
            .file_tree
            .as_mut()
            .filter(|t| t.pending == Some(request))
        else {
            return;
        };
        tree.pending = None;
        let reveal = tree.reveal.take();
        match result {
            Ok(entries) => {
                let target = reveal
                    .as_ref()
                    .or_else(|| tree.entry(tree.selected).map(|e| &e.path))
                    .cloned();
                tree.entries = entries;
                tree.update_rows(target.as_deref(), height);
                if let Some(path) = reveal
                    && tree.entry(tree.selected).is_none_or(|e| e.path != path)
                {
                    tree.error = Some("File not found".into());
                }
            }
            Err(error) => tree.error = Some(error),
        }
    }

    pub(super) fn tree_paste(&mut self, text: &str) {
        let height = self.file_tree_height();
        let tree = self.file_tree.as_mut().unwrap();
        if let Some(filter) = &mut tree.filter {
            filter
                .query
                .extend(text.chars().filter(|c| !c.is_control()));
            tree.selected = 0;
            tree.update_rows(None, height);
        }
    }

    pub(super) fn file_tree_key(&mut self, key: Key) -> Vec<Effect> {
        let height = self.file_tree_height();
        let width = self.file_tree_width();
        let tree = self.file_tree.as_mut().unwrap();
        if let Some(prefix) = tree.window_prefix.take() {
            if key == Key::Right
                || (prefix == Key::Char('\x17')
                    && matches!(key, Key::Char('l' | '\x0c' | 'w' | '\x17')))
            {
                self.focus_tree(false);
            }
            return Vec::new();
        }
        if key == Key::Char('\x18') {
            tree.window_prefix = Some(key);
            return Vec::new();
        }
        if let Some(first) = tree.help {
            tree.help = match key {
                Key::Down | Key::Char('j') => {
                    Some((first + 1).min(FileTree::HELP.len().saturating_sub(height)))
                }
                Key::Up | Key::Char('k') => Some(first.saturating_sub(1)),
                _ => None,
            };
            return Vec::new();
        }
        tree.error = None;
        let filtering = tree.filter.is_some();
        let row = tree.selected;
        let last = tree.len().saturating_sub(1);
        match key {
            Key::Escape | Key::Char('\x03') if filtering => tree.end_filter(false, height),
            Key::Escape | Key::Char('\x03' | '\t') => self.focus_tree(false),
            Key::Up | Key::Char('\x10') => tree.select(row.saturating_sub(1), height),
            Key::Down | Key::Char('\x0e') => tree.select(row + 1, height),
            Key::Char('\x04') => tree.select(row + height.div_ceil(2), height),
            Key::Char('\x15') if !filtering => {
                tree.select(row.saturating_sub(height.div_ceil(2)), height)
            }
            key if key == Key::from_terminal_code(*b"kN", 0) => tree.select(row + height, height),
            key if key == Key::from_terminal_code(*b"kP", 0) => {
                tree.select(row.saturating_sub(height), height)
            }
            Key::Enter | Key::Char('\n') if filtering => {
                let Some(entry) = tree.entry(row) else {
                    return Vec::new();
                };
                let directory = entry.directory;
                tree.end_filter(true, height);
                if !directory {
                    return self.open_tree_file(Key::Enter);
                }
            }
            _ if filtering => tree.edit_query(key, height),
            Key::Char('q' | '\x02') => return self.toggle_file_tree(),
            Key::Char('?') => tree.help = Some(0),
            Key::Char('\x17') => tree.window_prefix = Some(key),
            Key::Char('k') => tree.select(row.saturating_sub(1), height),
            Key::Char('j') => tree.select(row + 1, height),
            Key::Char('g') => tree.select(0, height),
            Key::Char('G') => tree.select(last, height),
            Key::Char('+' | '=') => tree.width = Some(width.saturating_add(4).min(self.cols - 22)),
            Key::Char('-') => tree.width = Some(width.saturating_sub(4).max(16)),
            _ if tree.pending.is_some() => {}
            Key::Char('/') => {
                tree.filter = Some(Filter {
                    query: String::new(),
                    previous: row,
                    first: tree.first,
                })
            }
            Key::Char('.') => {
                let path = tree.entry(row).map(|e| e.path.clone());
                tree.hide_dotfiles = !tree.hide_dotfiles;
                tree.update_rows(path.as_deref(), height);
            }
            Key::Char('f') => return self.reveal_tree_file(),
            Key::Char('C') => {
                if let Some(parent) = (0..tree.len())
                    .take(row + 1)
                    .rfind(|&i| tree.entry(i).unwrap().depth == 0)
                {
                    tree.select(parent, height);
                }
                return self.request_tree_entries(Vec::new());
            }
            Key::Char('r') => return self.refresh_file_tree(None),
            Key::Left | Key::Char('h') => {
                if let Some(entry) = tree.entry(row) {
                    if entry.expanded {
                        let index = tree.rows[row].index;
                        return self.refresh_file_tree(Some(index));
                    }
                    if let Some(parent) = tree.rows[row].parent {
                        tree.select(parent, height);
                    }
                }
            }
            Key::Enter | Key::Right | Key::Char('l' | 'o' | '\n' | 's' | 'v' | 't') => {
                let Some(entry) = tree.entry(row) else {
                    return Vec::new();
                };
                if !entry.directory {
                    return self.open_tree_file(key);
                }
                if entry.expanded && matches!(key, Key::Right | Key::Char('l')) {
                    if tree
                        .entry(row + 1)
                        .is_some_and(|next| next.depth > entry.depth)
                    {
                        tree.select(row + 1, height);
                    }
                } else {
                    let index = tree.rows[row].index;
                    return self.refresh_file_tree(Some(index));
                }
            }
            _ => {}
        }
        Vec::new()
    }

    fn reveal_tree_file(&mut self) -> Vec<Effect> {
        let current = self.ex_filename('%').map(Path::to_owned);
        let tree = self.file_tree.as_mut().unwrap();
        let Some(path) = current
            .map(|p| tree.root.join(p))
            .filter(|p| p.starts_with(&tree.root))
        else {
            tree.error = Some("No file in this tree".into());
            return Vec::new();
        };
        if path
            .strip_prefix(&tree.root)
            .unwrap()
            .iter()
            .any(|name| name.as_encoded_bytes().starts_with(b"."))
        {
            tree.hide_dotfiles = false;
        }
        tree.reveal = Some(path);
        self.refresh_file_tree(None)
    }

    fn open_tree_file(&mut self, key: Key) -> Vec<Effect> {
        let tree = self.file_tree.as_mut().unwrap();
        let path = tree.entry(tree.selected).unwrap().path.clone();
        let command = match key {
            Key::Char('t') => FileCommand::TabNew {
                position: None,
                path: Some(path),
            },
            Key::Char('s' | 'v') => FileCommand::Split {
                direction: if key == Key::Char('v') {
                    SplitDirection::Vertical
                } else {
                    SplitDirection::Horizontal
                },
                size: None,
                path: Some(path),
            },
            _ if self.is_known_buffer_path(&path, true) => {
                self.focus_tree(false);
                return Vec::new();
            }
            _ => FileCommand::Edit {
                path: Some(path),
                force: false,
            },
        };
        self.focus_tree(false);
        self.execute_file_command(command).unwrap_or_else(|error| {
            self.report_message(error);
            Vec::new()
        })
    }
}
