use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

fn painted(pattern: &str, text: &str) -> Vec<usize> {
    let snapshot = Buffer::new(text.into()).snapshot();
    let result = Regex::compile(pattern, CompileOptions::default())
        .unwrap()
        .highlights(&snapshot, None, || false)
        .unwrap()
        .unwrap();
    (0..=snapshot.len_bytes())
        .filter(|&byte| result.contains(byte))
        .collect()
}

#[test]
fn nonempty_matches_advance_from_the_reported_end() {
    assert_eq!(painted("aa", "aaaaa"), vec![0, 1, 2, 3]);
    assert_eq!(painted(r"a\zea", "aaaa"), vec![0, 1, 2]);
    assert_eq!(painted(r"a\zsa", "aaaaa"), vec![1, 3]);
    assert_eq!(painted(r"a\zsb\zec", "abc abc"), vec![1, 5]);
}

#[test]
fn empty_matches_paint_one_unicode_character_or_the_line_end() {
    assert_eq!(painted(r"a\@=", "aéa"), vec![0, 3]);
    assert_eq!(painted(r"é\@=", "aéa"), vec![1, 2]);
    assert_eq!(painted("$", "ab\n日"), vec![2, 6]);
    assert_eq!(painted("^", "ab\n日"), vec![0, 3, 4, 5]);
    assert_eq!(painted("$", ""), vec![0]);
    assert_eq!(painted(r"a\zs", "a"), vec![1]);
}

#[test]
fn vim_highlights_the_last_line_separator_without_creating_an_extra_line() {
    assert_eq!(painted(r"\n", "ab\n\n日"), vec![2, 3, 7]);
    assert_eq!(painted(r"\n", ""), vec![0]);
    assert_eq!(painted(r"a\n", "a"), vec![0, 1]);
    assert_eq!(painted(r"\n$", "a"), vec![1]);
    assert!(painted("^$", "a").is_empty());
    assert!(painted(r"\n\zs", "a").is_empty());
}

#[test]
fn multiline_and_visual_reported_ranges_are_respected() {
    assert_eq!(painted(r"a\nb", "a\nb a\nb"), vec![0, 1, 2, 4, 5, 6]);
    let snapshot = Buffer::new("abcde".into()).snapshot();
    let map = Regex::compile(r"\%V.", CompileOptions::default())
        .unwrap()
        .highlights(&snapshot, Some(1..=3), || false)
        .unwrap()
        .unwrap();
    assert!(!map.contains(0));
    assert!((1..=3).all(|byte| map.contains(byte)));
    assert!(!map.contains(4));
}

#[test]
fn map_handles_word_boundaries_and_rejects_positions_outside_the_snapshot() {
    let snapshot = Buffer::new(format!("{}{}", "x".repeat(63), "a".repeat(70))).snapshot();
    let map = Regex::compile("a*", CompileOptions::default())
        .unwrap()
        .highlights(&snapshot, None, || false)
        .unwrap()
        .unwrap();
    // 空一致が先頭のxも塗り、連続するaとEOFも塗る。
    assert!((0..=133).all(|byte| map.contains(byte)));
    assert!(!map.contains(134));
    assert!(!map.contains(usize::MAX));
    assert!(map.intersects(62..66));
    assert!(map.intersects(133..134));
    assert!(!map.intersects(134..usize::MAX));
    assert!(!map.intersects(10..10));
}

#[test]
fn partial_words_do_not_color_neighboring_bits() {
    let mut text = "x".repeat(200).into_bytes();
    for range in [1..63, 64..65, 66..128, 130..199] {
        text[range].fill(b'a');
    }
    let text = String::from_utf8(text).unwrap();
    let snapshot = Buffer::new(text.clone()).snapshot();
    let map = Regex::compile("a*", CompileOptions::default())
        .unwrap()
        .highlights(&snapshot, None, || false)
        .unwrap()
        .unwrap();
    // 非emptyの検索で区間ごとのmaskを独立に検査する。
    assert!(map.contains(200));
    let map = Regex::compile(r"a\+", CompileOptions::default())
        .unwrap()
        .highlights(&snapshot, None, || false)
        .unwrap()
        .unwrap();
    for start in 0..=201 {
        assert_eq!(
            map.contains(start),
            text.as_bytes().get(start) == Some(&b'a')
        );
        for end in start..=201 {
            let expected = text.as_bytes()[start.min(200)..end.min(200)].contains(&b'a');
            assert_eq!(map.intersects(start..end), expected, "{start}..{end}");
        }
    }
}

#[test]
fn cancellation_never_publishes_partial_matches() {
    let snapshot = Buffer::new("a".repeat(500)).snapshot();
    let re = Regex::compile("a", CompileOptions::default()).unwrap();
    assert!(re.highlights(&snapshot, None, || true).unwrap().is_none());
    let mut checks = 0;
    assert!(
        re.highlights(&snapshot, None, || {
            checks += 1;
            checks >= 10
        })
        .unwrap()
        .is_none()
    );
    assert_eq!(checks, 10);
    let map = re.highlights(&snapshot, None, || false).unwrap().unwrap();
    assert!((0..500).all(|byte| map.contains(byte)));
    assert!(!map.contains(500));
}

#[test]
fn search_errors_are_returned_instead_of_partial_highlights() {
    let snapshot = Buffer::new(format!("{}b", "a".repeat(100))).snapshot();
    let re = Regex::compile(
        r"\(a\+\)\+\1$",
        CompileOptions {
            backtrack_limit: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(re.highlights(&snapshot, None, || false).is_err());
}

#[test]
fn highlight_storage_is_bounded_by_snapshot_bytes_not_match_count() {
    let snapshot = Buffer::new("a".repeat(100_000)).snapshot();
    let map = Regex::compile(".", CompileOptions::default())
        .unwrap()
        .highlights(&snapshot, None, || false)
        .unwrap()
        .unwrap();
    assert_eq!(map.storage_bytes(), 100_001usize.div_ceil(64) * 8);
    assert!(map.contains(99_999));
    assert!(!map.contains(100_000));
}

#[test]
fn visible_highlights_use_absolute_offsets_and_clip_matches_at_both_bounds() {
    let prefix = "x".repeat(67);
    let snapshot = Buffer::new(format!("{prefix}a\nb\nc")).snapshot();
    let map = Regex::compile(r"a\nb\nc", CompileOptions::default())
        .unwrap()
        .highlights_in_lines(&snapshot, 69..71, None, false, || false)
        .unwrap()
        .unwrap();
    assert_eq!(map.storage_bytes(), 8);
    assert!(!map.intersects(0..69));
    assert!(map.contains(69));
    assert!(map.intersects(68..71));
    assert!(!map.intersects(71..usize::MAX));
}

#[test]
fn visible_highlights_keep_the_virtual_final_newline() {
    let snapshot = Buffer::new("a\n日".into()).snapshot();
    let map = Regex::compile("$", CompileOptions::default())
        .unwrap()
        .highlights_in_lines(&snapshot, 2..snapshot.len_bytes() + 1, None, false, || {
            false
        })
        .unwrap()
        .unwrap();
    assert!(!map.contains(1));
    assert!(map.contains(snapshot.len_bytes()));
}
