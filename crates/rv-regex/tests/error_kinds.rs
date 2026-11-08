use rv_regex::{Error, ParseErrorKind, parse};
#[test]
fn malformed_patterns_are_distinct_from_explicitly_unsupported_patterns() {
    for pattern in [r"\(", r"[z-a]", r"\%Q", r"\zQ", r"a\@Q"] {
        assert!(
            matches!(
                parse(pattern),
                Err(Error::Parse {
                    kind: ParseErrorKind::Invalid,
                    ..
                })
            ),
            "{pattern}"
        );
    }
    for pattern in [r"\%d65", r"[\d65]", r"\k", r"\&"] {
        assert!(
            matches!(
                parse(pattern),
                Err(Error::Parse {
                    kind: ParseErrorKind::Unsupported,
                    ..
                })
            ),
            "{pattern}"
        );
    }
}
#[test]
fn depth_limit_does_not_pretend_to_be_invalid_native_syntax() {
    let captures = format!("{}a{}", r"\(".repeat(129), r"\)".repeat(129));
    assert!(matches!(
        parse(&captures),
        Err(Error::Parse {
            kind: ParseErrorKind::Invalid,
            ..
        })
    ));
    let pattern = format!("{}a{}", r"\%(".repeat(129), r"\)".repeat(129));
    assert!(matches!(
        parse(&pattern),
        Err(Error::Parse {
            kind: ParseErrorKind::Limit,
            ..
        })
    ));
}
#[test]
fn public_string_parser_preserves_string_newlines_for_the_fuzz_entrypoint() {
    use rv_regex::{ClassItem, Expr, parse_string};
    assert!(matches!(parse("\n").unwrap().expr, Expr::Literal('\0')));
    assert!(matches!(
        parse_string("\n").unwrap().expr,
        Expr::Literal('\n')
    ));
    assert!(
        matches!(parse_string(r"[\n]").unwrap().expr, Expr::Class {items,newline:false,..} if items==vec![ClassItem::Char('\n')])
    );
}
#[test]
fn native_posix_extensions_are_unsupported_and_never_recoverable_syntax_errors() {
    for name in [
        "ident",
        "keyword",
        "fname",
        "tab",
        "escape",
        "return",
        "backspace",
    ] {
        let pattern = format!("[[:{name}:]]");
        assert!(
            matches!(
                rv_regex::parse_string(&pattern),
                Err(Error::Parse {
                    kind: ParseErrorKind::Unsupported,
                    ..
                })
            ),
            "{name}"
        );
    }
    assert!(matches!(
        rv_regex::parse_string("[[:notaclass:]]"),
        Err(Error::Parse {
            kind: ParseErrorKind::Invalid,
            ..
        })
    ));
}
