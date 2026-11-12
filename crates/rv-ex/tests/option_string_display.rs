use rv_core::{FileFormat, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, OptionValue};
use std::{ffi::OsString, os::unix::ffi::OsStringExt, rc::Rc};
fn editor(format: FileFormat) -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let Effect::LoadFile { request, .. } = editor.open_file("display".into())[0] else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            recovery: None,
            text: "abc".into(),
            options: FileOptions {
                format,
                ..Default::default()
            },
            roundtrip_warning: false,
            meta: None,
        }),
    });
    editor
}
fn query(editor: &mut Editor, value: Vec<u8>, expected: &str) {
    let value = OptionValue::Str(OsString::from_vec(value));
    editor.set_option("shcf", value.clone()).unwrap();
    editor.execute_ex("set shcf?");
    assert_eq!(
        editor.message(),
        Some(format!("  shellcmdflag={expected}").as_str())
    );
    assert_eq!(editor.option("shcf"), Some(&value));
}
#[test]
fn option_controls_follow_the_buffer_file_format() {
    for format in [FileFormat::Unix, FileFormat::Dos, FileFormat::Mac] {
        let mut editor = editor(format);
        for byte in (1..32).chain([127]) {
            let mapped = match byte {
                10 => 0,
                13 if format == FileFormat::Mac => 10,
                other => other,
            };
            query(
                &mut editor,
                vec![b'a', byte, b'b'],
                &format!("a^{}b", char::from(mapped ^ 64)),
            );
        }
    }
}
#[test]
fn invalid_bytes_are_shown_without_losing_the_original_value() {
    let mut editor = editor(FileFormat::Unix);
    query(
        &mut editor,
        vec![0xff, 0xc0, 0x80, b'x', 0xe3, 0x81],
        "<ff>^@x<e3><81>",
    );
}
#[test]
fn option_values_translate_nonprinting_unicode_and_leading_composing_chars() {
    let mut editor = editor(FileFormat::Unix);
    query(
        &mut editor,
        "\u{301}a\u{200b}日本".as_bytes().to_vec(),
        " \u{301}a<200b>日本",
    );
    query(&mut editor, "a\u{301}".as_bytes().to_vec(), "a\u{301}");
    query(
        &mut editor,
        "a\u{180b}b\u{80}".as_bytes().to_vec(),
        "a\u{180b}b<80>",
    );
    query(&mut editor, vec![0xed, 0xa0, 0x80], "<d800>");
    query(&mut editor, "\u{180b}x".as_bytes().to_vec(), " <180b>x");
    assert_eq!(
        editor.presentation_message(),
        Some("  shellcmdflag= <180b>x")
    );
}

#[test]
fn option_query_bytes_survive_an_environment_expansion() {
    let mut editor = editor(FileFormat::Unix);
    let value = vec![0xf4, 0x90, 0x80, 0x80];
    editor
        .set_option("shcf", OptionValue::Str(OsString::from_vec(value.clone())))
        .unwrap();
    let effects = editor.execute_ex("set shcf? sh=$RV_MESSAGE shcf?");
    let Effect::ExpandOption { request, .. } = effects[0] else {
        panic!("expand")
    };
    editor.handle(Event::OptionExpanded {
        request,
        result: Ok("/bin/sh".into()),
    });
    let mut line = b"  shellcmdflag=".to_vec();
    line.extend(value);
    let mut expected = line.clone();
    expected.push(b'\n');
    expected.extend(line);
    assert_eq!(editor.message_bytes(), Some(expected.as_slice()));
}

#[test]
fn nonstandard_utf8_keeps_output_bytes_and_projects_native_screen_characters() {
    let mut editor = editor(FileFormat::Unix);
    for (value, display) in [
        (vec![0xf4, 0x90, 0x80, 0x80], "\u{fffd}"),
        (vec![0xc1, 0x81], "A"),
        (vec![0xf8, 0x88, 0x80, 0x80, 0x80], ""),
        (vec![0xfc, 0x84, 0x80, 0x80, 0x80, 0x80], ""),
        (vec![0xfc, 0x80, 0x84, 0x90, 0x80, 0x80], "\u{fffd}"),
        (vec![0xf8, 0x80, 0x80, 0x81, 0x81], "A"),
    ] {
        editor
            .set_option("shcf", OptionValue::Str(OsString::from_vec(value.clone())))
            .unwrap();
        editor.execute_ex("set shcf?");
        let mut expected = b"  shellcmdflag=".to_vec();
        expected.extend(value);
        assert_eq!(editor.message_bytes(), Some(expected.as_slice()));
        assert_eq!(
            editor.presentation_message(),
            Some(format!("  shellcmdflag={display}").as_str())
        );
    }
}

#[test]
fn paging_keeps_query_bytes_and_display_metadata_in_the_bar_tail() {
    for (value, bytes, display) in [
        (
            vec![0xf4, 0x90, 0x80, 0x80],
            b"  shellcmdflag=\xf4\x90\x80\x80".to_vec(),
            "  shellcmdflag=\u{fffd}",
        ),
        (
            "\u{301}a".as_bytes().to_vec(),
            "  shellcmdflag= \u{301}a".as_bytes().to_vec(),
            "  shellcmdflag= \u{301} a",
        ),
    ] {
        let mut editor = editor(FileFormat::Unix);
        editor
            .set_option("shcf", OptionValue::Str(OsString::from_vec(value)))
            .unwrap();
        let command = format!(":{} | set nu\r", vec!["set shcf?"; 30].join(" | "));
        for c in command.chars() {
            editor.handle(Event::Key(if c == '\r' {
                rv_engine::Key::Enter
            } else {
                rv_engine::Key::Char(c)
            }));
        }
        assert!(editor.history_output().unwrap().more());
        editor.handle(Event::Key(rv_engine::Key::Char('G')));
        let output = editor.history_output().unwrap();
        assert!(!output.more());
        let lines = output.message_lines().unwrap();
        assert_eq!(lines.len(), 30);
        for line in lines {
            assert_eq!(line.bytes(), bytes);
            assert_eq!(line.display(), display);
        }
        assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
        assert_eq!(editor.buffer().text(), "abc");
    }
}

#[test]
fn expanded_option_queries_replace_home_at_filename_boundaries_only() {
    let mut editor = editor(FileFormat::Unix);
    editor.set_home_directory(Some("/home/user".into()));
    for (value, expected) in [
        ("/home/user/tool", "~/tool"),
        ("/home/user", "~"),
        ("/home/username/tool", "/home/username/tool"),
        (" \t/home/user/a, /home/user/b", "~/a, ~/b"),
        ("/home/user\tflag", "/home/user^Iflag"),
        ("/home/user/a\t/home/user/b", "~/a^I/home/user/b"),
    ] {
        let original = OptionValue::Str(value.into());
        editor.set_option("sh", original.clone()).unwrap();
        editor.execute_ex("set sh?");
        assert_eq!(
            editor.message(),
            Some(format!("  shell={expected}").as_str())
        );
        assert_eq!(editor.option("sh"), Some(&original));
        query(
            &mut editor,
            value.as_bytes().to_vec(),
            &value.replace('\t', "^I"),
        );
    }
}

#[test]
fn query_home_metadata_preserves_bytes_and_checks_resolved_home_first() {
    let mut editor = editor(FileFormat::Unix);
    editor.set_home_directory(Some("/home".into()));
    editor.set_resolved_home_directory(Some("/home/real".into()));
    for value in [
        b"/home/real/a".to_vec(),
        b"/home/a".to_vec(),
        b"/home/real/\xff".to_vec(),
    ] {
        let original = OptionValue::Str(OsString::from_vec(value.clone()));
        editor.set_option("sh", original.clone()).unwrap();
        editor.execute_ex("set sh?");
        assert_eq!(
            editor.message(),
            Some(if value.ends_with(&[255]) {
                "  shell=~/<ff>"
            } else {
                "  shell=~/a"
            })
        );
        assert_eq!(editor.option("sh"), Some(&original));
    }
}
