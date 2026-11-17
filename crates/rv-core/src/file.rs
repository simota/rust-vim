//! I/Oを持たないファイルの状態と通知用の型。
use std::time::SystemTime;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Encoding {
    Internal,
    Utf8,
    Cp932,
    Sjis,
    Ms932(EncodingPrefix),
    Windows31j(EncodingPrefix),
    EucJp,
    Latin1,
    Named(crate::ByteText),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodingPrefix {
    None,
    Bit8,
    Byte2,
}
impl Encoding {
    pub fn name_bytes(&self) -> Vec<u8> {
        match self {
            Self::Named(name) => name.to_bytes(),
            _ => self.name().as_bytes().to_vec(),
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Self::Internal => "",
            Self::Utf8 => "utf-8",
            Self::Cp932 => "cp932",
            Self::Sjis => "sjis",
            Self::Ms932(EncodingPrefix::None) => "ms932",
            Self::Ms932(EncodingPrefix::Bit8) => "8bit-ms932",
            Self::Ms932(EncodingPrefix::Byte2) => "2byte-ms932",
            Self::Windows31j(EncodingPrefix::None) => "windows-31j",
            Self::Windows31j(EncodingPrefix::Bit8) => "8bit-windows-31j",
            Self::Windows31j(EncodingPrefix::Byte2) => "2byte-windows-31j",
            Self::EucJp => "euc-jp",
            Self::Latin1 => "latin1",
            Self::Named(name) => name.as_str(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat {
    Unix,
    Dos,
    Mac,
}
#[derive(Clone, Debug, PartialEq, Eq)]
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
    pub readonly: bool,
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
            && self.meta.as_ref().is_none_or(|meta| {
                let bom_len = if self.options.bom {
                    match self.options.encoding.name() {
                        "utf-16" | "utf-16le" | "ucs-2" | "ucs-2le" => 2,
                        "ucs-4" | "ucs-4le" => 4,
                        _ => 3,
                    }
                } else {
                    0
                };
                meta.len == bom_len
            })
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteConversion {
    Unchanged,
    Converted,
    NotConverted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteReport {
    pub conversion: WriteConversion,
    /// 変換前の本文byte数。物理改行と出力BOMを含む。
    pub bytes: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedMeta {
    /// Noneは追加の報告情報を持たない完了通知。
    pub report: Option<WriteReport>,
    pub new_file: bool,
    pub meta: FileMeta,
    pub version: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryInfo {
    pub backup: std::path::PathBuf,
    pub expected: FileMeta,
}
