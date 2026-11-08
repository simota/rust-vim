pub(super) fn parse(mut argument: &str) -> Result<(rv_engine::FileIoOptions, &str), String> {
    let mut options = rv_engine::FileIoOptions::default();
    while argument.starts_with("++") {
        let end = argument.find([' ', '\t']).unwrap_or(argument.len());
        let word = &argument[2..end];
        let value = word
            .strip_prefix("ff=")
            .or_else(|| word.strip_prefix("fileformat="))
            .ok_or("この++指定にはまだ対応していません")?;
        options.format = Some(match value {
            "unix" => rv_engine::FileFormat::Unix,
            "dos" => rv_engine::FileFormat::Dos,
            "mac" => rv_engine::FileFormat::Mac,
            _ => return Err("fileformatの値が正しくありません".into()),
        });
        argument = argument[end..].trim_start_matches([' ', '\t']);
    }
    Ok((options, argument))
}
