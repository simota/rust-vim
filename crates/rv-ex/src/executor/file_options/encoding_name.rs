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

pub(super) fn canonical(value: &rv_engine::ByteText) -> rv_engine::ByteText {
    let normalized: Vec<_> = value
        .to_bytes()
        .into_iter()
        .map(|byte| {
            if byte == b'_' {
                b'-'
            } else {
                byte.to_ascii_lowercase()
            }
        })
        .collect();
    if normalized == b"default" {
        return "utf-8".into();
    }
    let (prefix, suffix) = if let Some(suffix) = normalized.strip_prefix(b"8bit-") {
        (b"8bit-".as_slice(), suffix)
    } else if let Some(suffix) = normalized.strip_prefix(b"2byte-") {
        (b"2byte-".as_slice(), suffix)
    } else {
        (b"".as_slice(), normalized.as_slice())
    };
    let mut name = suffix.to_vec();
    if name.starts_with(b"microsoft-cp") {
        name.drain(..10);
    }
    if name.starts_with(b"iso8859") {
        name.insert(3, b'-');
    }
    if name.starts_with(b"iso-8859") && name.get(8) != Some(&b'-') {
        name.insert(8, b'-');
    }
    if name.starts_with(b"latin-") {
        name.remove(5);
    }
    if CANONICAL.iter().any(|known| known.as_bytes() == name) {
        return rv_engine::ByteText::from_bytes(&name);
    }
    if let Some((_, target)) = ALIASES.iter().find(|(alias, _)| alias.as_bytes() == name) {
        return (*target).into();
    }
    rv_engine::ByteText::from_bytes(&[prefix, name.as_slice()].concat())
}
