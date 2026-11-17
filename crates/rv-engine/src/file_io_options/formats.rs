use rv_core::FileFormat;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileFormats {
    Empty,
    Unix,
    Dos,
    Mac,
    #[default]
    UnixDos,
    DosUnix,
    UnixMac,
    MacUnix,
    DosMac,
    MacDos,
    UnixDosMac,
    DosUnixMac,
    MacUnixDos,
}
impl FileFormats {
    pub fn fixed(format: FileFormat) -> Self {
        match format {
            FileFormat::Empty => Self::Empty,
            FileFormat::Unix => Self::Unix,
            FileFormat::Dos => Self::Dos,
            FileFormat::Mac => Self::Mac,
        }
    }
    pub fn first(self) -> FileFormat {
        match self {
            Self::Empty => FileFormat::Empty,
            Self::Unix | Self::UnixDos | Self::UnixMac | Self::UnixDosMac => FileFormat::Unix,
            Self::Dos | Self::DosUnix | Self::DosMac | Self::DosUnixMac => FileFormat::Dos,
            Self::Mac | Self::MacUnix | Self::MacDos | Self::MacUnixDos => FileFormat::Mac,
        }
    }
    pub fn allows(self, format: FileFormat) -> bool {
        match format {
            FileFormat::Empty => false,
            FileFormat::Unix => matches!(
                self,
                Self::Unix
                    | Self::UnixDos
                    | Self::DosUnix
                    | Self::UnixMac
                    | Self::MacUnix
                    | Self::UnixDosMac
                    | Self::DosUnixMac
                    | Self::MacUnixDos
            ),
            FileFormat::Dos => matches!(
                self,
                Self::Dos
                    | Self::UnixDos
                    | Self::DosUnix
                    | Self::DosMac
                    | Self::MacDos
                    | Self::UnixDosMac
                    | Self::DosUnixMac
                    | Self::MacUnixDos
            ),
            FileFormat::Mac => matches!(
                self,
                Self::Mac
                    | Self::UnixMac
                    | Self::MacUnix
                    | Self::DosMac
                    | Self::MacDos
                    | Self::UnixDosMac
                    | Self::DosUnixMac
                    | Self::MacUnixDos
            ),
        }
    }
    pub fn is_fixed(self) -> bool {
        matches!(self, Self::Empty | Self::Unix | Self::Dos | Self::Mac)
    }
    pub fn parse(value: &OsStr) -> Result<Option<Self>, String> {
        let bytes = value.as_bytes();
        if bytes.is_empty() {
            return Ok(None);
        }
        let mut first = None;
        let mut mask = 0;
        for name in bytes
            .strip_suffix(b",")
            .unwrap_or(bytes)
            .split(|&b| b == b',')
        {
            let (format, bit) = match name {
                b"unix" => (FileFormat::Unix, 1),
                b"dos" => (FileFormat::Dos, 2),
                b"mac" => (FileFormat::Mac, 4),
                _ => return Err("fileformatsの値が無効です".into()),
            };
            first.get_or_insert(format);
            mask |= bit;
        }
        Ok(Some(match (first, mask) {
            (Some(FileFormat::Unix), 1) => Self::Unix,
            (Some(FileFormat::Dos), 2) => Self::Dos,
            (Some(FileFormat::Mac), 4) => Self::Mac,
            (Some(FileFormat::Unix), 3) => Self::UnixDos,
            (Some(FileFormat::Dos), 3) => Self::DosUnix,
            (Some(FileFormat::Unix), 5) => Self::UnixMac,
            (Some(FileFormat::Mac), 5) => Self::MacUnix,
            (Some(FileFormat::Dos), 6) => Self::DosMac,
            (Some(FileFormat::Mac), 6) => Self::MacDos,
            (Some(FileFormat::Unix), 7) => Self::UnixDosMac,
            (Some(FileFormat::Dos), 7) => Self::DosUnixMac,
            (Some(FileFormat::Mac), 7) => Self::MacUnixDos,
            _ => unreachable!("validated format names and membership"),
        }))
    }
}
