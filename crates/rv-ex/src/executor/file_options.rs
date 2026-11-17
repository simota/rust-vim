mod encoding_name;

pub(super) enum ParseError {
    InvalidArgument,
    UnsupportedRawEncoding,
}
pub(super) fn parse(
    source: &rv_engine::ByteText,
) -> Result<(rv_engine::FileIoOptions, usize), ParseError> {
    let mut argument = source.as_str();
    let mut options = rv_engine::FileIoOptions::default();
    while argument.starts_with("++") {
        if let Some((length, binary)) = crate::binary_option_prefix(argument) {
            options.binary = Some(binary);
            argument = argument[length..].trim_start_matches([' ', '\t']);
            continue;
        }
        if let Some(rest) = argument.strip_prefix("++edit") {
            options.read_edit = true;
            argument = rest.trim_start_matches([' ', '\t']);
            continue;
        }
        let end = crate::file_option_word_end(argument);
        let word = &argument[2..end];
        if let Some(value) = word
            .strip_prefix("ff=")
            .or_else(|| word.strip_prefix("fileformat="))
        {
            options.format = Some(match value {
                "unix" => rv_engine::FileFormat::Unix,
                "dos" => rv_engine::FileFormat::Dos,
                "mac" => rv_engine::FileFormat::Mac,
                _ => return Err(ParseError::InvalidArgument),
            });
        } else if let Some(value) = word
            .strip_prefix("enc=")
            .or_else(|| word.strip_prefix("encoding="))
        {
            if crate::text_part(source, value).has_raw_bytes() {
                return Err(ParseError::UnsupportedRawEncoding);
            }
            let normalized = encoding_name::canonical(value);
            let prefix = if normalized.starts_with("8bit-") {
                rv_engine::EncodingPrefix::Bit8
            } else if normalized.starts_with("2byte-") {
                rv_engine::EncodingPrefix::Byte2
            } else {
                rv_engine::EncodingPrefix::None
            };
            let name = normalized
                .strip_prefix("8bit-")
                .or_else(|| normalized.strip_prefix("2byte-"))
                .unwrap_or(&normalized);
            options.encoding = Some(match name {
                "" if value.is_empty() => rv_engine::Encoding::Internal,
                "utf-8" => rv_engine::Encoding::Utf8,
                "cp932" => rv_engine::Encoding::Cp932,
                "sjis" => rv_engine::Encoding::Sjis,
                "ms932" => rv_engine::Encoding::Ms932(prefix),
                "windows-31j" => rv_engine::Encoding::Windows31j(prefix),
                "euc-jp" => rv_engine::Encoding::EucJp,
                "latin1" => rv_engine::Encoding::Latin1,
                _ => rv_engine::Encoding::Named(normalized.into()),
            });
        } else if let Some(value) = word.strip_prefix("bad=") {
            let value = crate::text_part(source, value).to_bytes();
            options.bad_char = Some(if value.eq_ignore_ascii_case(b"keep") {
                rv_engine::BadCharBehavior::Keep
            } else if value.eq_ignore_ascii_case(b"drop") {
                rv_engine::BadCharBehavior::Drop
            } else if let [byte] = value.as_slice()
                && !matches!(byte, 0xc0..=0xfd)
            {
                rv_engine::BadCharBehavior::Replace(*byte)
            } else {
                return Err(ParseError::InvalidArgument);
            });
        } else {
            return Err(ParseError::InvalidArgument);
        }
        argument = argument[end..].trim_start_matches([' ', '\t']);
    }
    Ok((options, source.len() - argument.len()))
}
