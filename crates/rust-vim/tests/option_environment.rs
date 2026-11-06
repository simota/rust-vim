use rust_vim::fileio::{ExpansionControl, expand_option_environment};
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::{OsStrExt, OsStringExt},
};
#[test]
fn environment_expansion_is_single_pass_bounded_and_preserves_bytes() {
    for (input, expected) in [
        ("$ONE", "/one/"),
        ("${ONE}/x", "/one/x"),
        ("$NEST", "$ONE"),
        ("$EMPTY", "$EMPTY"),
        ("$MISSING", "$MISSING"),
        (r"\$ONE", r"\$ONE"),
        ("`=$ONE`", "`=$ONE`"),
        ("a,~/x", "a,/home/test/x"),
    ] {
        let value = expand_option_environment(
            OsStr::new(input),
            |name| match name.as_bytes() {
                b"ONE" => Some("/one/".into()),
                b"NEST" => Some("$ONE".into()),
                b"EMPTY" => Some("".into()),
                b"HOME" => Some("/home/test".into()),
                _ => None,
            },
            |_, _| Ok(None),
            ExpansionControl::default(),
        )
        .unwrap();
        assert_eq!(value, expected, "{input}");
    }
    let value = expand_option_environment(
        OsStr::new("$RAW"),
        |_| Some(OsString::from_vec(b"raw-\xff".to_vec())),
        |_, _| Ok(None),
        ExpansionControl::default(),
    )
    .unwrap();
    assert_eq!(value.as_bytes(), b"raw-\xff");
    let value = OsString::from("a".repeat(4096));
    assert_eq!(
        expand_option_environment(
            &value,
            |_| None,
            |_, _| Ok(None),
            ExpansionControl::default()
        )
        .unwrap()
        .len(),
        4095
    );
    let value = OsString::from("a".repeat(4097));
    assert_eq!(
        expand_option_environment(
            &value,
            |_| None,
            |_, _| Ok(None),
            ExpansionControl::default()
        )
        .unwrap(),
        value
    );
}
#[test]
fn home_lookup_and_cancelled_requests_are_controlled() {
    let value = expand_option_environment(
        OsStr::new("~test/x"),
        |_| None,
        |name, _| {
            assert_eq!(name, "test");
            Ok(Some("/home/test".into()))
        },
        ExpansionControl::default(),
    )
    .unwrap();
    assert_eq!(value, "/home/test/x");
    let cancelled = std::sync::atomic::AtomicBool::new(true);
    assert!(
        expand_option_environment(
            OsStr::new("$ONE"),
            |_| panic!("cancelled lookup"),
            |_, _| panic!("cancelled home"),
            ExpansionControl {
                cancelled: &cancelled,
                timeout: std::time::Duration::from_secs(1)
            }
        )
        .is_err()
    );
}

#[test]
fn tilde_resolves_home_links_but_dollar_home_preserves_the_environment_value() {
    let temp = tempfile::tempdir().unwrap();
    let real = temp.path().join("real");
    let link = temp.path().join("link");
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let cwd = std::env::current_dir().unwrap();
    for (input, expected) in [("~/x", real.join("x")), ("$HOME/x", link.join("x"))] {
        let value = expand_option_environment(
            OsStr::new(input),
            |name| {
                assert_eq!(name, "HOME");
                Some(link.clone().into_os_string())
            },
            |_, _| panic!("named home"),
            ExpansionControl::default(),
        )
        .unwrap();
        assert_eq!(value, expected.into_os_string());
    }
    assert_eq!(std::env::current_dir().unwrap(), cwd);
}
