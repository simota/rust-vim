pub(super) fn parse(mut argument: &str) -> Result<(rv_engine::FileIoOptions, &str), String> {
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
                _ => return Err("fileformatの値が正しくありません".into()),
            });
        } else if let Some(value) = word
            .strip_prefix("enc=")
            .or_else(|| word.strip_prefix("encoding="))
        {
            let normalized = value.to_ascii_lowercase().replace('_', "-");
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
            let name = name
                .strip_prefix("microsoft-")
                .filter(|name| name.starts_with("cp"))
                .unwrap_or(name);
            options.encoding = Some(match name {
                "" if value.is_empty() => rv_engine::Encoding::Internal,
                "utf-8" | "utf8" => rv_engine::Encoding::Utf8,
                "cp932" | "932" => rv_engine::Encoding::Cp932,
                "sjis" | "shift-jis" | "pck" => rv_engine::Encoding::Sjis,
                "ms932" => rv_engine::Encoding::Ms932(prefix),
                "windows-31j" => rv_engine::Encoding::Windows31j(prefix),
                "euc-jp" | "eucjp" | "ujis" | "unix-jis" | "japan" => rv_engine::Encoding::EucJp,
                "latin1" | "latin-1" | "ansi" | "iso-8859-1" | "iso8859-1" | "iso88591"
                | "iso-88591" => rv_engine::Encoding::Latin1,
                _ => return Err("この文字コードにはまだ対応していません".into()),
            });
        } else if let Some(value) = word.strip_prefix("bad=") {
            options.bad_char = Some(if value.eq_ignore_ascii_case("keep") {
                rv_engine::BadCharBehavior::Keep
            } else if value.eq_ignore_ascii_case("drop") {
                rv_engine::BadCharBehavior::Drop
            } else if value.len() == 1 && value.is_ascii() {
                rv_engine::BadCharBehavior::Replace(value.as_bytes()[0])
            } else {
                return Err("badの値が正しくありません".into());
            });
        } else {
            return Err("この++指定にはまだ対応していません".into());
        }
        argument = argument[end..].trim_start_matches([' ', '\t']);
    }
    Ok((options, argument))
}
