use rv_engine::TreeEntry;
use std::{
    collections::{HashMap, HashSet},
    ffi::OsStr,
    fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Default)]
struct Changes {
    status: HashMap<PathBuf, char>,
    untracked_dirs: HashSet<PathBuf>,
}

fn git_status(root: &Path) -> Changes {
    let git = |args: &[&str]| {
        Command::new("git")
            .current_dir(root)
            .arg("--no-optional-locks")
            .args(args)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| output.stdout)
    };
    let mut changes = Changes::default();
    let Some(prefix) = git(&["rev-parse", "--show-prefix"]) else {
        return changes;
    };
    let prefix = prefix.strip_suffix(b"\n").unwrap_or(&prefix);
    let Some(output) = git(&[
        "status",
        "--porcelain=v1",
        "-z",
        "--no-renames",
        "--untracked-files=normal",
        "--",
        ".",
    ]) else {
        return changes;
    };
    for record in output.split(|&b| b == 0) {
        let [x, y, b' ', name @ ..] = record else {
            continue;
        };
        let Some(name) = name.strip_prefix(prefix) else {
            continue;
        };
        let status = if *y == b' ' { *x } else { *y };
        let path = Path::new(OsStr::from_bytes(name));
        if status == b'?' && name.ends_with(b"/") {
            changes.untracked_dirs.insert(root.join(path));
        }
        for ancestor in path.ancestors().take_while(|p| !p.as_os_str().is_empty()) {
            changes
                .status
                .entry(root.join(ancestor))
                .and_modify(|old| {
                    if *old != char::from(status) {
                        *old = 'M'
                    }
                })
                .or_insert(char::from(status));
        }
    }
    changes
}

fn children(
    parent: &Path,
    depth: usize,
    expanded: &HashSet<PathBuf>,
    changes: &Changes,
) -> io::Result<Vec<TreeEntry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(parent)? {
        let item = item?;
        if item.file_name() == ".git" {
            continue;
        }
        let kind = item.file_type()?;
        let path = item.path();
        if !(kind.is_dir() || kind.is_file() || kind.is_symlink() && path.is_file()) {
            continue;
        }
        let status = changes.status.get(&path).copied().or_else(|| {
            path.ancestors()
                .skip(1)
                .any(|p| changes.untracked_dirs.contains(p))
                .then_some('?')
        });
        entries.push(TreeEntry {
            directory: kind.is_dir(),
            expanded: kind.is_dir() && expanded.contains(&path),
            status,
            path,
            depth,
        });
    }
    entries.sort_unstable_by(|a, b| {
        b.directory
            .cmp(&a.directory)
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(entries)
}

pub(super) fn read(root: &Path, expanded: Vec<PathBuf>) -> io::Result<Vec<TreeEntry>> {
    let expanded = expanded.into_iter().collect();
    let changes = git_status(root);
    let mut stack = vec![children(root, 0, &expanded, &changes)?.into_iter()];
    let mut result = Vec::new();
    while let Some(iter) = stack.last_mut() {
        let Some(entry) = iter.next() else {
            stack.pop();
            continue;
        };
        if entry.expanded {
            stack.push(children(&entry.path, entry.depth + 1, &expanded, &changes)?.into_iter());
        }
        result.push(entry);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_engine::{Editor, Effect, Event, Key};
    use rv_view::{Frame, Renderer};
    use std::rc::Rc;

    fn editor(root: &Path) -> Editor {
        let mut editor =
            Editor::with_text("original".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.set_working_directory(root.into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        editor
    }

    fn respond(editor: &mut Editor, effects: &[Effect]) {
        let [
            Effect::ReadFileTree {
                request,
                root,
                expanded,
            },
        ] = effects
        else {
            panic!("{effects:?}")
        };
        let entries = read(root, expanded.clone()).unwrap();
        editor.handle(Event::FileTreeReady {
            request: *request,
            result: Ok(entries),
        });
    }

    #[test]
    fn file_tree_opens_literal_paths_and_preserves_unsaved_edits() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("src");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("a b|quit %.rs");
        fs::write(&path, "text").unwrap();
        fs::write(tmp.path().join("a"), "").unwrap();
        std::os::unix::fs::symlink(tmp.path(), dir.join("cycle")).unwrap();
        let mut e = editor(tmp.path());
        let effects = e.execute_ex("Explorer");
        respond(&mut e, &effects);
        assert_eq!(e.file_tree().unwrap().entries[0].path, dir);
        let effects = e.handle(Event::Key(Key::Enter));
        respond(&mut e, &effects);
        assert_eq!(e.file_tree().unwrap().entries.len(), 3);
        e.handle(Event::Key(Key::Right));
        let effects = e.handle(Event::Key(Key::Enter));
        assert!(
            matches!(&effects[..], [Effect::LoadFile { path: p, .. }] if p == &path),
            "{effects:?}"
        );
        assert!(!e.file_tree().unwrap().focused);

        let mut e = editor(tmp.path());
        e.handle(Event::Key(Key::Char('x')));
        let effects = e.handle(Event::Key(Key::from_terminal_code(*b"k3", 0)));
        respond(&mut e, &effects);
        e.handle(Event::Paste("ignored".into()));
        e.handle(Event::Key(Key::Char('G')));
        assert!(e.handle(Event::Key(Key::Enter)).is_empty());
        assert!(e.message().unwrap().contains("E37"));
        assert_eq!(e.buffer().text(), "riginal");
    }

    #[test]
    fn file_tree_ctrl_x_arrows_follow_splits_and_return_to_the_same_window() {
        let tmp = tempfile::tempdir().unwrap();
        let mut e = editor(tmp.path());
        let effects = e.execute_ex("Explorer");
        respond(&mut e, &effects);
        let navigate = |e: &mut Editor, key| {
            e.handle(Event::Key(Key::Char('\x18')));
            e.handle(Event::Key(key));
        };
        navigate(&mut e, Key::Right);
        assert!(!e.file_tree().unwrap().focused);
        let right = e.active_window_id();
        e.execute_ex("vsplit");
        let bottom = e.active_window_id();
        e.execute_ex("split");
        let top = e.active_window_id();
        navigate(&mut e, Key::Down);
        assert_eq!(e.active_window_id(), bottom);
        navigate(&mut e, Key::Left);
        assert!(e.file_tree().unwrap().focused);
        navigate(&mut e, Key::Right);
        assert!(!e.file_tree().unwrap().focused);
        assert_eq!(e.active_window_id(), bottom);
        navigate(&mut e, Key::Up);
        assert_eq!(e.active_window_id(), top);
        navigate(&mut e, Key::Right);
        assert_eq!(e.active_window_id(), right);
        navigate(&mut e, Key::Left);
        assert_eq!(e.active_window_id(), top);
        assert!(!e.file_tree().unwrap().focused);
    }

    #[test]
    fn file_tree_ctrl_x_decrements_only_when_not_used_for_navigation() {
        let mut e = Editor::with_text("99".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        let ctrl_x = || Event::Key(Key::Char('\x18'));
        e.handle(ctrl_x());
        assert_eq!(e.buffer().text(), "98");
        e.execute_ex("vsplit");
        let timer = |e: &mut Editor| {
            let effects = e.handle(ctrl_x());
            let [Effect::SetTimer { id, .. }] = effects.as_slice() else {
                panic!("{effects:?}");
            };
            Event::Timer(*id)
        };
        let stale = timer(&mut e);
        e.handle(Event::Key(Key::Right));
        e.handle(stale);
        assert_eq!(e.buffer().text(), "98");
        let cancelled = timer(&mut e);
        let escape = e.handle(Event::TerminalKey(Key::Escape));
        e.handle(cancelled);
        let [Effect::SetTimer { id, .. }] = escape.as_slice() else {
            panic!("{escape:?}");
        };
        e.handle(Event::Timer(*id));
        assert_eq!(e.buffer().text(), "98");
        let deadline = timer(&mut e);
        e.handle(deadline);
        assert_eq!(e.buffer().text(), "97");
        e.handle(Event::Key(Key::Char('1')));
        e.handle(ctrl_x());
        assert_eq!(e.buffer().text(), "96");
        e.handle(ctrl_x());
        e.handle(Event::Key(Key::Char('0')));
        assert_eq!(e.buffer().text(), "95");
        assert_eq!(e.cursor(), (0, 0));
    }

    #[test]
    fn file_tree_shares_space_with_splits_and_rejects_stale_reads() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("日本語\x1b.txt"), "").unwrap();
        let mut e = editor(tmp.path());
        let stale = e.execute_ex("Ex");
        e.handle(Event::Key(Key::Char('q')));
        e.execute_ex("palette");
        for c in "tree".chars() {
            e.handle(Event::Key(Key::Char(c)));
        }
        let current = e.handle(Event::Key(Key::Enter));
        respond(&mut e, &stale);
        assert!(e.file_tree().unwrap().entries.is_empty());
        respond(&mut e, &current);
        e.handle(Event::Key(Key::Char('\t')));
        e.execute_ex("vsplit");
        assert_eq!(e.window_areas().len(), 2);
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(80, 24);
        for cols in [80, 30, 90] {
            e.handle(Event::Resize { cols, rows: 24 });
            renderer.prepare_interactive(&mut e);
            renderer.render(&e, &mut frame);
            let width = e.file_tree_width();
            assert_eq!(width == 0, cols == 30);
            assert_eq!(e.window_areas()[0].col, width);
            assert!(frame.cursor().unwrap().0 >= width);
            let line: String = (0..width)
                .map(|x| frame.cell(x, 1).unwrap().text.as_str())
                .collect();
            if width > 0 {
                assert!(line.contains("日本語^["), "{line}");
            }
        }
        e.handle(Event::Key(Key::Char('\x17')));
        e.handle(Event::Key(Key::Char('h')));
        assert!(e.file_tree().unwrap().focused);
        e.handle(Event::Key(Key::Char('q')));
        assert_eq!(e.window_areas()[0].col, 0);
        assert_eq!(e.window_areas().len(), 2);
    }

    #[test]
    fn file_tree_reads_git_status_relative_to_a_nested_working_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("nested");
        fs::create_dir(&root).unwrap();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .current_dir(tmp.path())
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        fs::write(root.join("added"), "first").unwrap();
        git(&["add", "nested/added"]);
        fs::create_dir(root.join("dir")).unwrap();
        fs::write(root.join("dir/new"), "new").unwrap();
        let entries = read(&root, vec![root.join("dir")]).unwrap();
        assert_eq!(
            entries.iter().map(|e| e.status).collect::<Vec<_>>(),
            [Some('?'), Some('?'), Some('A')]
        );
        fs::write(root.join("added"), "second").unwrap();
        assert_eq!(read(&root, vec![]).unwrap()[1].status, Some('M'));
    }

    #[test]
    fn file_tree_filter_restores_position_and_accepts_unicode_and_paste() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["a.rs", "東京:one.rs", "東京:two.rs", "z.txt"] {
            fs::write(tmp.path().join(name), "").unwrap();
        }
        let mut e = editor(tmp.path());
        let effects = e.execute_ex("Explorer");
        respond(&mut e, &effects);
        let key = |e: &mut Editor, c| e.handle(Event::Key(Key::Char(c)));
        key(&mut e, 'G');
        key(&mut e, '/');
        e.handle(Event::Paste("東京\n".into()));
        key(&mut e, ':');
        assert_eq!(e.file_tree().unwrap().len(), 2);
        key(&mut e, 'x');
        assert!(e.file_tree().unwrap().is_empty());
        assert!(e.handle(Event::Key(Key::Enter)).is_empty());
        e.handle(Event::Key(Key::Escape));
        assert_eq!(e.file_tree().unwrap().selected, 3);
        for c in "/東京:".chars() {
            key(&mut e, c);
        }
        e.handle(Event::Key(Key::Down));
        let effects = e.handle(Event::Key(Key::Enter));
        assert!(
            matches!(&effects[..], [Effect::LoadFile { path, .. }] if path.ends_with("東京:two.rs"))
        );
        assert_eq!(e.file_tree().unwrap().query(), None);
    }

    #[test]
    fn file_tree_remembers_folders_width_and_selection_across_toggles() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("src");
        fs::create_dir(&dir).unwrap();
        for name in [".config", "main.rs", "test.rs"] {
            fs::write(dir.join(name), "").unwrap();
        }
        let mut e = editor(tmp.path());
        let effects = e.execute_ex("Explorer");
        respond(&mut e, &effects);
        let effects = e.handle(Event::Key(Key::Enter));
        respond(&mut e, &effects);
        let width = e.file_tree_width();
        for c in ".+lq".chars() {
            e.handle(Event::Key(Key::Char(c)));
        }
        assert!(e.file_tree().is_none());
        let effects = e.execute_ex("Explorer");
        respond(&mut e, &effects);
        let tree = e.file_tree().unwrap();
        assert_eq!(e.file_tree_width(), width + 4);
        assert_eq!(tree.len(), 3);
        assert!(tree.entry(tree.selected).unwrap().path.ends_with("main.rs"));
        assert_eq!(tree.branches(1).collect::<Vec<_>>(), [true]);
        assert_eq!(tree.branches(2).collect::<Vec<_>>(), [false]);
        let effects = e.handle(Event::Key(Key::Char('C')));
        respond(&mut e, &effects);
        assert_eq!(e.file_tree().unwrap().len(), 1);
    }

    #[test]
    fn file_tree_scrolls_at_the_edge_and_keeps_long_names_recognizable() {
        let tmp = tempfile::tempdir().unwrap();
        for i in 0..30 {
            fs::write(
                tmp.path().join(format!("file-{i:02}-long-多言語-name.rs")),
                "",
            )
            .unwrap();
        }
        let mut e = editor(tmp.path());
        e.handle(Event::Resize { cols: 80, rows: 12 });
        let effects = e.execute_ex("Explorer");
        respond(&mut e, &effects);
        let height = e.file_tree_height();
        for _ in 1..height {
            e.handle(Event::Key(Key::Down));
        }
        assert_eq!(e.file_tree().unwrap().first_visible(height), 0);
        e.handle(Event::Key(Key::Down));
        assert_eq!(e.file_tree().unwrap().first_visible(height), 1);
        e.handle(Event::Key(Key::Char('G')));
        assert_eq!(e.file_tree().unwrap().first_visible(height), 30 - height);
        let mut frame = Frame::new(80, 12);
        rv_view::render(&e, &mut frame);
        let row = frame.cursor().unwrap().1;
        let line: String = (0..e.file_tree_width())
            .map(|x| frame.cell(x, row).unwrap().text.as_str())
            .collect();
        assert!(
            line.contains("file-29") && line.contains("…") && line.contains(".rs"),
            "{line}"
        );
        e.handle(Event::Key(Key::Char('?')));
        e.handle(Event::Key(Key::Down));
        assert_eq!(e.file_tree().unwrap().help, Some(1));
        e.handle(Event::Key(Key::Escape));
        assert_eq!(e.file_tree().unwrap().selected, 29);
    }
}
