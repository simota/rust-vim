//! File system side of quickfix parsing.

use std::path::{Path, PathBuf};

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
