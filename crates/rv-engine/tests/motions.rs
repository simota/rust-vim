use rv_core::Pos;
use rv_engine::{Editor, Event, Key};

fn marked(text: &str) -> (String, Pos) {
    let byte = text.find('|').expect("cursor marker");
    let prefix = &text[..byte];
    let pos = Pos {
        line: prefix.bytes().filter(|&b| b == b'\n').count(),
        byte: prefix.rsplit('\n').next().unwrap().len(),
    };
    (text.replacen('|', "", 1), pos)
}

fn case(before: &str, keys: &str, after: &str) {
    let (text, cursor) = marked(before);
    let mut editor = Editor::with_text(text);
    editor.set_cursor(cursor);
    for c in keys.chars() {
        editor.handle(Event::Key(if c == '\u{1b}' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
    let (text, cursor) = marked(after);
    assert_eq!(editor.buffer().text(), text, "{keys}");
    assert_eq!(editor.cursor(), (cursor.line, cursor.byte), "{keys}");
}

#[test]
fn horizontal_motions_respect_graphemes_and_line_ends() {
    case("|日本語", "l", "日|本語");
    case("日|本語", "h", "|日本語");
    case("|e\u{301}x", "l", "e\u{301}|x");
    case("|abc\ndef", "hhhh", "|abc\ndef");
    case("|abc\ndef", "llll", "ab|c\ndef");
    case("|", "lh$0^", "|");
    case("  a|bc", "0", "|  abc");
    case("|  abc", "^", "  |abc");
    case("|abc", "$", "ab|c");
}

#[test]
fn vertical_motion_preserves_desired_display_column() {
    case("abcd|ef\nx\nabcdef", "jj", "abcdef\nx\nabcd|ef");
    case("abcd|ef\nx\nabcdef", "jlj", "abcdef\nx\n|abcdef");
    case("|日a\nxyz", "lj", "日a\nxy|z");
    case("|abcdef\nx\nlonger", "$jj", "abcdef\nx\nlonge|r");
    case("|a\n\nb", "jj", "a\n\n|b");
}

#[test]
fn file_motions_move_to_first_nonblank() {
    case("a\n|  b", "gg", "|a\n  b");
    case("|a\n  b", "G", "a\n  |b");
    case("|abc", "g\u{1b}l", "a|bc");
}

#[test]
fn word_motions_cover_classes_punctuation_and_empty_lines() {
    case("|one two", "w", "one |two");
    case("|one,two", "ww", "one,|two");
    case("one t|wo", "b", "one |two");
    case("|one two", "e", "on|e two");
    case("|one two", "ee", "one tw|o");
    case("|これは漢字カタカナです", "w", "これは|漢字カタカナです");
    case("|これは漢字カタカナです", "ww", "これは漢字|カタカナです");
    case("|one\n\ntwo", "w", "one\n|\ntwo");
    case("one\n\n|two", "b", "one\n|\ntwo");
    case("|one\n\ntwo", "ee", "one\n\ntw|o");
    case("|abc  ", "w", "abc | ");
    case("|", "wbe", "|");
}

#[test]
fn word_classes_distinguish_japanese_scripts_and_symbols() {
    use rv_engine::word_class;
    assert_eq!(word_class(' '), 0);
    assert_eq!(word_class('_'), word_class('a'));
    assert_eq!(word_class('é'), word_class('a'));
    assert_ne!(word_class('!'), word_class('a'));
    assert_ne!(word_class('あ'), word_class('漢'));
    assert_ne!(word_class('漢'), word_class('カ'));
    assert_eq!(word_class('™'), word_class('😀'));
    assert_ne!(word_class('™'), word_class('。'));
}

#[test]
fn latin1_keyword_excludes_uncased_ordinals_but_includes_micro_sign() {
    assert_eq!(rv_engine::word_class('ª'), 1);
    assert_eq!(rv_engine::word_class('º'), 1);
    assert_eq!(rv_engine::word_class('µ'), 2);
    case("|aªbºcµd", "w", "a|ªbºcµd");
    case("|aªbºcµd", "ww", "aª|bºcµd");
    case("|aªbºcµd", "www", "aªb|ºcµd");
    case("|aªbºcµd", "wwww", "aªbº|cµd");
}
