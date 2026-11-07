use rv_engine::{
    Command, InsertEntry, Key, Motion, Operator, Parse, Parser, RegisterName, Target, TextObject,
};
fn parse(keys: &str) -> Parse {
    let mut parser = Parser::default();
    let mut result = Parse::NeedMore;
    for c in keys.chars() {
        result = parser.push(if c == '\u{1b}' {
            Key::Escape
        } else {
            Key::Char(c)
        });
    }
    result
}
#[test]
fn prefixes_are_incomplete_and_complete_commands_reset_the_parser() {
    for text in ["2", "\"", "\"a", "g", "2d3", "ci"] {
        assert_eq!(parse(text), Parse::NeedMore, "{text}");
    }
    let mut parser = Parser::default();
    assert_eq!(parser.push(Key::Char('2')), Parse::NeedMore);
    assert_eq!(
        parser.push(Key::Char('w')),
        Parse::Done(Command::Move {
            motion: Motion::WordForward,
            count: Some(2)
        })
    );
    assert_eq!(
        parser.push(Key::Char('h')),
        Parse::Done(Command::Move {
            motion: Motion::Left,
            count: None
        })
    );
    assert_eq!(
        parse("0"),
        Parse::Done(Command::Move {
            motion: Motion::LineStart,
            count: None
        })
    );
    assert_eq!(
        parse("20l"),
        Parse::Done(Command::Move {
            motion: Motion::Right,
            count: Some(20)
        })
    );
}
#[test]
fn register_counts_operator_and_text_objects_are_separate_data() {
    assert_eq!(
        parse("\"a2d3w"),
        Parse::Done(Command::Operate {
            op: Operator::Delete,
            target: Target::Motion(Motion::WordForward),
            register: RegisterName::new('a'),
            count: Some(6)
        })
    );
    for (keys, op, object) in [
        ("ciw", Operator::Change, TextObject::InnerWord),
        ("yaw", Operator::Yank, TextObject::AroundWord),
        ("di\"", Operator::Delete, TextObject::InnerQuote),
        ("ya\"", Operator::Yank, TextObject::AroundQuote),
        ("ci(", Operator::Change, TextObject::InnerParen),
        ("da(", Operator::Delete, TextObject::AroundParen),
    ] {
        assert_eq!(
            parse(keys),
            Parse::Done(Command::Operate {
                op,
                target: Target::TextObject(object),
                register: None,
                count: None
            })
        );
    }
    assert_eq!(
        parse("2d3d"),
        Parse::Done(Command::Operate {
            op: Operator::Delete,
            target: Target::Line,
            register: None,
            count: Some(6)
        })
    );
    assert_eq!(
        parse("\"_3x"),
        Parse::Done(Command::DeleteChar {
            register: RegisterName::new('_'),
            count: Some(3)
        })
    );
}
#[test]
fn escape_and_invalid_prefixes_cancel_without_leaking_counts() {
    let mut parser = Parser::default();
    for c in "\"a2d".chars() {
        assert_eq!(parser.push(Key::Char(c)), Parse::NeedMore);
    }
    assert_eq!(parser.push(Key::Escape), Parse::Invalid);
    assert_eq!(
        parser.push(Key::Char('x')),
        Parse::Done(Command::DeleteChar {
            register: None,
            count: None
        })
    );
    for text in ["gX", "d?", "ci[", "\"?", "di\u{1b}"] {
        let expected = if text == "d?" {
            Parse::Done(Command::StartSearch {
                forward: false,
                op: Some(Operator::Delete),
                register: None,
                count: None,
            })
        } else {
            Parse::Invalid
        };
        assert_eq!(parse(text), expected, "{text:?}");
    }
    assert_eq!(
        parse("i"),
        Parse::Done(Command::EnterInsert {
            entry: InsertEntry::Insert,
            count: None
        })
    );
}
#[test]
fn count_limit_and_multiplication_match_reference_vim_saturation() {
    assert_eq!(
        parse("999999999999999l"),
        Parse::Done(Command::Move {
            motion: Motion::Right,
            count: Some(999_999_999)
        })
    );
    assert_eq!(
        parse("999999999d999999999w"),
        Parse::Done(Command::Operate {
            op: Operator::Delete,
            target: Target::Motion(Motion::WordForward),
            register: None,
            count: Some(999_999_999)
        })
    );
    assert_eq!(
        parse("3gg"),
        Parse::Done(Command::Move {
            motion: Motion::FirstLine,
            count: Some(3)
        })
    );
    assert_eq!(
        parse("G"),
        Parse::Done(Command::Move {
            motion: Motion::LastLine,
            count: None
        })
    );
}
#[test]
fn register_names_accept_only_the_supported_vim_register_alphabet() {
    for c in "\"0123456789-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ+*.:%#/_".chars() {
        assert_eq!(RegisterName::new(c).map(RegisterName::as_char), Some(c));
    }
    for c in ['?', '=', '\n', '日', '\u{1b}'] {
        assert_eq!(RegisterName::new(c), None);
    }
    assert_eq!(
        parse("d0"),
        Parse::Done(Command::Operate {
            op: Operator::Delete,
            target: Target::Motion(Motion::LineStart),
            register: None,
            count: None
        })
    );
}

#[test]
fn macro_execution_parses_register_counts_and_repeat_register() {
    for (text, register, count) in [("@a", 'a', None), ("3@@", '@', Some(3)), ("@+", '+', None)] {
        assert_eq!(
            parse(text),
            Parse::Done(Command::ExecuteRegister { register, count })
        );
    }
    assert_eq!(parse("q"), Parse::Done(Command::Record));
    let mut parser = Parser::default();
    assert_eq!(parser.push(Key::Char('d')), Parse::NeedMore);
    assert_eq!(parser.push(Key::Char('@')), Parse::Invalid);
    assert_eq!(
        parser.push(Key::Char('a')),
        Parse::Done(Command::EnterInsert {
            entry: InsertEntry::Append,
            count: None
        })
    );
}
#[test]
fn normal_enter_has_a_count_and_operator_enter_remains_a_linewise_motion() {
    let mut p = Parser::default();
    p.push(Key::Char('2'));
    assert_eq!(
        p.push(Key::Enter),
        Parse::Done(Command::NextLine { count: Some(2) })
    );
    p.push(Key::Char('d'));
    assert_eq!(
        p.push(Key::Enter),
        Parse::Done(Command::Operate {
            op: Operator::Delete,
            target: Target::Motion(Motion::Down),
            register: None,
            count: None
        })
    );
}

#[test]
fn uppercase_delete_uses_the_counted_line_end_operator() {
    for (alias, expanded) in [("D", "d$"), ("2D", "2d$"), ("\"a2D", "\"a2d$")] {
        assert_eq!(parse(alias), parse(expanded));
    }
}
