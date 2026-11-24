use rust_vim::fileio::absolute_filename;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn write_executable_fixture(path: &Path, bytes: &[u8]) {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    // Parallel Command::spawn calls can inherit a parent's writable script FD
    // before exec closes it. Keep the writer in its own process to avoid ETXTBSY.
    let mut writer = Command::new("/bin/sh")
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "fixture"])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writer.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = writer.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn absolute_names_follow_existing_parents_but_preserve_missing_components() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    fs::create_dir_all(cwd.join("real/inner")).unwrap();
    std::os::unix::fs::symlink("real/inner", cwd.join("link")).unwrap();
    for (input, expected) in [
        ("file", "file"),
        ("real/file", "real/file"),
        ("missing/file", "missing/file"),
        ("real/../file", "file"),
        ("missing/../file", "missing/../file"),
        ("link/file", "real/inner/file"),
        ("link/../file", "real/file"),
        ("./file", "file"),
        ("real", "real/"),
        ("real/", "real/"),
    ] {
        assert_eq!(
            absolute_filename(Path::new(input), cwd),
            cwd.join(expected),
            "{input}"
        );
    }
    let absolute_link = cwd.join("link/file");
    assert_eq!(absolute_filename(&absolute_link, cwd), absolute_link);
    assert_eq!(
        absolute_filename(&cwd.join("link/../file"), cwd),
        cwd.join("real/file")
    );
}

#[test]
fn filename_resolution_preserves_non_utf8_bytes_and_does_not_change_cwd() {
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let before = std::env::current_dir().unwrap();
    let name = Path::new(std::ffi::OsStr::from_bytes(b"raw-\xff"));
    assert_eq!(absolute_filename(name, temp.path()), temp.path().join(name));
    assert_eq!(std::env::current_dir().unwrap(), before);
}

#[test]
fn relative_modifiers_follow_directory_boundaries_and_preserve_outside_names() {
    use rust_vim::fileio::path_modifiers;
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let cwd = home.join("work");
    fs::create_dir_all(cwd.join("real")).unwrap();
    std::os::unix::fs::symlink("real", cwd.join("link")).unwrap();
    for (name, modifiers, expected) in [
        ("", ":~", "~/work"),
        ("file", ":.", "file"),
        ("link/file", ":.", "real/file"),
        ("missing/../file", ":.", "missing/../file"),
        ("file", ":~", "~/work/file"),
        ("file", ":~:.", "file"),
        ("file", ":.:~", "~/work/file"),
        (".", ":.", "."),
        (".", ":~:.", "~/work"),
        ("~/file", ":.", "~/file"),
        ("~/work/file", ":.", "file"),
        ("real/", ":.", "real"),
        ("real/", ":p:.", "real/"),
    ] {
        let (actual, consumed) = path_modifiers(Path::new(name), modifiers, &cwd, Some(home));
        assert_eq!(
            actual.as_os_str(),
            Path::new(expected).as_os_str(),
            "{name} {modifiers}"
        );
        assert_eq!(consumed, modifiers.len());
    }
    let outside = home.with_file_name("home-other").join("file");
    assert_eq!(path_modifiers(&outside, ":~", &cwd, Some(home)).0, outside);
}

#[test]
fn path_modifiers_expand_named_homes_and_preserve_unresolved_tildes() {
    use rust_vim::fileio::{option_user_home, resolve_filename_modifiers_controlled};
    let root_home = option_user_home(std::ffi::OsStr::new("root"), Default::default())
        .unwrap()
        .unwrap();
    let mut colon = root_home.clone();
    colon.push(":x");
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    let missing = "~__rust_vim_nonexistent_login_for_filename_modifier_test__";
    fs::create_dir(cwd.join(missing)).unwrap();
    for (path, modifiers, expected) in [
        ("~root:x", ":p", PathBuf::from(colon)),
        ("~root/x", ":p:.", PathBuf::from(root_home).join("x")),
        (missing, ":p", PathBuf::from(format!("{missing}/"))),
        (missing, ":~", PathBuf::from(missing)),
        (
            &format!("{missing}/./file"),
            ":p",
            cwd.join(missing).join("file"),
        ),
        (
            &format!("{missing}/./file"),
            ":.",
            PathBuf::from(format!("{missing}/./file")),
        ),
    ] {
        let actual = resolve_filename_modifiers_controlled(
            Path::new(path),
            modifiers,
            cwd,
            Some(cwd),
            &Default::default(),
            Default::default(),
        )
        .unwrap()
        .value;
        assert_eq!(
            actual.as_os_str(),
            expected.as_os_str(),
            "{path} {modifiers}"
        );
    }
    let options = rv_engine::FilenameModifierOptions {
        filename_characters: rv_engine::FilenameCharacters::parse(std::ffi::OsStr::new(
            "@,48-57,/,.,-,_,+,,,#,$,%,~,=,:",
        ))
        .unwrap(),
        ..Default::default()
    };
    let unresolved = Path::new("~root:__rust_vim_nonexistent_login_for_filename_modifier_test__");
    let reply = resolve_filename_modifiers_controlled(
        unresolved,
        ":p",
        cwd,
        Some(cwd),
        &options,
        Default::default(),
    )
    .unwrap();
    assert_eq!(reply.value, unresolved);
    assert_eq!(reply.absolute, cwd.join(unresolved));
}

#[test]
fn unresolved_login_uses_the_requested_shell_with_literal_filename_bytes() {
    use rust_vim::fileio::resolve_filename_modifiers_controlled;
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    fs::create_dir(cwd.join("expanded")).unwrap();
    let shell = cwd.join("capture-zsh");
    write_executable_fixture(
        &shell,
        br#"#!/bin/sh
printf '%s\n' "$@" > invocation
printf '%s\0' "$PWD/expanded"
"#,
    );
    let options = rv_engine::FilenameModifierOptions {
        filename_characters: rv_engine::FilenameCharacters::parse(std::ffi::OsStr::new(
            "@,48-57,/,.,-,_,+,,,#,$,%,~,=,96",
        ))
        .unwrap(),
        shell,
        command_flag: "-c".into(),
        ..Default::default()
    };
    let modify = |path: &Path| {
        resolve_filename_modifiers_controlled(
            path,
            ":p",
            cwd,
            Some(cwd),
            &options,
            Default::default(),
        )
        .unwrap()
        .value
    };
    assert_eq!(modify(Path::new("~0/leaf")), cwd.join("expanded/leaf"));
    let invocation = cwd.join("invocation");
    assert_eq!(fs::read(&invocation).unwrap(), b"-G\n-c\nprint -N ~0\n");
    fs::remove_file(&invocation).unwrap();

    let login = format!("~__rust_vim_nonexistent_login__{}", char::from(96));
    let path = Path::new(&login);
    assert_eq!(modify(path), path);
    assert!(!invocation.exists());
}

#[test]
fn path_modifiers_stop_before_lexical_suffix_and_keep_raw_bytes() {
    use rust_vim::fileio::path_modifiers;
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let raw = temp.path().join(std::ffi::OsStr::from_bytes(b"raw-\xff"));
    let (actual, consumed) = path_modifiers(&raw, ":.:h", temp.path(), None);
    assert_eq!(actual.as_os_str().as_bytes(), b"raw-\xff");
    assert_eq!(consumed, 2);
    assert_eq!(path_modifiers(&raw, ":~", temp.path(), None).0, raw);
}

#[test]
fn modifier_reply_separates_value_from_original_absolute_identity() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = temp.path();
    let reply =
        rust_vim::fileio::resolve_filename_modifiers(Path::new("file"), ":.", cwd, Some(cwd))
            .unwrap();
    assert_eq!(reply.value, Path::new("file"));
    assert_eq!(reply.absolute, cwd.join("file"));
    assert!(
        rust_vim::fileio::resolve_filename_modifiers(Path::new("file"), ":s", cwd, None).is_err()
    );
}

#[test]
fn startup_filename_shortens_cwd_children_and_preserves_outside_names() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("file");
    assert_eq!(
        rust_vim::fileio::startup_filename(&path, temp.path()),
        Path::new("file")
    );
    assert_eq!(
        rust_vim::fileio::startup_filename(Path::new("/outside/file"), temp.path()),
        Path::new("/outside/file")
    );
}

#[test]
fn environment_preprocessing_expands_values_once_and_joins_separators() {
    use std::ffi::{OsStr, OsString};
    for (input, expected) in [
        ("$NAME/file", "dir/file"),
        ("${NAME}/file", "dir/file"),
        ("$DIR/file", "dir/file"),
        ("$NAME-tail", "dir-tail"),
        ("$OTHER", "$NAME"),
        ("${NAME", "${NAME"),
        (r"\$NAME", r"\$NAME"),
        ("$MISSING/$EMPTY", "$MISSING/$EMPTY"),
    ] {
        let output = rust_vim::fileio::expand_environment(Path::new(input), |name| {
            if name == OsStr::new("NAME") {
                Some(OsString::from("dir"))
            } else if name == OsStr::new("DIR") {
                Some(OsString::from("dir/"))
            } else if name == OsStr::new("OTHER") {
                Some(OsString::from("$NAME"))
            } else if name == OsStr::new("EMPTY") {
                Some(OsString::new())
            } else {
                None
            }
        });
        assert_eq!(
            output.as_os_str(),
            Path::new(expected).as_os_str(),
            "{input}"
        );
    }
}

#[test]
fn environment_preprocessing_keeps_raw_bytes_in_values_and_paths() {
    use std::{
        ffi::{OsStr, OsString},
        os::unix::ffi::{OsStrExt, OsStringExt},
    };
    let output =
        rust_vim::fileio::expand_environment(Path::new(OsStr::from_bytes(b"$NAME/\xfe")), |_| {
            Some(OsString::from_vec(b"dir-\xff".to_vec()))
        });
    assert_eq!(output.as_os_str().as_bytes(), b"dir-\xff/\xfe");
}

#[test]
fn unresolved_environment_routes_to_shell_without_losing_the_pattern() {
    use rust_vim::fileio::{EnvironmentExpansion, prepare_environment};
    use std::ffi::{OsStr, OsString};
    for (input, expected, shell) in [
        ("$NAME/x", "dir/x", false),
        ("$MISSING/x", "$MISSING/x", true),
        ("${EMPTY}", "${EMPTY}", true),
        (r"\$MISSING", r"\$MISSING", false),
        ("~/x", "~/x", true),
        ("$INDIRECT", "$MISSING", true),
        ("*.rs", "*.rs", false),
    ] {
        let actual = prepare_environment(Path::new(input), |name| {
            if name == OsStr::new("NAME") {
                Some(OsString::from("dir"))
            } else if name == OsStr::new("EMPTY") {
                Some(OsString::new())
            } else if name == OsStr::new("INDIRECT") {
                Some(OsString::from("$MISSING"))
            } else {
                None
            }
        });
        let expected = if shell {
            EnvironmentExpansion::Shell(Path::new(expected).into())
        } else {
            EnvironmentExpansion::Internal(Path::new(expected).into())
        };
        assert_eq!(actual, expected, "{input}");
    }
}

#[test]
fn shell_special_patterns_route_before_environment_substitution() {
    use rust_vim::fileio::{EnvironmentExpansion, prepare_filename_pattern};
    use std::ffi::OsString;
    for pattern in ["{a,a}", "x{a,{b,c}}", "'space name'", "`printf x`"] {
        let route = prepare_filename_pattern(Path::new(pattern), |_| {
            panic!("shell pattern must be forwarded unchanged")
        })
        .unwrap();
        assert_eq!(
            route,
            EnvironmentExpansion::Shell(Path::new(pattern).into())
        );
    }
    for pattern in [r"\{a,b\}", "{unclosed", "plain*.rs", "line\n{a,b}"] {
        assert_eq!(
            prepare_filename_pattern(Path::new(pattern), |_| None).unwrap(),
            EnvironmentExpansion::Internal(Path::new(pattern).into())
        );
    }
    assert_eq!(
        prepare_filename_pattern(Path::new("{a,$VALUE}"), |_| Some(OsString::from("changed")))
            .unwrap(),
        EnvironmentExpansion::Shell("{a,$VALUE}".into())
    );
    assert!(prepare_filename_pattern(Path::new("`=1+1`"), |_| None).is_err());
}

#[test]
fn filename_pipeline_combines_environment_glob_and_single_selection() {
    use std::ffi::{OsStr, OsString};
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("one.rs"), b"").unwrap();
    let reply = rust_vim::fileio::resolve_filename_pattern(
        Path::new("$RV_TEST_PATTERN"),
        temp.path(),
        Path::new("/bin/sh"),
        |name| {
            assert_eq!(name, OsStr::new("RV_TEST_PATTERN"));
            Some(OsString::from("*.rs"))
        },
    )
    .unwrap();
    assert_eq!(reply.value, Path::new("one.rs"));
    assert_eq!(reply.absolute, temp.path().join("one.rs"));
    std::fs::write(temp.path().join("two.rs"), b"").unwrap();
    assert!(
        rust_vim::fileio::resolve_filename_pattern(
            Path::new("*.rs"),
            temp.path(),
            Path::new("/bin/sh"),
            |_| None
        )
        .is_err()
    );
}
#[test]
fn environment_backtick_spaces_follow_native_escaping() {
    use std::ffi::OsString;
    let temp = tempfile::tempdir().unwrap();
    let reply = rust_vim::fileio::resolve_filename_pattern(
        Path::new("$RV_TEST_PATTERN"),
        temp.path(),
        Path::new("/bin/sh"),
        |_| Some(OsString::from("`touch injected`")),
    );
    assert!(reply.is_err());
    assert!(!temp.path().join("injected").exists());
}

#[test]
fn filename_expansion_keeps_tilde_eligible_after_a_leading_variable() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("home");
    fs::create_dir(&home).unwrap();
    let home = home.canonicalize().unwrap();
    let beneath_home = |prefix| {
        let mut path = std::ffi::OsString::from(prefix);
        path.push(home.as_os_str());
        PathBuf::from(path).join("leaf")
    };
    for (pattern, expected) in [
        ("$PREFIX~/leaf", beneath_home("prefix")),
        ("$PREFIX$SECOND~/leaf", beneath_home("prefixother")),
        ("literal$PREFIX~/leaf", PathBuf::from("literalprefix~/leaf")),
        ("$PREFIX/~/leaf", PathBuf::from("prefix/~/leaf")),
    ] {
        let expanded = rust_vim::fileio::resolve_filename_pattern(
            Path::new(pattern),
            temp.path(),
            Path::new("/bin/sh"),
            |name| match name.to_str()? {
                "PREFIX" => Some("prefix".into()),
                "SECOND" => Some("other".into()),
                "HOME" => Some(home.clone().into_os_string()),
                _ => None,
            },
        )
        .unwrap();
        assert_eq!(expanded.value, expected, "{pattern}");
    }
}

#[test]
fn cancelled_filename_pipeline_does_not_start_expansion() {
    use rust_vim::fileio::{ExpansionControl, resolve_filename_pattern_controlled};
    use std::{sync::atomic::AtomicBool, time::Duration};
    let temp = tempfile::tempdir().unwrap();
    let cancelled = AtomicBool::new(true);
    let control = ExpansionControl {
        timeout: Duration::from_secs(2),
        cancelled: &cancelled,
    };
    assert!(
        resolve_filename_pattern_controlled(
            Path::new("new*"),
            temp.path(),
            Path::new("/bin/sh"),
            |_| panic!("cancelled lookup"),
            control
        )
        .is_err()
    );
    assert!(std::fs::read_dir(temp.path()).unwrap().next().is_none());
}

#[test]
fn expired_deadline_rejects_internal_filename_candidates() {
    use rust_vim::fileio::{ExpansionControl, expand_filename_candidates_controlled};
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("candidate"), b"").unwrap();
    let cancelled = std::sync::atomic::AtomicBool::new(false);
    let result = expand_filename_candidates_controlled(
        Path::new("cand*"),
        temp.path(),
        Path::new("/bin/sh"),
        false,
        true,
        ExpansionControl {
            timeout: std::time::Duration::ZERO,
            cancelled: &cancelled,
        },
    );
    assert!(result.is_err(), "expired glob returned {result:?}");
}

#[test]
fn filename_deadline_includes_environment_preprocessing() {
    use rust_vim::fileio::{ExpansionControl, resolve_filename_pattern_controlled};
    let temp = tempfile::tempdir().unwrap();
    let cancelled = std::sync::atomic::AtomicBool::new(false);
    let result = resolve_filename_pattern_controlled(
        Path::new("$SLOW"),
        temp.path(),
        Path::new("/bin/sh"),
        |_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            Some("candidate".into())
        },
        ExpansionControl {
            timeout: std::time::Duration::from_millis(1),
            cancelled: &cancelled,
        },
    );
    assert!(result.is_err(), "preprocessing reset deadline: {result:?}");
}

#[test]
fn environment_special_patterns_use_the_normal_expansion_pipeline() {
    let temp = tempfile::tempdir().unwrap();
    for (value, expected) in [
        ("{new}", "{new}"),
        ("'new'", "'new'"),
        ("`true`", "`true`"),
        ("'new name'", "'new name'"),
        (r"new\ name", r"new\ name"),
    ] {
        let reply = rust_vim::fileio::resolve_filename_pattern(
            Path::new("$RV_TEST_PATTERN"),
            temp.path(),
            Path::new("/bin/sh"),
            |_| Some(value.into()),
        )
        .unwrap();
        assert_eq!(reply.value, Path::new(expected), "{value}");
    }
}

#[test]
fn failed_shell_falls_back_only_for_ordinary_patterns() {
    let temp = tempfile::tempdir().unwrap();
    for shell in ["/bin/false", "/missing/shell"] {
        let reply = rust_vim::fileio::resolve_filename_pattern(
            Path::new("'literal'"),
            temp.path(),
            Path::new(shell),
            |_| None,
        )
        .unwrap();
        assert_eq!(reply.value, Path::new("'literal'"));
        assert!(
            rust_vim::fileio::resolve_filename_pattern(
                Path::new("`true`"),
                temp.path(),
                Path::new(shell),
                |_| None
            )
            .is_err()
        );
    }
}

#[test]
fn ex_expansion_distinguishes_silent_command_failure_from_timeout() {
    use rust_vim::fileio::{ExpansionControl, resolve_ex_filename_pattern_controlled};
    use std::{sync::atomic::AtomicBool, time::Duration};
    let temp = tempfile::tempdir().unwrap();
    let cancelled = AtomicBool::new(false);
    assert!(
        resolve_ex_filename_pattern_controlled(
            Path::new("`false`"),
            temp.path(),
            Path::new("/bin/sh"),
            |_| None,
            ExpansionControl {
                timeout: Duration::from_secs(1),
                cancelled: &cancelled
            }
        )
        .unwrap()
        .is_none()
    );
    assert!(
        resolve_ex_filename_pattern_controlled(
            Path::new("`sleep 3`"),
            temp.path(),
            Path::new("/bin/sh"),
            |_| None,
            ExpansionControl {
                timeout: Duration::from_millis(20),
                cancelled: &cancelled
            }
        )
        .is_err()
    );
}

#[test]
fn configured_command_flags_preserve_argument_boundaries_and_raw_bytes() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, resolve_ex_filename_pattern_with_shell,
    };
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let temp = tempfile::tempdir().unwrap();
    let shell = temp.path().join("record-sh");
    write_executable_fixture(
        &shell,
        b"#!/bin/sh\nprintf '%s\\0' \"$@\" > argv\nprintf 'candidate\\n'\n",
    );
    for (flags, expected) in [
        (
            b"-c  -e".as_slice(),
            vec![b"-c".as_slice(), b"-e".as_slice()],
        ),
        (b"", vec![]),
        (b" -c", vec![b"".as_slice(), b"-c".as_slice()]),
        (b"-c\t-ef", vec![b"-c".as_slice(), b"-ef".as_slice()]),
        (
            b"-c \"a b\"",
            vec![b"-c".as_slice(), b"\"a".as_slice(), b"b\"".as_slice()],
        ),
        (b"-c \xff", vec![b"-c".as_slice(), b"\xff".as_slice()]),
    ] {
        let reply = resolve_ex_filename_pattern_with_shell(
            Path::new("`true`"),
            temp.path(),
            ExpansionShell {
                program: &shell,
                command_flag: OsStr::from_bytes(flags),
                ..ExpansionShell::from(shell.as_path())
            },
            |_| None,
            ExpansionControl::default(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(reply.value, Path::new("candidate"));
        let bytes = fs::read(temp.path().join("argv")).unwrap();
        let actual: Vec<_> = bytes
            .strip_suffix(b"\0")
            .unwrap()
            .split(|byte| *byte == 0)
            .collect();
        let mut expected = expected;
        expected.push(b"(true)");
        assert_eq!(actual, expected, "{flags:?}");
    }
}

fn quoted_shell_recorder(directory: &Path) -> std::path::PathBuf {
    let program = directory.join("quote-wrapper-sh");
    write_executable_fixture(&program, b"#!/bin/sh\nfor argument in \"$@\"; do last=$argument; done\nprintf '%s' \"$last\" > command\nexec /bin/sh \"$@\"\n");
    program
}
fn assert_quoted_temporary_output_removed(directory: &Path) {
    use std::os::unix::ffi::OsStrExt;
    let command = fs::read(directory.join("command")).unwrap();
    assert!(command.ends_with(b")"));
    let at = command.iter().rposition(|byte| *byte == b'>').unwrap() + 1;
    let output = Path::new(std::ffi::OsStr::from_bytes(&command[at..command.len() - 1]));
    assert!(
        !output.parent().unwrap().exists(),
        "temporary output survived: {output:?}"
    );
}

#[test]
fn quoted_expansion_reads_and_removes_its_temporary_output() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, resolve_ex_filename_pattern_with_shell,
    };
    let temp = tempfile::tempdir().unwrap();
    let shell = quoted_shell_recorder(temp.path());
    let reply = resolve_ex_filename_pattern_with_shell(
        Path::new("`printf candidate`"),
        temp.path(),
        ExpansionShell {
            xquote: std::ffi::OsStr::new("("),
            ..ExpansionShell::from(shell.as_path())
        },
        |_| None,
        ExpansionControl::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(reply.value, Path::new("candidate"));
    assert_quoted_temporary_output_removed(temp.path());
}

#[test]
fn cancellation_removes_the_quoted_expansion_temporary_output() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, resolve_ex_filename_pattern_with_shell,
    };
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
        time::{Duration, Instant},
    };
    let temp = tempfile::tempdir().unwrap();
    let shell = quoted_shell_recorder(temp.path());
    let directory = temp.path().to_path_buf();
    let cancelled = Arc::new(AtomicBool::new(false));
    let token = cancelled.clone();
    let worker = std::thread::spawn(move || {
        resolve_ex_filename_pattern_with_shell(
            Path::new("`touch started; sleep 3; touch finished`"),
            &directory,
            ExpansionShell {
                xquote: std::ffi::OsStr::new("("),
                ..ExpansionShell::from(shell.as_path())
            },
            |_| None,
            ExpansionControl {
                timeout: Duration::from_secs(5),
                cancelled: &token,
            },
        )
    });
    let before = Instant::now();
    while !temp.path().join("started").exists() {
        assert!(before.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(5));
    }
    cancelled.store(true, Ordering::Release);
    assert!(worker.join().unwrap().is_err());
    assert!(before.elapsed() < Duration::from_secs(2));
    assert!(!temp.path().join("finished").exists());
    assert_quoted_temporary_output_removed(temp.path());
}

#[test]
fn shell_option_parses_quoted_executable_and_extra_arguments() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, resolve_ex_filename_pattern_with_shell,
    };
    use std::ffi::OsString;
    let temp = tempfile::tempdir().unwrap();
    let executable = temp.path().join("shell with space-sh");
    write_executable_fixture(
        &executable,
        b"#!/bin/sh\nprintf '%s\\0' \"$@\" > argv\nprintf 'candidate\\n'\n",
    );
    let mut command = OsString::from("\"");
    command.push(&executable);
    command.push("\" -e \"argument with space\"");
    let command = std::path::PathBuf::from(command);
    let reply = resolve_ex_filename_pattern_with_shell(
        Path::new("`true`"),
        temp.path(),
        ExpansionShell::from(command.as_path()),
        |_| None,
        ExpansionControl::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(reply.value, Path::new("candidate"));
    assert_eq!(
        fs::read(temp.path().join("argv")).unwrap(),
        b"-e\0argument with space\0-c\0(true)\0"
    );
}

#[test]
fn empty_shell_is_an_error_even_when_flags_name_an_executable() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, resolve_ex_filename_pattern_with_shell,
    };
    let temp = tempfile::tempdir().unwrap();
    let result = resolve_ex_filename_pattern_with_shell(
        Path::new("`touch unexpected`"),
        temp.path(),
        ExpansionShell {
            command_flag: std::ffi::OsStr::new("/bin/sh -c"),
            ..ExpansionShell::from(Path::new(""))
        },
        |_| None,
        ExpansionControl::default(),
    );
    assert!(result.is_err());
    assert!(!temp.path().join("unexpected").exists());
}

#[test]
fn diagnostic_resolution_preserves_the_filename_with_an_empty_shell_warning() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, FilenameExpansion,
        resolve_ex_filename_pattern_diagnostics,
    };
    let temp = tempfile::tempdir().unwrap();
    let result = resolve_ex_filename_pattern_diagnostics(
        Path::new("'literal'"),
        temp.path(),
        ExpansionShell::from(Path::new("")),
        |_| None,
        ExpansionControl::default(),
    )
    .unwrap();
    let FilenameExpansion::Warned { path, warning } = result else {
        panic!("expected warning")
    };
    assert_eq!(path.value, Path::new("'literal'"));
    assert_eq!(path.absolute, temp.path().join("'literal'"));
    assert!(!warning.0.is_empty());
    assert!(!temp.path().join("'literal'").exists());
}

#[test]
fn expired_or_cancelled_resolution_cannot_turn_into_a_warning_success() {
    use rust_vim::fileio::{
        ExpansionControl, ExpansionShell, resolve_ex_filename_pattern_diagnostics,
    };
    use std::{sync::atomic::AtomicBool, time::Duration};
    for (cancelled, timeout) in [(true, Duration::from_secs(1)), (false, Duration::ZERO)] {
        let temp = tempfile::tempdir().unwrap();
        let cancelled = AtomicBool::new(cancelled);
        assert!(
            resolve_ex_filename_pattern_diagnostics(
                Path::new("'literal'"),
                temp.path(),
                ExpansionShell::from(Path::new("")),
                |_| None,
                ExpansionControl {
                    timeout,
                    cancelled: &cancelled
                }
            )
            .is_err()
        );
    }
}
