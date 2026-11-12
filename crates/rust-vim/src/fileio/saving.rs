mod direct;

use rv_core::{FileMeta, IoError, SavedMeta, Snapshot, WriteOptions};
use std::os::unix::fs::MetadataExt;
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStage {
    TempCreated,
    DataWritten,
    DataSynced,
    PermissionsCopied,
    Renamed,
    DirectorySynced,
    BackupCreated,
    BackupWritten,
    BackupSynced,
    ReadySynced,
    CommitMarked,
    RollbackSynced,
    TargetTruncated,
    DirectChunkWritten,
    DirectDataSynced,
    DirectCompleted,
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
pub(super) fn file_meta(meta: &fs::Metadata) -> FileMeta {
    FileMeta {
        modified: meta.modified().ok(),
        len: meta.len(),
    }
}
fn check(path: &Path, options: &WriteOptions) -> io::Result<Option<fs::Metadata>> {
    let current = metadata(path)?;
    if !options.force && current.as_ref().map(file_meta) != options.expected {
        return Err(io::Error::other(
            "ファイルが外部で変更されています。上書きには :w! が必要です",
        ));
    }
    if let Some(meta) = &current {
        if !meta.is_file() {
            return Err(io::Error::other("通常ファイルではありません"));
        }
        if !options.force && super::file_readonly(path, meta) {
            return Err(io::Error::other("読み取り専用ファイルです"));
        }
    }
    Ok(current)
}
/// Native rejects directories, existing copies and readonly files before buf_write.
pub fn file_write_initializes(path: &Path, options: &WriteOptions) -> bool {
    match fs::metadata(path) {
        Ok(meta) => {
            meta.is_file()
                && (options.force
                    || (!super::file_readonly(path, &meta)
                        && options.expected.as_ref() == Some(&file_meta(&meta))))
        }
        Err(_) => true,
    }
}
pub(super) fn resolve(path: &Path, depth: usize) -> io::Result<PathBuf> {
    if depth > 40 {
        return Err(io::Error::other("シンボリックリンクが循環しています"));
    }
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_symlink() => {
            let link = fs::read_link(path)?;
            let target = if link.is_absolute() {
                link
            } else {
                path.parent().unwrap_or(Path::new(".")).join(link)
            };
            resolve(&target, depth + 1)
        }
        Ok(_) => fs::canonicalize(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            Ok(fs::canonicalize(parent)?.join(
                path.file_name()
                    .ok_or_else(|| io::Error::other("ファイル名がありません"))?,
            ))
        }
        Err(error) => Err(error),
    }
}

pub fn save_file(
    path: &Path,
    snapshot: &Snapshot,
    options: &WriteOptions,
) -> Result<SavedMeta, IoError> {
    save_file_with_hook(path, snapshot, options, |_| Ok(()))
}

/// 各段階のフックはエラー注入と、子プロセス強制終了の検証に使う。
pub fn save_file_with_hook(
    path: &Path,
    snapshot: &Snapshot,
    options: &WriteOptions,
    mut hook: impl FnMut(SaveStage) -> io::Result<()>,
) -> Result<SavedMeta, IoError> {
    let mut save = || -> io::Result<SavedMeta> {
        if options.roundtrip_warning && !options.force {
            return Err(io::Error::other(
                "往復変換が一致しません。上書きには :w! が必要です",
            ));
        }
        let mut format = options.format.clone();
        if let rv_core::Encoding::Named(name) = &format.encoding
            && !super::named::can_encode(name)
        {
            if !options.force {
                return Err(io::Error::other(
                    "E213: Cannot convert (add ! to write without conversion)",
                ));
            }
            format.encoding = rv_core::Encoding::Internal;
            format.bom = false;
        }
        let bytes = super::encode_output(snapshot.byte_text(), format, options.binary)
            .map_err(io::Error::other)?;
        let target = resolve(path, 0)?;
        if super::recovery::find(&target)?.is_some() {
            return Err(io::Error::other(
                "未完了の保存バックアップがあります。先に :recover を実行してください",
            ));
        }
        let original = check(&target, options)?;
        let new_file = original.is_none();
        let parent = target.parent().expect("resolved parent");
        if let Some(original) = &original
            && original.nlink() > 1
        {
            return direct::save(
                &target,
                &bytes,
                snapshot.version(),
                options,
                original,
                &mut hook,
            );
        }
        let mut temp = match tempfile::NamedTempFile::new_in(parent) {
            Ok(temp) => temp,
            Err(error) if direct::permission_error(&error) && original.is_some() => {
                return direct::save(
                    &target,
                    &bytes,
                    snapshot.version(),
                    options,
                    original.as_ref().expect("existing target"),
                    &mut hook,
                );
            }
            Err(error) => return Err(error),
        };
        let directory = File::open(parent)?;
        hook(SaveStage::TempCreated)?;
        temp.write_all(&bytes)?;
        hook(SaveStage::DataWritten)?;
        temp.as_file().sync_all()?;
        hook(SaveStage::DataSynced)?;
        if let Some(original) = original {
            temp.as_file().set_permissions(original.permissions())?;
        }
        temp.as_file().sync_all()?;
        hook(SaveStage::PermissionsCopied)?;
        check(&target, options)?;
        let file = temp.persist(&target).map_err(|error| error.error)?;
        hook(SaveStage::Renamed)?;
        directory.sync_all()?;
        hook(SaveStage::DirectorySynced)?;
        Ok(SavedMeta {
            new_file,
            meta: file_meta(&file.metadata()?),
            version: snapshot.version(),
        })
    };
    save().map_err(|error| IoError(format!("{}: {error}", path.display())))
}
