//! I/Oを持たないファイルの状態と通知用の型。
use std::time::SystemTime;
mod encoding_name;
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
    pub fn from_name(value: &crate::ByteText) -> Self {
        let normalized = encoding_name::canonical(value);
        let normalized_name = normalized.as_str();
        let prefix = if normalized_name.starts_with("8bit-") {
            EncodingPrefix::Bit8
        } else if normalized_name.starts_with("2byte-") {
            EncodingPrefix::Byte2
        } else {
            EncodingPrefix::None
        };
        let name = normalized_name
            .strip_prefix("8bit-")
            .or_else(|| normalized_name.strip_prefix("2byte-"))
            .unwrap_or(normalized_name);
        match name {
            "" if value.is_empty() => Self::Internal,
            "utf-8" => Self::Utf8,
            "cp932" => Self::Cp932,
            "sjis" => Self::Sjis,
            "ms932" => Self::Ms932(prefix),
            "windows-31j" => Self::Windows31j(prefix),
            "euc-jp" => Self::EucJp,
            "latin1" => Self::Latin1,
            _ => Self::Named(normalized),
        }
    }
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
    Empty,
    Unix,
    Dos,
    Mac,
}
impl FileFormat {
    pub fn is_dos(self) -> bool {
        matches!(self, Self::Dos | Self::Empty)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "",
            Self::Unix => "unix",
            Self::Dos => "dos",
            Self::Mac => "mac",
        }
    }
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
    /// Append the serialized snapshot to an existing file or create it with force.
    pub append: bool,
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
