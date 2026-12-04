pub(super) enum FileOptionError {
    InvalidArgument,
}
pub(super) fn parse(
    source: &rv_engine::ByteText,
) -> Result<(rv_engine::FileIoOptions, usize), FileOptionError> {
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
            options.format = match value {
                "" => None,
                "unix" => Some(rv_engine::FileFormat::Unix),
                "dos" => Some(rv_engine::FileFormat::Dos),
                "mac" => Some(rv_engine::FileFormat::Mac),
                _ => return Err(FileOptionError::InvalidArgument),
            };
        } else if let Some(value) = word
            .strip_prefix("enc=")
            .or_else(|| word.strip_prefix("encoding="))
        {
            options.encoding = Some(rv_engine::Encoding::from_name(&crate::text_part(
                source, value,
            )));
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
                return Err(FileOptionError::InvalidArgument);
            });
        } else {
            return Err(FileOptionError::InvalidArgument);
        }
        argument = argument[end..].trim_start_matches([' ', '\t']);
    }
    Ok((options, source.len() - argument.len()))
}
