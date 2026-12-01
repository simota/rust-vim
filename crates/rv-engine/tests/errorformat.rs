//! errorformat parsing; expected values come from Vim 9.1's getqflist().
use rv_engine::quickfix::{ErrorFormat, QuickfixFs, parse_lines, split_error_lines};
use std::path::Path;

const DEFAULT_EFM: &str = r#"%*[^"]"%f"%*\D%l: %m,"%f"%*\D%l: %m,%-Gg%\?make[%*\d]: *** [%f:%l:%m,%-Gg%\?make: *** [%f:%l:%m,%-G%f:%l: (Each undeclared identifier is reported only once,%-G%f:%l: for each function it appears in.),%-GIn file included from %f:%l:%c:,%-GIn file included from %f:%l:%c\,,%-GIn file included from %f:%l:%c,%-GIn file included from %f:%l,%-G%*[ ]from %f:%l:%c,%-G%*[ ]from %f:%l:,%-G%*[ ]from %f:%l\,,%-G%*[ ]from %f:%l,%f:%l:%c:%m,%f(%l):%m,%f:%l:%m,"%f"\, line %l%*\D%c%*[^ ] %m,%D%*\a[%*\d]: Entering directory %*[`']%f',%X%*\a[%*\d]: Leaving directory %*[`']%f',%D%*\a: Entering directory %*[`']%f',%X%*\a: Leaving directory %*[`']%f',%DMaking %*\a in %f,%f|%l| %m"#;

struct Fs(&'static [&'static str]);
impl QuickfixFs for Fs {
    fn exists(&self, path: &Path) -> bool {
        let path = path.to_str().unwrap();
        self.0
            .iter()
            .any(|known| *known == path || known.starts_with(&format!("{path}/")))
    }
    fn is_dir(&self, path: &Path) -> bool {
        let path = path.to_str().unwrap();
        self.0
            .iter()
            .any(|known| known.starts_with(&format!("{path}/")))
    }
}

type Row = (
    &'static str,
    usize,
    usize,
    &'static str,
    i64,
    &'static str,
    bool,
);

fn parse(efm: &str, text: &str, fs: &Fs) -> Vec<Row> {
    let format = ErrorFormat::new(efm).unwrap();
    parse_lines(split_error_lines(text), &format, fs)
        .unwrap()
        .into_iter()
        .map(|entry| {
            let name = entry
                .filename
                .map(|name| name.to_str().unwrap().to_owned())
                .unwrap_or_default();
            let kind = if entry.kind == 0 {
                ""
            } else {
                ["E", "W"][usize::from(entry.kind == b'W')]
            };
            (
                &*Box::leak(name.into_boxed_str()),
                entry.lnum,
                entry.col,
                kind,
                entry.nr,
                &*Box::leak(entry.text.into_boxed_str()),
                entry.valid,
            )
        })
        .collect()
}

#[test]
fn default_format_follows_make_directory_messages() {
    let fs = Fs(&["a.c", "lib/util.c", "lib/sub/deep.c"]);
    let text = "make: Entering directory `lib'\nutil.c:3: error: bad\nmake[1]: Entering directory `sub'\ndeep.c:4:2: error: deeper\nutil.c:5: guess\nmake[1]: Leaving directory `sub'\nmake: Leaving directory `lib'\na.c:1: top\n";
    assert_eq!(
        parse(DEFAULT_EFM, text, &fs),
        vec![
            ("", 0, 0, "", -1, "make: Entering directory `lib'", false),
            ("lib/util.c", 3, 0, "", -1, " error: bad", true),
            ("", 0, 0, "", -1, "make[1]: Entering directory `sub'", false),
            ("lib/sub/deep.c", 4, 2, "", -1, " error: deeper", true),
            ("lib/util.c", 5, 0, "", -1, " guess", true),
            ("", 0, 0, "", -1, "make[1]: Leaving directory `sub'", false),
            ("", 0, 0, "", -1, "make: Leaving directory `lib'", false),
            ("a.c", 1, 0, "", -1, " top", true),
        ]
    );
}

#[test]
fn multi_line_format_reads_rustc_output() {
    let efm =
        "%-G,%-Gerror: aborting %.%#,%Eerror[E%n]: %m,%Wwarning: %m,%C %#--> %f:%l:%c,%-C%.%#";
    let text = "error[E0308]: mismatched types\n --> src/main.rs:2:18\n  |\n\nwarning: unused\n --> a.c:7:9\nerror: aborting due to 1 previous error\n";
    assert_eq!(
        parse(efm, text, &Fs(&[])),
        vec![
            ("src/main.rs", 2, 18, "E", 308, "mismatched types", true),
            ("a.c", 7, 9, "W", -1, "unused", true),
        ]
    );
}

#[test]
fn invalid_formats_report_vim_errors() {
    for (efm, code) in [
        ("%f:%l:%f", "E372"),
        ("%Dx%l", "E373"),
        ("%*[abc", "E374"),
        ("%*d", "E375"),
        ("%Y%m", "E376"),
        ("%f%y", "E377"),
        ("", "E378"),
    ] {
        let error = ErrorFormat::new(efm).err().unwrap();
        assert!(error.starts_with(code), "{efm}: {error}");
    }
}
