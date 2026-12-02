//! File system side of quickfix parsing.

use rv_core::{Buffer, Snapshot};
use rv_engine::quickfix::{QuickfixEntry, Vimgrep, VimgrepPath};
use std::{
    io::Read,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

/// Answers the parser's file system questions relative to `directory`.
pub struct DirectoryFs {
    pub directory: PathBuf,
}

impl DirectoryFs {
    fn full(&self, path: &Path) -> PathBuf {
        self.directory.join(path)
    }
}

impl rv_engine::quickfix::QuickfixFs for DirectoryFs {
    fn exists(&self, path: &Path) -> bool {
        std::fs::symlink_metadata(self.full(path)).is_ok()
            || std::fs::metadata(self.full(path)).is_ok()
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.full(path).is_dir()
    }

    fn expand_env(&self, name: &str) -> String {
        let home = std::env::var("HOME").unwrap_or_default();
        let name = match name.strip_prefix('~') {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{home}{rest}"),
            _ => name.to_owned(),
        };
        crate::fileio::expand_environment(Path::new(&name), |key| std::env::var_os(key))
            .to_string_lossy()
            .into_owned()
    }
}

/// Read and parse an error list for `Effect::ReadQuickfix`.
pub fn read(
    source: rv_engine::quickfix::QuickfixSource,
    errorformat: &str,
    isfname: &str,
    directory: PathBuf,
) -> Result<Vec<rv_engine::quickfix::QuickfixEntry>, String> {
    use rv_engine::quickfix::{ErrorFormat, QuickfixSource, parse_lines, split_error_lines};
    let format = ErrorFormat::with_isfname(errorformat, isfname)?;
    let fs = DirectoryFs { directory };
    match source {
        QuickfixSource::File { path, remove } => {
            let full = fs.full(&path);
            let bytes = std::fs::read(&full);
            if remove {
                let _ = std::fs::remove_file(&full);
            }
            let bytes =
                bytes.map_err(|_| format!("E40: Can't open errorfile {}", path.display()))?;
            let text = String::from_utf8_lossy(&bytes);
            parse_lines(split_error_lines(&text), &format, &fs)
        }
        QuickfixSource::Lines(lines) => parse_lines(lines.iter().map(String::as_str), &format, &fs),
    }
}

pub(crate) fn vimgrep(
    search: Vimgrep,
    directory: &Path,
    control: crate::fileio::ExpansionControl<'_>,
    mut progress: impl FnMut(&Path),
) -> Result<Vec<QuickfixEntry>, String> {
    let regex = rv_regex::Regex::compile_text(
        &search.pattern,
        rv_regex::CompileOptions {
            magic: search.magic,
            ignore_case: search.ignore_case,
            filename: search.filename,
            ..Default::default()
        },
    )
    .map_err(|error| {
        error
            .native_message()
            .map_or_else(|| error.to_string(), str::to_owned)
    })?;
    let check_cancelled = || {
        if control.cancelled.load(Ordering::Acquire) {
            Err("Interrupted".to_owned())
        } else {
            Ok(())
        }
    };
    let mut entries = Vec::new();
    let mut last_progress: Option<std::time::Instant> = None;
    for path in search.paths {
        check_cancelled()?;
        let paths = match path {
            VimgrepPath::File(path) => vec![path],
            VimgrepPath::Pattern(pattern) => {
                let pattern = pattern
                    .strip_prefix("~")
                    .ok()
                    .and_then(|tail| {
                        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(tail))
                    })
                    .unwrap_or(pattern);
                let pattern =
                    crate::fileio::expand_environment(&pattern, |name| std::env::var_os(name));
                let path = rv_engine::quickfix::normalize(&directory.join(&pattern));
                if search.buffers.contains_key(&path) {
                    vec![pattern]
                } else {
                    crate::fileio::search_glob(&pattern, directory, &search.file_matching, control)
                        .map_err(|error| error.0)?
                }
            }
        };
        for path in paths {
            check_cancelled()?;
            if last_progress.is_none_or(|previous| previous.elapsed().as_secs() >= 1) {
                progress(&path);
                last_progress = Some(std::time::Instant::now());
            }
            let full = directory.join(&path);
            let buffer = if let Some(snapshot) =
                search.buffers.get(&rv_engine::quickfix::normalize(&full))
            {
                Buffer::from_snapshot(snapshot.clone())
            } else {
                let Some(buffer) = read_search_buffer(&full, &search.file_options)? else {
                    continue;
                };
                buffer
            };
            if buffer.is_empty_buffer() {
                continue;
            }
            let snapshot = buffer.snapshot();
            let mut start = Some(0);
            while let Some(at) = start {
                check_cancelled()?;
                let Some(found) = regex
                    .find_in_buffer(&snapshot, at, None)
                    .map_err(|error| error.to_string())?
                else {
                    break;
                };
                let first = match_position(&buffer, &snapshot, found.range.start);
                let last = if found.range.end == snapshot.len_bytes() + 1 {
                    rv_core::Pos {
                        line: snapshot.line_count(),
                        byte: 0,
                    }
                } else {
                    match_position(&buffer, &snapshot, found.range.end)
                };
                entries.push(QuickfixEntry {
                    filename: Some(path.clone()),
                    lnum: first.line + 1,
                    col: buffer.native_byte_column(first).expect("match column") + 1,
                    end_lnum: last.line + 1,
                    end_col: buffer.native_byte_column(last).expect("match column") + 1,
                    text: buffer
                        .line_content(first.line)
                        .expect("match line")
                        .chunks()
                        .collect(),
                    valid: true,
                    ..Default::default()
                });
                if entries.len() == search.limit {
                    return Ok(entries);
                }
                start = if search.all_matches && found.range.is_empty() {
                    let byte = buffer.pos_to_byte(first).expect("match character boundary");
                    let (chunk, origin) = snapshot.chunk_at_byte(byte).expect("match offset");
                    chunk[byte - origin..]
                        .chars()
                        .next()
                        .map(|character| byte + character.len_utf8())
                } else if search.all_matches {
                    found.next_start(&snapshot)
                } else {
                    snapshot.next_line_start(found.range.start.min(snapshot.len_bytes()))
                };
            }
        }
    }
    Ok(entries)
}

fn match_position(buffer: &Buffer, snapshot: &Snapshot, byte: usize) -> rv_core::Pos {
    let byte = byte.min(snapshot.len_bytes());
    let (chunk, origin) = snapshot
        .chunk_at_byte(byte)
        .expect("match offset in snapshot");
    let mut column = byte - origin;
    while !chunk.is_char_boundary(column) {
        column -= 1;
    }
    buffer
        .byte_to_pos(origin + column)
        .expect("match character boundary")
}

fn read_search_buffer(
    path: &Path,
    options: &rv_engine::FileIoOptions,
) -> Result<Option<Buffer>, String> {
    let error = |error| format!("E484: Can't open file {}: {error}", path.display());
    match path.metadata() {
        Ok(info) if info.is_file() => {}
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(io_error) => return Err(error(io_error)),
    }
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .map_err(error)?;
    if !file.metadata().map_err(error)?.is_file() {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(error)?;
    let decoded = crate::fileio::decode_configured(&bytes, options.clone());
    Ok(Some(Buffer::with_empty_buffer(
        decoded.text,
        decoded.empty_buffer,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_engine::{Editor, quickfix::VimgrepPath};

    #[test]
    fn vimgrep_reports_native_columns_and_multiline_end_positions() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.txt"), "猫 hit hit\r\nend\r\n").unwrap();
        let search = Editor::default()
            .vimgrep_query(
                r"hit\nend".into(),
                vec![VimgrepPath::File("a.txt".into())],
                true,
                10,
            )
            .unwrap();
        let hits = vimgrep(search, directory.path(), Default::default(), |_| {}).unwrap();
        let [hit] = hits.as_slice() else {
            panic!("expected one match, got {hits:?}");
        };
        assert_eq!((hit.lnum, hit.col, hit.end_lnum, hit.end_col), (1, 9, 2, 4));
        assert_eq!(hit.text, "猫 hit hit");

        std::fs::write(directory.path().join("noeol.txt"), "end").unwrap();
        let search = Editor::default()
            .vimgrep_query(
                r"end\n".into(),
                vec![VimgrepPath::File("noeol.txt".into())],
                false,
                10,
            )
            .unwrap();
        let hits = vimgrep(search, directory.path(), Default::default(), |_| {}).unwrap();
        let [hit] = hits.as_slice() else {
            panic!("expected a final-line match, got {hits:?}");
        };
        assert_eq!((hit.lnum, hit.col, hit.end_lnum, hit.end_col), (1, 1, 2, 1));
    }

    #[test]
    fn vimgrep_bounds_zero_width_matches_and_preserves_whitespace_in_paths() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("notes draft.txt"), "猫b\n").unwrap();
        let search = Editor::default()
            .vimgrep_query(
                "a*".into(),
                vec![VimgrepPath::Pattern(r"notes\ draft.txt".into())],
                true,
                10,
            )
            .unwrap();
        let hits = vimgrep(search, directory.path(), Default::default(), |_| {}).unwrap();
        assert_eq!(
            hits.iter().map(|hit| hit.col).collect::<Vec<_>>(),
            [1, 4, 5]
        );
        assert_eq!(
            hits[0].filename.as_deref(),
            Some(Path::new("notes draft.txt"))
        );
    }

    #[test]
    fn vimgrep_recursive_glob_respects_ignore_and_searches_preferred_suffix_first() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir(directory.path().join("sub")).unwrap();
        for filename in ["a.obj", "ignored.txt", "sub/b.txt"] {
            std::fs::write(directory.path().join(filename), "hit hit\n").unwrap();
        }
        let mut search = Editor::default()
            .vimgrep_query(
                "hit".into(),
                vec![VimgrepPath::Pattern("**/*.*".into())],
                true,
                2,
            )
            .unwrap();
        search.file_matching.wildignore = "ignored.txt".into();
        search.file_matching.suffixes = ".obj".into();
        let hits = vimgrep(search, directory.path(), Default::default(), |_| {}).unwrap();
        assert_eq!(hits.iter().map(|hit| hit.col).collect::<Vec<_>>(), [1, 5]);
        assert!(
            hits.iter()
                .all(|hit| hit.filename.as_deref() == Some(Path::new("sub/b.txt")))
        );
    }

    #[test]
    fn vimgrep_cancels_before_reading_the_next_candidate() {
        use std::sync::atomic::AtomicBool;
        let directory = tempfile::tempdir().unwrap();
        for filename in ["a", "b"] {
            std::fs::write(directory.path().join(filename), "hit\n").unwrap();
        }
        let search = Editor::default()
            .vimgrep_query(
                "hit".into(),
                vec![VimgrepPath::Pattern("*".into())],
                false,
                10,
            )
            .unwrap();
        let cancelled = AtomicBool::new(false);
        let control = crate::fileio::ExpansionControl {
            cancelled: &cancelled,
            ..Default::default()
        };
        let result = vimgrep(search, directory.path(), control, |_| {
            cancelled.store(true, Ordering::Release)
        });
        assert_eq!(result, Err("Interrupted".into()));
    }
}
