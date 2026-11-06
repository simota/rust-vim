use std::{
    ffi::OsStr,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

/// :pの絶対化。ホーム展開後のパスと、要求時点の絶対cwdを受け取る。
/// 存在しない親の構成要素は保持し、プロセスのcwdを変更しない。
pub fn absolute_filename(path: &Path, cwd: &Path) -> PathBuf {
    let bytes = path.as_os_str().as_bytes();
    let force = bytes
        .split(|&b| b == b'/')
        .any(|part| part == b"." || part == b"..");
    let mut result = if path.is_absolute() {
        path.to_path_buf()
    } else if bytes == b"." {
        cwd.to_path_buf()
    } else {
        cwd.join(path)
    };
    if (!path.is_absolute() || force)
        && let Some(at) = bytes.iter().rposition(|&b| b == b'/').filter(|&at| at > 0)
    {
        let (parent, leaf) = if bytes.ends_with(b"/..") {
            (bytes, &b""[..])
        } else {
            (&bytes[..at], &bytes[at + 1..])
        };
        let parent = cwd.join(OsStr::from_bytes(parent));
        if let Ok(physical) = parent.canonicalize()
            && physical.is_dir()
        {
            result = physical;
            if !leaf.is_empty() && leaf != b"." {
                result.push(OsStr::from_bytes(leaf));
            }
        }
    }
    if result.is_dir() && !result.as_os_str().as_bytes().ends_with(b"/") {
        result.as_mut_os_string().push("/");
    }
    result
}
