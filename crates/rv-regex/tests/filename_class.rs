//! `\f` and `\F` follow 'isfname' when the caller passes it.
use rv_core::{Buffer, KeywordSet};
use rv_regex::{CompileOptions, Regex};

/// Code points 1..=255 that Vim 9.1 matches with `\f` under the default
/// Unix 'isfname' (`match(nr2char(c), '\f') == 0`).
const VIM_DEFAULT: &[u32] = &[
    35, 36, 37, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 61, 65, 66, 67, 68, 69,
    70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 95, 97, 98,
    99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117,
    118, 119, 120, 121, 122, 126, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204,
    205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 216, 217, 218, 219, 220, 221, 222, 223, 224,
    225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243,
    244, 245, 246, 248, 249, 250, 251, 252, 253, 254, 255,
];

fn matches(pattern: &str, isfname: &str, c: char) -> bool {
    let options = CompileOptions {
        filename: Some(KeywordSet::parse_isfname(isfname).unwrap()),
        ..Default::default()
    };
    let regex = Regex::compile_string(pattern, options).unwrap();
    let text = c.to_string();
    regex
        .find(&Buffer::new(text.as_str().into()).snapshot(), 0, None)
        .unwrap()
        .is_some_and(|found| found.range.start == 0)
}

#[test]
fn filename_class_matches_vim_for_latin1() {
    let isfname = "@,48-57,/,.,-,_,+,,,#,$,%,~,=";
    for code in 1..=255u32 {
        let c = char::from_u32(code).unwrap();
        if c == '\n' {
            continue;
        }
        assert_eq!(
            matches("\\f", isfname, c),
            VIM_DEFAULT.contains(&code),
            "{code}"
        );
        let digit = c.is_ascii_digit();
        assert_eq!(
            matches("\\F", isfname, c),
            VIM_DEFAULT.contains(&code) && !digit,
            "{code}"
        );
    }
    assert!(matches("\\f", "@,32", ' '));
}

#[test]
fn filename_class_includes_characters_from_u0100_as_documented() {
    for c in ['Ā', 'あ', '日', '語', '😀'] {
        assert!(matches("\\f", "@", c), "{c}");
        assert!(matches("\\F", "@", c), "{c}");
    }
}

#[test]
fn filename_class_stays_unsupported_without_isfname() {
    assert!(Regex::compile_string("\\f", CompileOptions::default()).is_err());
}
