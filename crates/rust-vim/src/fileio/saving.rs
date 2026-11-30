mod direct;

use rv_core::{
    ByteText, FileMeta, IoError, SavedMeta, Snapshot, WriteConversion, WriteOptions, WriteReport,
};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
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
    SaveModeRecorded,
    SavePermissionsRaised,
    SaveModeRestored,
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

#[derive(Debug)]
struct WriteDiagnostic(String);
impl std::fmt::Display for WriteDiagnostic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl std::error::Error for WriteDiagnostic {}
fn write_diagnostic(message: String) -> io::Error {
    io::Error::other(WriteDiagnostic(message))
}
fn opening_error(path: &Path, error: io::Error) -> io::Error {
    if matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory | io::ErrorKind::PermissionDenied
    ) || error.raw_os_error() == Some(libc::ELOOP)
    {
        let diagnostic = if fs::symlink_metadata(path).is_ok_and(|meta| meta.is_symlink()) {
            "E166: Can't open linked file for writing"
        } else {
            "E212: Can't open file for writing"
        };
        write_diagnostic(format!("\"{}\" {diagnostic}", path.display()))
    } else {
        error
    }
}

/// Ex checks for an existing copy before entering conversion and buffer writing.
pub fn preflight_file_write_diagnostic(path: &Path, options: &WriteOptions) -> Option<ByteText> {
    if !options.append
        && !options.force
        && options.expected.is_none()
        && let Ok(meta) = fs::metadata(path)
    {
        if meta.is_dir() {
            let absolute = super::filename::absolute_write_filename(path);
            let mut diagnostic = ByteText::from("E17: \"");
            diagnostic.push_text(&ByteText::from_bytes(absolute.as_os_str().as_bytes()));
            diagnostic.push_text(&"\" is a directory".into());
            return Some(diagnostic);
        }
        if meta.is_file() {
            return Some("E13: File exists (add ! to override)".into());
        }
    }
    None
}
fn write_error(path: &Path, error: io::Error) -> IoError {
    let diagnostic = error
        .get_ref()
        .and_then(|error| error.downcast_ref::<WriteDiagnostic>());
    IoError(diagnostic.map_or_else(
        || format!("{}: {error}", path.display()),
        |message| message.0.clone(),
    ))
}
/// Ex checks for an existing copy before entering conversion and buffer writing.
pub fn preflight_file_write(path: &Path, options: &WriteOptions) -> Result<(), IoError> {
    match preflight_file_write_diagnostic(path, options) {
        Some(diagnostic) => Err(IoError(
            String::from_utf8_lossy(&diagnostic.to_bytes()).into(),
        )),
        None => Ok(()),
    }
}

pub(super) fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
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
    if !options.force
        && (!options.append || options.expected.is_some())
        && current.as_ref().map(file_meta) != options.expected
    {
        return Err(io::Error::other(
            "ファイルが外部で変更されています。上書きには :w! が必要です",
        ));
    }
    if let Some(meta) = &current {
        if !meta.is_file() {
            return Err(io::Error::other("通常ファイルではありません"));
        }
        if !options.force && super::file_readonly(path, meta) {
            if options.append {
                return Err(write_diagnostic(format!(
                    "E505: \"{}\" is read-only (add ! to override)",
                    path.display()
                )));
            }
            return Err(io::Error::other("読み取り専用ファイルです"));
        }
    }
    Ok(current)
}
/// Native can reject unforced directories, existing copies and readonly files before buf_write.
pub fn file_write_initializes(path: &Path, options: &WriteOptions) -> bool {
    match fs::metadata(path) {
        Ok(meta) => {
            options.force
                || (meta.is_file()
                    && !super::file_readonly(path, &meta)
                    && (options.append && options.expected.is_none()
                        || options.expected.as_ref() == Some(&file_meta(&meta))))
        }
        Err(_) => true,
    }
}
pub(super) fn resolve(path: &Path, depth: usize) -> io::Result<PathBuf> {
    if depth > 40 {
        return Err(io::Error::from_raw_os_error(libc::ELOOP));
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
            let name = path.as_os_str().as_bytes();
            if name.ends_with(b"/") || name.ends_with(b"/.") {
                return Err(error);
            }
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

fn write_target(
    path: &Path,
    options: &WriteOptions,
) -> io::Result<(PathBuf, Option<fs::Metadata>)> {
    if let Err(error) = preflight_file_write(path, options) {
        return Err(write_diagnostic(error.0));
    }
    let target = resolve(path, 0).map_err(|error| opening_error(path, error))?;
    if super::recovery::find(&target)?.is_some() {
        return Err(io::Error::other(
            "未完了の保存バックアップがあります。先に :recover を実行してください",
        ));
    }
    if fs::metadata(&target).is_ok_and(|meta| meta.is_dir()) {
        return Err(write_diagnostic(format!(
            "E502: \"{}\" is a directory",
            path.display()
        )));
    }
    let original = check(if options.append { path } else { &target }, options)?;
    if options.append && !options.force && original.is_none() {
        return Err(opening_error(path, io::ErrorKind::NotFound.into()));
    }
    Ok((target, original))
}

fn check_latin1_destination(
    path: &Path,
    options: &WriteOptions,
    prepared: Option<&(PathBuf, Option<fs::Metadata>)>,
) -> io::Result<()> {
    let resolved;
    let (target, original) = match prepared {
        Some(target) => target,
        None => {
            resolved = write_target(path, options)?;
            &resolved
        }
    };
    if original.is_none() {
        let parent = target.parent().expect("resolved parent");
        let parent = std::ffi::CString::new(parent.as_os_str().as_bytes())
            .expect("a canonical path cannot contain NUL");
        // SAFETY: the canonical path remains live and NUL-terminated during the call.
        let result = unsafe {
            libc::faccessat(
                libc::AT_FDCWD,
                parent.as_ptr(),
                libc::W_OK | libc::X_OK,
                libc::AT_EACCESS,
            )
        };
        if result != 0 {
            return Err(opening_error(path, io::Error::last_os_error()));
        }
    }
    Ok(())
}

fn write_report(
    text: &rv_core::ByteText,
    format: &rv_core::FileOptions,
    binary: bool,
    conversion: WriteConversion,
) -> WriteReport {
    let trailing = usize::from(format.endofline);
    let mut bytes = text.native_offset(text.len()).saturating_add(trailing);
    if format.format.is_dos() {
        bytes = bytes
            .saturating_add(text.as_str().bytes().filter(|&byte| byte == b'\n').count())
            .saturating_add(trailing);
    }
    if format.bom && !binary {
        bytes = bytes.saturating_add(match &format.encoding {
            rv_core::Encoding::Utf8 | rv_core::Encoding::Internal => 3,
            rv_core::Encoding::Named(name) => {
                super::unicode::bom(name.as_str()).map_or(0, |bom| bom.len())
            }
            _ => 0,
        });
    }
    WriteReport {
        conversion,
        bytes: bytes as u64,
    }
}

/// Give the replacement file the original owner and group. Returns false when
/// that fails, so replacing the file would change its ownership. Besides EPERM
/// this covers ids unmapped in a user namespace (EINVAL) and filesystems
/// without chown support, where the save used to proceed by rename.
fn keep_owner(file: &File, original: &fs::Metadata) -> io::Result<bool> {
    let current = file.metadata()?;
    if (current.uid(), current.gid()) == (original.uid(), original.gid()) {
        return Ok(true);
    }
    Ok(std::os::unix::fs::fchown(file, Some(original.uid()), Some(original.gid())).is_ok())
}

fn writable(path: &Path) -> bool {
    let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: the path remains live and NUL-terminated during the call.
    unsafe { libc::faccessat(libc::AT_FDCWD, path.as_ptr(), libc::W_OK, libc::AT_EACCESS) == 0 }
}

/// 各段階のフックはエラー注入と、子プロセス強制終了の検証に使う。
pub fn save_file_with_hook(
    path: &Path,
    snapshot: &Snapshot,
    options: &WriteOptions,
    mut hook: impl FnMut(SaveStage) -> io::Result<()>,
) -> Result<SavedMeta, IoError> {
    let mut report = None;
    let mut save = || -> io::Result<SavedMeta> {
        if options.roundtrip_warning && !options.force {
            return Err(io::Error::other(
                "往復変換が一致しません。上書きには :w! が必要です",
            ));
        }
        let append_target = options
            .append
            .then(|| write_target(path, options))
            .transpose()?;
        let mut format = options.format.clone();
        if append_target
            .as_ref()
            .is_some_and(|(_, meta)| meta.is_some())
        {
            format.bom = false;
        }
        let mut conversion = if matches!(format.encoding.name(), "" | "utf-8") {
            WriteConversion::Unchanged
        } else {
            WriteConversion::Converted
        };
        if let rv_core::Encoding::Named(name) = &format.encoding
            && !super::named::can_encode(name)
        {
            if !options.force {
                return Err(write_diagnostic(format!(
                    "\"{}\" E213: Cannot convert (add ! to write without conversion)",
                    path.display()
                )));
            }
            format.encoding = rv_core::Encoding::Internal;
            format.bom = false;
            conversion = WriteConversion::NotConverted;
        }
        let text = snapshot.byte_text();
        report = Some(write_report(&text, &format, options.binary, conversion));
        let latin1 = format.encoding == rv_core::Encoding::Latin1;
        let bytes = super::encode_output(text, format, options.binary).or_else(|error| {
            // Vim can substitute characters in Latin-1, so an unusable path
            // takes precedence over our stricter conversion diagnostic.
            if latin1 {
                check_latin1_destination(path, options, append_target.as_ref())?;
            }
            Err(io::Error::other(error))
        })?;
        let (target, original) = match append_target {
            Some(target) => target,
            None => write_target(path, options)?,
        };
        let new_file = original.is_none();
        let parent = target.parent().expect("resolved parent");
        if let Some(original) = &original
            && (options.append || original.nlink() > 1)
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
            Err(error) => return Err(opening_error(path, error)),
        };
        if let Some(original) = &original
            && !keep_owner(temp.as_file(), original)?
            && writable(&target)
        {
            // Like Vim's 'backupcopy' auto, write in place rather than hand
            // the file to a different owner or group.
            drop(temp);
            return direct::save(
                &target,
                &bytes,
                snapshot.version(),
                options,
                original,
                &mut hook,
            );
        }
        let directory = File::open(parent)?;
        hook(SaveStage::TempCreated)?;
        temp.write_all(&bytes)?;
        hook(SaveStage::DataWritten)?;
        temp.as_file().sync_all()?;
        hook(SaveStage::DataSynced)?;
        if let Some(original) = original {
            temp.as_file().set_permissions(original.permissions())?;
        } else {
            // Let the destination directory and process umask determine the
            // new file mode without changing the umask or exposing data early.
            let probe = tempfile::Builder::new()
                .permissions(fs::Permissions::from_mode(0o666))
                .tempfile_in(parent)?;
            temp.as_file()
                .set_permissions(probe.as_file().metadata()?.permissions())?;
            probe.close()?;
        }
        temp.as_file().sync_all()?;
        hook(SaveStage::PermissionsCopied)?;
        check(&target, options)?;
        let file = if options.append {
            temp.persist_noclobber(&target)
        } else {
            temp.persist(&target)
        }
        .map_err(|error| error.error)?;
        hook(SaveStage::Renamed)?;
        directory.sync_all()?;
        hook(SaveStage::DirectorySynced)?;
        Ok(SavedMeta {
            report: None,
            new_file,
            meta: file_meta(&file.metadata()?),
            version: snapshot.version(),
        })
    };
    save()
        .map(|mut saved| {
            saved.report = report;
            saved
        })
        .map_err(|error| write_error(path, error))
}
