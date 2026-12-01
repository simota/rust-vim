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
