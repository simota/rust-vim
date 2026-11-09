// Linux canonical names from Vim 8.2.3995 mbyte.c.
// Source SHA256: 19f2d685989969e9ec8caad17b33dae76294f32ff8c20a6f171bb31dab345aa0
const CANONICAL: &[&str] = &[
    "latin1",
    "iso-8859-2",
    "iso-8859-3",
    "iso-8859-4",
    "iso-8859-5",
    "iso-8859-6",
    "iso-8859-7",
    "iso-8859-8",
    "iso-8859-9",
    "iso-8859-10",
    "iso-8859-11",
    "iso-8859-13",
    "iso-8859-14",
    "iso-8859-15",
    "koi8-r",
    "koi8-u",
    "utf-8",
    "ucs-2",
    "ucs-2le",
    "utf-16",
    "utf-16le",
    "ucs-4",
    "ucs-4le",
    "debug",
    "euc-jp",
    "sjis",
    "euc-kr",
    "euc-cn",
    "euc-tw",
    "big5",
    "cp437",
    "cp737",
    "cp775",
    "cp850",
    "cp852",
    "cp855",
    "cp857",
    "cp860",
    "cp861",
    "cp862",
    "cp863",
    "cp865",
    "cp866",
    "cp869",
    "cp874",
    "cp932",
    "cp936",
    "cp949",
    "cp950",
    "cp1250",
    "cp1251",
    "cp1253",
    "cp1254",
    "cp1255",
    "cp1256",
    "cp1257",
    "cp1258",
    "macroman",
    "dec-mcs",
    "hp-roman8",
];
const ALIASES: &[(&str, &str)] = &[
    ("ansi", "latin1"),
    ("iso-8859-1", "latin1"),
    ("latin2", "iso-8859-2"),
    ("latin3", "iso-8859-3"),
    ("latin4", "iso-8859-4"),
    ("cyrillic", "iso-8859-5"),
    ("arabic", "iso-8859-6"),
    ("greek", "iso-8859-7"),
    ("hebrew", "iso-8859-8"),
    ("latin5", "iso-8859-9"),
    ("turkish", "iso-8859-9"),
    ("latin6", "iso-8859-10"),
    ("nordic", "iso-8859-10"),
    ("thai", "iso-8859-11"),
    ("latin7", "iso-8859-13"),
    ("latin8", "iso-8859-14"),
    ("latin9", "iso-8859-15"),
    ("utf8", "utf-8"),
    ("unicode", "ucs-2"),
    ("ucs2", "ucs-2"),
    ("ucs2be", "ucs-2"),
    ("ucs-2be", "ucs-2"),
    ("ucs2le", "ucs-2le"),
    ("utf16", "utf-16"),
    ("utf16be", "utf-16"),
    ("utf-16be", "utf-16"),
    ("utf16le", "utf-16le"),
    ("ucs4", "ucs-4"),
    ("ucs4be", "ucs-4"),
    ("ucs-4be", "ucs-4"),
    ("ucs4le", "ucs-4le"),
    ("utf32", "ucs-4"),
    ("utf-32", "ucs-4"),
    ("utf32be", "ucs-4"),
    ("utf-32be", "ucs-4"),
    ("utf32le", "ucs-4le"),
    ("utf-32le", "ucs-4le"),
    ("932", "cp932"),
    ("949", "cp949"),
    ("936", "cp936"),
    ("gbk", "cp936"),
    ("950", "cp950"),
    ("eucjp", "euc-jp"),
    ("unix-jis", "euc-jp"),
    ("ujis", "euc-jp"),
    ("shift-jis", "sjis"),
    ("pck", "sjis"),
    ("euckr", "euc-kr"),
    ("5601", "euc-kr"),
    ("euccn", "euc-cn"),
    ("gb2312", "euc-cn"),
    ("euctw", "euc-tw"),
    ("japan", "euc-jp"),
    ("korea", "euc-kr"),
    ("prc", "euc-cn"),
    ("chinese", "euc-cn"),
    ("taiwan", "euc-tw"),
    ("cp950", "big5"),
    ("950", "big5"),
    ("mac", "macroman"),
    ("mac-roman", "macroman"),
];

pub(super) fn canonical(value: &str) -> String {
    let normalized = value.to_ascii_lowercase().replace('_', "-");
    if normalized == "default" {
        return "utf-8".into();
    }
    let (prefix, suffix) = if let Some(suffix) = normalized.strip_prefix("8bit-") {
        ("8bit-", suffix)
    } else if let Some(suffix) = normalized.strip_prefix("2byte-") {
        ("2byte-", suffix)
    } else {
        ("", normalized.as_str())
    };
    let mut name = suffix.to_owned();
    if name.starts_with("microsoft-cp") {
        name.drain(..10);
    }
    if name.starts_with("iso8859") {
        name.insert(3, '-');
    }
    if name.starts_with("iso-8859") && name.as_bytes().get(8) != Some(&b'-') {
        name.insert(8, '-');
    }
    if name.starts_with("latin-") {
        name.remove(5);
    }
    if CANONICAL.contains(&name.as_str()) {
        return name;
    }
    if let Some((_, target)) = ALIASES.iter().find(|(alias, _)| *alias == name) {
        return (*target).into();
    }
    format!("{prefix}{name}")
}
