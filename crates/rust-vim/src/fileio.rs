//! ファイルの復号・符号化と保存。
mod completion;
mod completion_ignore;
mod environment_name;
mod filename;
pub use completion::{
    FilenameCompletionCandidates, complete_filename_candidates,
    complete_filename_candidates_with_diagnostics,
};
mod filter;
mod latin1_shell;
mod shell_input;
pub(crate) use filter::{
    ControlledInput, input_conversion_diagnostic, interrupted_input_diagnostic,
    prepare_shell_io_controlled_in, prepare_shell_io_plan_in,
};
pub(crate) use shell_input::{
    ShellInput, encode as encode_shell_input, encode_controlled as encode_shell_input_controlled,
};
mod named;
mod pipe;
mod sjis;
mod unicode;
pub use filter::{
    FilterOutput, PreparedShellIo, ShellIoConfig, filter_temp_directory, prepare_filter_command,
    prepare_shell_io_command, prepare_shell_io_command_configured, prepare_shell_io_files,
    prepare_shell_io_files_in, run_filter_command, run_shell_io_command,
    run_shell_io_command_configured, run_shell_io_command_controlled,
};
pub use pipe::PipeInput;
mod option;
pub use option::{
    expand_option_environment, expand_option_environment_with_identifiers, option_user_home,
};
mod glob;
mod process;
mod registry;
pub use registry::{ExpansionLease, ExpansionRegistry};
mod shell;
pub use filename::{
    EnvironmentExpansion, FilenameExpansion, absolute_filename, expand_environment,
    match_filename_alias, path_modifiers, prepare_environment, prepare_filename_pattern,
    prepare_filename_pattern_with_identifiers, resolve_ex_filename_pattern_controlled,
    resolve_ex_filename_pattern_diagnostics,
    resolve_ex_filename_pattern_diagnostics_with_identifiers,
    resolve_ex_filename_pattern_with_options, resolve_ex_filename_pattern_with_shell,
    resolve_filename_environment, resolve_filename_modifiers,
    resolve_filename_modifiers_controlled, resolve_filename_pattern,
    resolve_filename_pattern_controlled, startup_filename,
};
pub use glob::{glob_component_matches, glob_paths, glob_paths_controlled};
pub use process::{ExpansionControl, run_expansion_process};
pub(crate) use shell::quote_shell_script;
pub use shell::{
    ExpansionShell, expand_filename_candidates, expand_filename_candidates_controlled,
    prepare_shell_command, shell_expand_paths, single_filename,
};
mod candidates;
mod forced;
mod formats;
mod recovery;
mod saving;
pub use recovery::{RecoveryStage, recover_file, recover_file_with_hook};
pub use saving::{
    SaveStage, file_write_initializes, preflight_file_write, preflight_file_write_diagnostic,
    save_file, save_file_with_hook,
};

pub(crate) fn search_glob(
    pattern: &std::path::Path,
    cwd: &std::path::Path,
    options: &rv_engine::FilenameExpansionOptions,
    control: ExpansionControl<'_>,
) -> Result<Vec<std::path::PathBuf>, rv_core::IoError> {
    use std::os::unix::ffi::OsStrExt;

    let deadline = control.start();
    let mut check = || deadline.check();
    let wildcard = glob::has_wildcard(pattern.as_os_str(), &mut check)?;
    let paths = glob::glob_paths_with_case_checked(
        pattern,
        cwd,
        glob::FilenameCase {
            wildignorecase: wildcard && options.wildignorecase,
            fileignorecase: wildcard && options.fileignorecase,
        },
        &mut check,
    )?;
    let mut ignored = completion_ignore::IgnorePatterns::from_setting(
        options.wildignore.as_bytes(),
        options.fileignorecase,
        &mut check,
    )?;
    let mut diagnostics = Vec::new();
    let mut preferred = Vec::new();
    let mut last = Vec::new();
    for path in paths {
        let short = path.as_os_str().as_bytes();
        if ignored.matches(
            &absolute_filename(&path, cwd),
            short,
            &mut diagnostics,
            &mut check,
        )? {
            continue;
        }
        if completion::matches_suffix(short, options.suffixes.as_bytes(), options.fileignorecase) {
            last.push(path);
        } else {
            preferred.push(path);
        }
    }
    if let Some(error) = diagnostics.into_iter().next() {
        return Err(rv_core::IoError(error));
    }
    preferred.extend(last);
    Ok(preferred)
}

use encoding_rs::{EUC_JP, SHIFT_JIS};
use std::{error::Error, fmt};

pub use rv_core::{Encoding, FileFormat, FileOptions};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded {
    pub empty_buffer: bool,
    pub text: rv_core::ByteText,
    pub options: FileOptions,
    pub roundtrip_warning: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodeError;
impl fmt::Display for EncodeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("文字コードで表現できない文字があります")
    }
}
impl Error for EncodeError {}

pub fn decode(bytes: &[u8]) -> Decoded {
    decode_configured(bytes, rv_engine::FileIoOptions::default())
}
pub fn decode_configured(bytes: &[u8], mut overrides: rv_engine::FileIoOptions) -> Decoded {
    let mut bom_probe_read =
        matches!(&overrides.encoding, Some(Encoding::Named(name)) if name.as_ref() == "ucs-bom");
    if matches!(&overrides.encoding, Some(Encoding::Named(name)) if name.as_ref() == "ucs-bom") {
        let detected = (!overrides.is_binary())
            .then(|| unicode::encoding_from_bom(bytes))
            .flatten();
        if detected.is_some() {
            overrides.keep_bom = false;
        }
        overrides.encoding = Some(detected.unwrap_or(Encoding::Internal));
    }
    if let Some(Encoding::Named(name)) = &overrides.encoding
        && !named::can_decode(name)
    {
        overrides.encoding = Some(Encoding::Internal);
    }
    let bad = overrides
        .bad_char
        .unwrap_or(rv_engine::BadCharBehavior::Replace(b'?'));
    let binary = overrides.is_binary();
    let mut bom = !binary && !overrides.keep_bom && bytes.starts_with(b"\xef\xbb\xbf");
    let mut format_prefix_len = None;
    let (decoded, encoding, replaced) = if binary
        && overrides
            .encoding
            .as_ref()
            .is_none_or(|enc| matches!(enc, Encoding::Utf8 | Encoding::Internal))
    {
        (
            rv_core::ByteText::from_bytes(bytes),
            overrides.encoding.clone().unwrap_or(Encoding::Internal),
            false,
        )
    } else if let Some(encoding) = overrides.encoding.clone() {
        let bom_length = if !binary && !overrides.keep_bom {
            match &encoding {
                Encoding::Utf8 | Encoding::Internal if bom => 3,
                Encoding::Named(name) => unicode::bom_length(name.as_str(), bytes),
                _ => 0,
            }
        } else {
            0
        };
        bom = bom_length > 0;
        let input = &bytes[bom_length..];
        let decoded = forced::decode(input, &encoding, bad);
        format_prefix_len = Some(decoded.format_prefix_len);
        (decoded.text, encoding, decoded.replaced)
    } else if let Some(encodings) = &overrides.encodings {
        let selected = candidates::decode(bytes, encodings, overrides.keep_bom, bad);
        bom = selected.bom;
        bom_probe_read = selected.bom_probe_read;
        format_prefix_len = Some(selected.decoded.format_prefix_len);
        (
            selected.decoded.text,
            selected.encoding,
            selected.decoded.replaced,
        )
    } else {
        let input = if bom { &bytes[3..] } else { bytes };
        let utf8 = decode_utf8(input, bom, bad);
        let utf8_replaced = utf8.as_ref().is_some_and(|(_, replaced)| *replaced);
        let (decoded, encoding) = if let Some((text, _)) = utf8 {
            (text, Encoding::Utf8)
        } else {
            bom = false;
            let input = bytes;
            if let Some(text) = SHIFT_JIS
                .decode_without_bom_handling_and_without_replacement(input)
                .filter(|text| !text.contains('\u{80}'))
            {
                (text.into_owned().into(), Encoding::Cp932)
            } else if let Some(text) = decode_euc_jp(input) {
                (text.into(), Encoding::EucJp)
            } else {
                (
                    input
                        .iter()
                        .map(|&byte| char::from(byte))
                        .collect::<String>()
                        .into(),
                    Encoding::Latin1,
                )
            }
        };
        (decoded, encoding, utf8_replaced)
    };
    let format_text = &decoded.as_str()[..format_prefix_len.unwrap_or(decoded.len())];
    let format = formats::detect(
        bytes,
        format_text,
        &encoding,
        bom,
        bad,
        &overrides,
        bom_probe_read,
    );
    let content_format = overrides
        .format
        .unwrap_or(if binary { FileFormat::Unix } else { format });
    let mut text = match content_format {
        FileFormat::Dos | FileFormat::Empty => normalize_dos(decoded),
        FileFormat::Mac => normalize_mac(decoded),
        FileFormat::Unix => decoded,
    };
    let ignored_dos_eof = !binary
        && format.is_dos()
        && (text.as_str() == "\u{1a}" || text.as_str().ends_with("\n\u{1a}"));
    if ignored_dos_eof {
        text.pop();
    }
    let ended_in_newline = text.ends_with('\n');
    if ended_in_newline {
        text.pop();
    }
    let empty_buffer = text.is_empty() && !ended_in_newline;
    let endofline =
        ended_in_newline || ignored_dos_eof || (overrides.encoding.is_some() && empty_buffer);
    let options = FileOptions {
        encoding: encoding.clone(),
        format,
        endofline,
        bom,
    };
    let roundtrip_warning = replaced
        || (!matches!(encoding, Encoding::Utf8 | Encoding::Internal)
            && match encode_output(
                &text,
                FileOptions {
                    format: if binary {
                        FileFormat::Unix
                    } else {
                        options.format
                    },
                    ..options.clone()
                },
                binary,
            ) {
                Ok(encoded) => !empty_buffer && encoded != bytes,
                Err(_) => true,
            });
    Decoded {
        empty_buffer,
        text,
        options,
        roundtrip_warning,
    }
}

fn normalize_mac(text: rv_core::ByteText) -> rv_core::ByteText {
    let mut normalized = rv_core::ByteText::from("");
    let mut start = 0;
    for (at, c) in text
        .as_str()
        .char_indices()
        .filter(|(_, c)| matches!(c, '\r' | '\n'))
    {
        normalized.push_text(&text.slice(start..at));
        normalized.push(if c == '\r' { '\n' } else { '\r' });
        start = at + 1;
    }
    normalized.push_text(&text.slice(start..text.len()));
    normalized
}
fn normalize_dos(text: rv_core::ByteText) -> rv_core::ByteText {
    if !text.has_raw_bytes() {
        return text.as_str().replace("\r\n", "\n").into();
    }
    let mut normalized = rv_core::ByteText::from("");
    let mut start = 0;
    for (at, _) in text.as_str().match_indices("\r\n") {
        normalized.push_text(&text.slice(start..at));
        normalized.push('\n');
        start = at + 2;
    }
    normalized.push_text(&text.slice(start..text.len()));
    normalized
}

fn decode_utf8(
    input: &[u8],
    bom: bool,
    bad: rv_engine::BadCharBehavior,
) -> Option<(rv_core::ByteText, bool)> {
    // Same validity rules as `str::from_utf8`, validated with SIMD where the
    // CPU supports it. Valid input is returned borrowed, so nothing extra is
    // copied before the conversion below.
    if let Some(text) =
        encoding_rs::UTF_8.decode_without_bom_handling_and_without_replacement(input)
    {
        return Some((text.as_ref().into(), false));
    }
    let mut text = rv_core::ByteText::from("");
    let mut at = 0;
    while at < input.len() {
        match std::str::from_utf8(&input[at..]) {
            Ok(rest) => {
                text.push_text(&rest.into());
                break;
            }
            Err(error) => {
                let good = error.valid_up_to();
                text.push_text(&std::str::from_utf8(&input[at..at + good]).unwrap().into());
                at += good;
                let rest = &input[at..];
                let width = match rest[0] {
                    0xc0..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf7 => 4,
                    0xf8..=0xfb => 5,
                    0xfc..=0xfd => 6,
                    _ => return None,
                };
                if rest
                    .get(..width)
                    .is_some_and(|unit| unit[1..].iter().all(|byte| (0x80..=0xbf).contains(byte)))
                {
                    text.push_bytes(&rest[..width]);
                    at += width;
                    continue;
                }
                if (at == 0 && !bom)
                    || rest.len() >= width
                    || !rest[1..].iter().all(|byte| (0x80..=0xbf).contains(byte))
                {
                    return None;
                }
                forced::append_bad(&mut text, rest, bad);
                return Some((text, bad != rv_engine::BadCharBehavior::Keep));
            }
        }
    }
    Some((text, false))
}

fn decode_euc_jp(input: &[u8]) -> Option<String> {
    let mut text = String::new();
    let mut at = 0;
    while at < input.len() {
        let first = input[at];
        if first < 0xa0 && !matches!(first, 0x8e | 0x8f) {
            text.push(char::from(first));
            at += 1;
            continue;
        }
        let length = match first {
            0x8e => 2,
            0x8f => 3,
            0xa1..=0xf4 if first != 0xad => 2,
            _ => return None,
        };
        let unit = input.get(at..at + length)?;
        match unit {
            [0xa1, 0xc1] => text.push('〜'),
            [0xa1, 0xc2] => text.push('‖'),
            [0xa1, 0xdd] => text.push('−'),
            [0xa1, 0xf1] => text.push('¢'),
            [0xa1, 0xf2] => text.push('£'),
            [0xa2, 0xcc] => text.push('¬'),
            _ => text.push_str(&EUC_JP.decode_without_bom_handling_and_without_replacement(unit)?),
        }
        at += length;
    }
    Some(text)
}

pub fn encode(
    text: impl Into<rv_core::ByteText>,
    options: FileOptions,
) -> Result<Vec<u8>, EncodeError> {
    encode_owned(text.into(), options)
}

fn encode_euc_jp(text: &str) -> Result<Vec<u8>, EncodeError> {
    use std::{collections::BTreeMap, sync::OnceLock};
    static SUPPLEMENT: OnceLock<BTreeMap<char, [u8; 3]>> = OnceLock::new();
    let (encoded, _, errors) = EUC_JP.encode(text);
    if !errors && decode_euc_jp(&encoded).as_deref() == Some(text) {
        return Ok(encoded.into_owned());
    }
    let mut output = Vec::new();
    for c in text.chars() {
        match c {
            '\u{8e}' | '\u{8f}' => return Err(EncodeError),
            '\u{80}'..='\u{9f}' => {
                output.push(c as u8);
                continue;
            }
            '¥' => {
                output.push(b'\\');
                continue;
            }
            '‾' => {
                output.push(b'~');
                continue;
            }
            '〜' => {
                output.extend_from_slice(&[0xa1, 0xc1]);
                continue;
            }
            '‖' => {
                output.extend_from_slice(&[0xa1, 0xc2]);
                continue;
            }
            '−' => {
                output.extend_from_slice(&[0xa1, 0xdd]);
                continue;
            }
            '¢' => {
                output.extend_from_slice(&[0xa1, 0xf1]);
                continue;
            }
            '£' => {
                output.extend_from_slice(&[0xa1, 0xf2]);
                continue;
            }
            '¬' => {
                output.extend_from_slice(&[0xa2, 0xcc]);
                continue;
            }
            _ => {}
        }
        let mut buffer = [0; 4];
        let source = c.encode_utf8(&mut buffer);
        let (encoded, _, errors) = EUC_JP.encode(source);
        if !errors && decode_euc_jp(&encoded).as_deref() == Some(source) {
            output.extend_from_slice(&encoded);
            continue;
        }
        let mapping = SUPPLEMENT.get_or_init(|| {
            let mut mapping = BTreeMap::new();
            for first in 0xa1..=0xfe {
                for second in 0xa1..=0xfe {
                    let unit = [0x8f, first, second];
                    if let Some(text) = decode_euc_jp(&unit) {
                        let mut chars = text.chars();
                        if let Some(c) = chars.next()
                            && chars.next().is_none()
                        {
                            mapping.entry(c).or_insert(unit);
                        }
                    }
                }
            }
            mapping
        });
        output.extend_from_slice(mapping.get(&c).ok_or(EncodeError)?);
    }
    Ok(output)
}
fn encode_owned(text: rv_core::ByteText, options: FileOptions) -> Result<Vec<u8>, EncodeError> {
    encode_output(text, options, false)
}
pub(crate) fn encode_shell_output(
    text: impl Into<rv_core::ByteText>,
    options: FileOptions,
    binary: bool,
) -> Result<Vec<u8>, EncodeError> {
    if options.encoding != Encoding::Latin1 {
        return encode_output(text, options, binary);
    }
    let bytes = encode_output(
        text,
        FileOptions {
            encoding: Encoding::Internal,
            bom: false,
            ..options
        },
        binary,
    )?;
    Ok(latin1_shell::encode(&bytes))
}

/// The caller resolves the effective format; binary independently suppresses BOM.
pub fn encode_output(
    text: impl Into<rv_core::ByteText>,
    options: FileOptions,
    binary: bool,
) -> Result<Vec<u8>, EncodeError> {
    let mut text = text.into();
    if options.endofline {
        text.push('\n');
    }
    let text = match options.format {
        FileFormat::Unix => text,
        FileFormat::Dos | FileFormat::Empty => text.replace('\n', "\r\n"),
        FileFormat::Mac => normalize_mac(text),
    };
    let mut bytes = match &options.encoding {
        Encoding::Utf8 | Encoding::Internal => text.into_bytes(),
        Encoding::Cp932 | Encoding::Ms932(_) | Encoding::Windows31j(_) => {
            if text.has_raw_bytes() || text.as_str().contains('\u{80}') {
                return Err(EncodeError);
            }
            encode_cp932(text.as_str())?
        }
        Encoding::Sjis => {
            if text.has_raw_bytes() {
                return Err(EncodeError);
            }
            sjis::encode(text.as_str())?
        }
        Encoding::EucJp => {
            if text.has_raw_bytes() || text.as_str().contains(['\u{ffe0}', '\u{ffe1}', '\u{ffe2}'])
            {
                return Err(EncodeError);
            }
            encode_euc_jp(text.as_str())?
        }
        Encoding::Named(name) => named::encode(name, &text.to_bytes())?,
        Encoding::Latin1 => encode_latin1(&text)?,
    };
    if options.bom && !binary && matches!(options.encoding, Encoding::Utf8 | Encoding::Internal) {
        let mut output = Vec::with_capacity(bytes.len() + 3);
        output.extend_from_slice(b"\xef\xbb\xbf");
        output.append(&mut bytes);
        bytes = output;
    } else if options.bom
        && !binary
        && let Encoding::Named(name) = &options.encoding
        && let Some(mut output) = unicode::bom(name.as_str())
    {
        output.append(&mut bytes);
        bytes = output;
    }
    Ok(bytes)
}

fn encode_latin1(text: &rv_core::ByteText) -> Result<Vec<u8>, EncodeError> {
    let mut output = Vec::new();
    let mut at = 0;
    while at < text.as_str().len() {
        let (value, length) = text.raw_utf8_at(at).unwrap_or_else(|| {
            let c = text.as_str()[at..].chars().next().unwrap();
            (c as u32, c.len_utf8())
        });
        output.push(u8::try_from(value).map_err(|_| EncodeError)?);
        at += length;
    }
    Ok(output)
}

fn encode_cp932(text: &str) -> Result<Vec<u8>, EncodeError> {
    let mut output = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices().filter(|(_, c)| {
        ('\u{e000}'..='\u{e757}').contains(c) || matches!(*c, '¢' | '£' | '¬' | '‖' | '〜')
    }) {
        let (bytes, _, errors) = SHIFT_JIS.encode(&text[start..at]);
        if errors {
            return Err(EncodeError);
        }
        output.extend_from_slice(&bytes);
        let alias = match c {
            '¢' => Some(0x91),
            '£' => Some(0x92),
            '¬' => Some(0xca),
            '‖' => Some(0x61),
            '〜' => Some(0x60),
            _ => None,
        };
        if let Some(trail) = alias {
            output.extend_from_slice(&[0x81, trail]);
            start = at + c.len_utf8();
            continue;
        }
        // WHATWG's encoder omits CP932's 1880 user-defined characters.
        let index = c as u32 - 0xe000;
        output.push((0xf0 + index / 188) as u8);
        let trail = index % 188;
        output.push((trail + if trail < 63 { 0x40 } else { 0x41 }) as u8);
        start = at + c.len_utf8();
    }
    let (bytes, _, errors) = SHIFT_JIS.encode(&text[start..]);
    if errors {
        return Err(EncodeError);
    }
    output.extend_from_slice(&bytes);
    Ok(output)
}
pub(crate) fn stat_file(
    path: &std::path::Path,
) -> Result<Option<rv_core::FileMeta>, rv_core::IoError> {
    saving::metadata(path)
        .map(|meta| meta.as_ref().map(saving::file_meta))
        .map_err(|error| rv_core::IoError(error.to_string()))
}

pub fn load_file(path: &std::path::Path) -> Result<rv_core::Loaded, rv_core::IoError> {
    load_file_configured(path, rv_engine::FileIoOptions::default())
}
pub fn load_file_configured(
    path: &std::path::Path,
    overrides: rv_engine::FileIoOptions,
) -> Result<rv_core::Loaded, rv_core::IoError> {
    let report = load_file_configured_report(path, overrides, || {})?;
    if let Some(diagnostic) = report.diagnostic {
        return Err(rv_core::IoError(format!(
            "{}: {}",
            path.display(),
            diagnostic.error
        )));
    }
    Ok(report.loaded)
}
fn native_read_descriptor(path: &std::path::Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str()
        .as_bytes()
        .strip_prefix(b"/dev/fd/")
        .is_some_and(|digits| {
            !digits.is_empty()
                && digits.iter().all(u8::is_ascii_digit)
                && (digits.len() > 1 || digits[0] >= b'3')
        })
}

pub fn file_read_initial_format(
    path: &std::path::Path,
    options: rv_engine::FileIoOptions,
) -> Option<FileFormat> {
    if !options.read_edit && options.binary.is_none() {
        return None;
    }
    let name = path.as_os_str().as_encoded_bytes();
    // Match Native's Linux checks before it changes the read defaults.
    if name.is_empty() || name.len() >= 4096 || file_read_preflight(path).is_some() {
        return None;
    }
    Some(options.read_default_format())
}

fn trailing_path_separator(path: &std::path::Path) -> bool {
    path.as_os_str().as_encoded_bytes().ends_with(b"/")
}

fn file_read_preflight(path: &std::path::Path) -> Option<FileReadDiagnostic> {
    if trailing_path_separator(path) {
        return Some(FileReadDiagnostic::directory());
    }
    unreadable_file_type(path, std::fs::metadata(path).ok()?.file_type())
}

fn unreadable_file_type(
    path: &std::path::Path,
    kind: std::fs::FileType,
) -> Option<FileReadDiagnostic> {
    use std::os::unix::fs::FileTypeExt;
    if kind.is_dir() {
        Some(FileReadDiagnostic::directory())
    } else if kind.is_file()
        || kind.is_fifo()
        || kind.is_socket()
        || (kind.is_char_device() && native_read_descriptor(path))
    {
        None
    } else {
        Some(FileReadDiagnostic {
            message: "is not a file",
            error: std::io::Error::other("通常ファイルではありません"),
            reports_for_read: true,
        })
    }
}
fn empty_loaded_file(overrides: rv_engine::FileIoOptions) -> (rv_core::Loaded, bool) {
    (
        rv_core::Loaded {
            readonly: false,
            text: String::new().into(),
            recovery: None,
            options: FileOptions {
                format: overrides.read_default_format(),
                encoding: overrides
                    .encoding
                    .clone()
                    .or(overrides.missing_encoding)
                    .unwrap_or(Encoding::Internal),
                ..FileOptions::default()
            },
            roundtrip_warning: false,
            meta: None,
        },
        true,
    )
}
fn missing_parent_directory(path: &std::path::Path) -> bool {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .is_some_and(|parent| {
            std::fs::metadata(parent)
                .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
        })
}

pub(crate) fn missing_startup_file(
    path: &std::path::Path,
    options: rv_engine::FileIoOptions,
) -> Option<rv_core::Loaded> {
    let error = std::fs::metadata(path).err()?;
    if trailing_path_separator(path)
        || error.kind() != std::io::ErrorKind::NotFound
        || recovery::has_candidate(path).ok()?
        || missing_parent_directory(path)
    {
        return None;
    }
    Some(empty_loaded_file(options).0)
}
// TODO(agent): DEFERRED — 起動argumentのpermission/W10と入力由来・signal/resizeの全交差を検証する。
pub(crate) fn load_startup_argument_event(
    request: rv_engine::RequestId,
    path: &std::path::Path,
    options: rv_engine::FileIoOptions,
) -> rv_engine::Event {
    if let Some(diagnostic) = file_read_preflight(path)
        && matches!(recovery::has_candidate(path), Ok(false))
    {
        return rv_engine::Event::StartupFileReadSkipped {
            request,
            diagnostic: diagnostic.message.into(),
        };
    }
    load_file_configured_event(request, path, options)
}
pub fn load_file_configured_event(
    request: rv_engine::RequestId,
    path: &std::path::Path,
    options: rv_engine::FileIoOptions,
) -> rv_engine::Event {
    load_file_configured_event_with_read_start(request, path, options, || {})
}

pub(crate) fn load_file_configured_event_with_read_start(
    request: rv_engine::RequestId,
    path: &std::path::Path,
    options: rv_engine::FileIoOptions,
    on_read_start: impl FnOnce(),
) -> rv_engine::Event {
    match load_file_configured_report(path, options, on_read_start) {
        Ok(ConfiguredFileLoad {
            loaded,
            empty_buffer,
            diagnostic: Some(diagnostic),
        }) => rv_engine::Event::FileLoadedDiagnosed {
            request,
            loaded,
            empty_buffer,
            diagnostic: diagnostic.message.into(),
            read_report: diagnostic.reports_for_read,
        },
        result => {
            let (result, empty_buffer) = match result {
                Ok(report) => (Ok(report.loaded), report.empty_buffer),
                Err(error) => (Err(error), false),
            };
            rv_engine::Event::FileLoadedConfigured {
                request,
                result,
                empty_buffer,
            }
        }
    }
}
struct ConfiguredFileLoad {
    loaded: rv_core::Loaded,
    empty_buffer: bool,
    diagnostic: Option<FileReadDiagnostic>,
}
struct FileReadDiagnostic {
    message: &'static str,
    error: std::io::Error,
    reports_for_read: bool,
}
impl FileReadDiagnostic {
    fn directory() -> Self {
        Self {
            message: "is a directory",
            error: std::io::Error::from_raw_os_error(libc::EISDIR),
            reports_for_read: true,
        }
    }
}
pub fn load_file_configured_state(
    path: &std::path::Path,
    overrides: rv_engine::FileIoOptions,
) -> Result<(rv_core::Loaded, bool), rv_core::IoError> {
    load_file_configured_report(path, overrides, || {})
        .map(|report| (report.loaded, report.empty_buffer))
}
fn load_file_configured_report(
    path: &std::path::Path,
    overrides: rv_engine::FileIoOptions,
    on_read_start: impl FnOnce(),
) -> Result<ConfiguredFileLoad, rv_core::IoError> {
    use std::io::Read;
    let mut diagnostic = None;
    let load = || -> std::io::Result<(rv_core::Loaded, bool)> {
        if let Some((recovery, bytes)) = recovery::find(path)? {
            let mut decoded = decode_configured(&bytes, overrides);
            if decoded.empty_buffer {
                decoded.options.endofline = true;
            }
            return Ok((
                rv_core::Loaded {
                    readonly: false,
                    text: decoded.text,
                    options: decoded.options,
                    roundtrip_warning: decoded.roundtrip_warning,
                    meta: Some(recovery.expected.clone()),
                    recovery: Some(recovery),
                },
                decoded.empty_buffer,
            ));
        }
        diagnostic = file_read_preflight(path);
        if diagnostic.is_some() {
            return Ok(empty_loaded_file(overrides));
        }
        let mut file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound
                        | std::io::ErrorKind::NotADirectory
                        | std::io::ErrorKind::PermissionDenied
                ) || error.raw_os_error() == Some(libc::ELOOP) =>
            {
                let mut empty = empty_loaded_file(overrides);
                if error.kind() != std::io::ErrorKind::NotFound {
                    empty.0.readonly = true;
                    diagnostic = Some(FileReadDiagnostic {
                        message: "[Permission Denied]",
                        error,
                        reports_for_read: false,
                    });
                } else if missing_parent_directory(path) {
                    diagnostic = Some(FileReadDiagnostic {
                        message: "[New DIRECTORY]",
                        error,
                        reports_for_read: false,
                    });
                }
                return Ok(empty);
            }
            Err(error) => return Err(error),
        };
        let meta = |meta: std::fs::Metadata| rv_core::FileMeta {
            modified: meta.modified().ok(),
            len: meta.len(),
        };
        let before_meta = file.metadata()?;
        diagnostic = unreadable_file_type(path, before_meta.file_type());
        if diagnostic.is_some() {
            return Ok(empty_loaded_file(overrides));
        }
        let readonly = file_readonly(path, &before_meta);
        let before = meta(before_meta);
        let mut bytes = Vec::new();
        on_read_start();
        file.read_to_end(&mut bytes)?;
        let after = meta(file.metadata()?);
        if before != after {
            return Err(std::io::Error::other(
                "読み込み中にファイルが変更されました",
            ));
        }
        let mut decoded = decode_configured(&bytes, overrides);
        if decoded.empty_buffer {
            decoded.options.endofline = true;
        }
        Ok((
            rv_core::Loaded {
                readonly,
                text: decoded.text,
                recovery: None,
                options: decoded.options,
                roundtrip_warning: decoded.roundtrip_warning,
                meta: Some(after),
            },
            decoded.empty_buffer,
        ))
    };
    let result = load();
    result
        .map(|(loaded, empty_buffer)| ConfiguredFileLoad {
            loaded,
            empty_buffer,
            diagnostic,
        })
        .map_err(|error| rv_core::IoError(format!("{}: {error}", path.display())))
}

fn file_readonly(path: &std::path::Path, metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::ffi::OsStrExt;
    if metadata.permissions().readonly() {
        return true;
    }
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())
        .expect("an opened file path cannot contain NUL");
    // SAFETY: path is a live NUL-terminated string. access only reads it.
    unsafe { libc::access(path.as_ptr(), libc::W_OK) != 0 }
}

#[cfg(test)]
mod startup_read_tests {
    use super::*;
    use rv_engine::{Event, FileIoOptions, RequestId};
    use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};

    #[test]
    fn directory_read_is_skipped_with_a_diagnostic() {
        let root = tempfile::tempdir().unwrap();
        assert!(matches!(
            load_startup_argument_event(RequestId(7), root.path(), FileIoOptions::default()),
            Event::StartupFileReadSkipped {
                request: RequestId(7),
                ..
            }
        ));
    }
    #[test]
    fn directory_read_does_not_bypass_a_recovery_candidate() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("argument");
        std::fs::create_dir(&path).unwrap();
        let backup = tempfile::Builder::new()
            .prefix(".rust-vim-backup-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in(root.path())
            .unwrap();
        std::fs::write(backup.path().join("target"), path.as_os_str().as_bytes()).unwrap();
        std::fs::write(backup.path().join("ready"), b"").unwrap();
        assert!(matches!(
            load_startup_argument_event(RequestId(7), &path, FileIoOptions::default()),
            Event::FileLoadedConfigured { result: Err(_), .. }
        ));
    }
    #[test]
    fn a_regular_startup_argument_still_uses_the_configured_reader() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("argument");
        std::fs::write(&path, b"abc\n").unwrap();
        let Event::FileLoadedConfigured {
            result: Ok(loaded),
            empty_buffer,
            ..
        } = load_startup_argument_event(RequestId(7), &path, FileIoOptions::default())
        else {
            panic!("regular read");
        };
        assert_eq!(loaded.text.as_str(), "abc");
        assert!(!empty_buffer);
    }
}

#[cfg(test)]
mod decode_utf8_tests {
    use super::decode_utf8;

    #[test]
    fn the_valid_utf8_check_accepts_exactly_what_std_accepts() {
        let mut inputs: Vec<Vec<u8>> = [
            &b""[..],
            b"plain ascii\n",
            "日本語 e\u{301} 😀\t\u{10ffff}\u{feff}".as_bytes(),
            b"\xc0\x80",         // overlong NUL
            b"\xc1\xbf",         // overlong ASCII
            b"\xe0\x80\x80",     // overlong three-byte
            b"\xed\xa0\x80",     // surrogate
            b"\xf4\x90\x80\x80", // above U+10FFFF
            b"\xf8\x88\x80\x80\x80",
            b"\xfc\x84\x80\x80\x80\x80",
            b"\xe6\x97", // truncated at the end
            b"\x80",     // lone continuation
            b"\xff\xfe",
        ]
        .iter()
        .map(|bytes| bytes.to_vec())
        .collect();
        // The same cases past the 64-byte SIMD threshold and at its edges.
        for prefix in [63, 64, 65, 200] {
            for case in inputs.clone() {
                let mut long = "あ".repeat(prefix / 3).into_bytes();
                long.resize(prefix, b'x');
                long.extend(&case);
                long.extend(b"tail");
                inputs.push(long);
            }
        }
        for input in &inputs {
            for bom in [false, true] {
                for bad in [
                    rv_engine::BadCharBehavior::Keep,
                    rv_engine::BadCharBehavior::Drop,
                    rv_engine::BadCharBehavior::Replace(b'?'),
                ] {
                    let decoded = decode_utf8(input, bom, bad);
                    if let Ok(text) = std::str::from_utf8(input) {
                        let (decoded, replaced) = decoded.expect("valid UTF-8 decodes");
                        assert_eq!(decoded.as_str(), text);
                        assert_eq!(decoded.raw_offsets().len(), 0);
                        assert!(!replaced);
                    } else {
                        // Invalid input goes through the byte-preserving fallback.
                        assert!(
                            decoded.as_ref().is_none_or(|(text, replaced)| {
                                *replaced || text.raw_offsets().len() > 0
                            }),
                            "{input:?}"
                        );
                    }
                }
            }
        }
    }
}
