//! I/Oを持たないファイルの状態と通知用の型。
use std::time::SystemTime;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Internal,
    Utf8,
    Cp932,
    EucJp,
    Latin1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat {
    Unix,
    Dos,
    Mac,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileOptions {
    pub encoding: Encoding,
    pub format: FileFormat,
    pub endofline: bool,
    pub bom: bool,
}

impl Default for FileOptions {
    fn default() -> Self {
        Self {
            encoding: Encoding::Utf8,
            format: FileFormat::Unix,
            endofline: true,
            bom: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMeta {
    pub modified: Option<SystemTime>,
    pub len: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loaded {
    pub recovery: Option<RecoveryInfo>,
    pub text: crate::ByteText,
    pub options: FileOptions,
    pub roundtrip_warning: bool,
    pub meta: Option<FileMeta>,
}
impl Loaded {
    /// BOMだけのファイルも、本文のない空ファイルとして扱う。
    pub fn is_empty_file(&self) -> bool {
        self.text.is_empty()
            && self
                .meta
                .as_ref()
                .is_none_or(|meta| meta.len == if self.options.bom { 3 } else { 0 })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoError(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteOptions {
    /// Binary serialization suppresses BOM; format is already resolved by the caller.
    pub binary: bool,
    pub format: FileOptions,
    pub expected: Option<FileMeta>,
    pub force: bool,
    pub roundtrip_warning: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedMeta {
    pub meta: FileMeta,
    pub version: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryInfo {
    pub backup: std::path::PathBuf,
    pub expected: FileMeta,
}
