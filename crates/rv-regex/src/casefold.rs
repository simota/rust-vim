use crate::ClassItem;
#[path = "casefold_data.rs"]
mod data;

/// 固定VimのUnicode case tableで文字の対応先を取得する。
pub fn fold(character: char) -> char {
    data::FOLDS
        .binary_search_by_key(&(character as u32), |&(code, _)| code)
        .map_or(character, |index| {
            char::from_u32(data::FOLDS[index].1).expect("fixed Native scalar")
        })
}

pub(super) fn has_non_ascii_equivalent(character: char) -> bool {
    data::CLASSES
        .binary_search_by_key(&(fold(character) as u32), |&(code, _)| code)
        .ok()
        .is_some_and(|index| !data::CLASSES[index].1.is_ascii())
}

pub(super) fn literal(character: char) -> String {
    let canonical = fold(character) as u32;
    let members = data::CLASSES
        .binary_search_by_key(&canonical, |&(code, _)| code)
        .ok()
        .map(|index| data::CLASSES[index].1);
    let body = members.map_or_else(
        || crate::literal(character),
        |members| members.chars().map(crate::literal).collect(),
    );
    format!("(?-i:[{body}])")
}

pub(super) fn expand(items: &[ClassItem], ascii_only: bool) -> String {
    let contains = |character: char| {
        items.iter().any(|item| match item {
            ClassItem::Char(c) => character == *c,
            ClassItem::Range(first, last) => *first <= character && character <= *last,
            ClassItem::NativeChar(c) => c.value() == character as u32,
            ClassItem::NativeRange(a, b) => (a.value()..=b.value()).contains(&(character as u32)),
            ClassItem::Named(_) => false,
        })
    };
    let mut result = String::new();
    for &(_, members) in data::CLASSES {
        if members.chars().any(&contains) {
            for member in members.chars().filter(|c| !ascii_only || c.is_ascii()) {
                result.push_str(&crate::literal(member));
            }
        }
    }
    result
}

/// 固定VimのUnicode case tableで同値になる文字を列挙する。
pub fn case_fold_equivalents(character: char) -> impl Iterator<Item = char> {
    data::CLASSES
        .binary_search_by_key(&(fold(character) as u32), |&(code, _)| code)
        .ok()
        .map_or("", |index| data::CLASSES[index].1)
        .chars()
        .chain(std::iter::once(character))
}

#[cfg(test)]
mod tests {
    use super::data;

    #[test]
    fn fancy_backrefs_cover_native_equivalence_with_equal_byte_lengths() {
        let regex =
            crate::fancy(r"(?i)\A(?P<v>.)\k<v>\z", &crate::CompileOptions::default()).unwrap();
        for &(_, members) in data::CLASSES {
            for source in members.chars() {
                for actual in members.chars() {
                    if source.len_utf8() == actual.len_utf8() {
                        let text = format!("{source}{actual}");
                        assert!(regex.is_match(&text).unwrap(), "{source:?} / {actual:?}");
                    }
                }
            }
        }
    }
}
