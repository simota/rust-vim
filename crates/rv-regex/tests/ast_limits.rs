use rv_regex::parse;
#[test]
fn root_sequences_and_alternatives_obey_the_ast_depth_limit() {
    let look = format!("a{}", r"\@=".repeat(127));
    assert!(parse(&format!("{look}b")).is_err());
    assert!(parse(&format!(r"{look}\|b")).is_err());
    let mut groups = "a".to_owned();
    for _ in 0..63 {
        groups = format!(r"\%({groups}\)*");
    }
    assert!(parse(&format!("{groups}b")).is_ok());
    assert!(parse(&format!(r"{groups}b\|c")).is_err());
}
