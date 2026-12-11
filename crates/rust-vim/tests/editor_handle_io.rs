#![cfg(target_os = "linux")]

use rv_engine::{Editor, Event, Key};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Output};
use std::rc::Rc;

const CHILD: &str = "RV_HANDLE_IO_TEST_CASE";
const BODY: &str = "x aabaa y\n日本日本";
const CASES: [&str; 6] = [
    "linear",
    "backreference",
    "lookahead",
    "lookbehind",
    "substitute",
    "japanese-substitute",
];

fn block_descriptor_io() {
    // Linux seccomp_data.nr is the first u32; the filter stays in this child thread.
    let mut filter = vec![libc::sock_filter {
        code: (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16,
        jt: 0,
        jf: 0,
        k: 0,
    }];
    let denied = [
        libc::SYS_openat,
        libc::SYS_openat2,
        libc::SYS_read,
        libc::SYS_write,
        libc::SYS_readv,
        libc::SYS_writev,
        libc::SYS_pread64,
        libc::SYS_pwrite64,
        libc::SYS_ioctl,
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        libc::SYS_open,
    ];
    for syscall in denied {
        filter.push(libc::sock_filter {
            code: (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16,
            jt: 0,
            jf: 1,
            k: syscall as u32,
        });
        filter.push(libc::sock_filter {
            code: (libc::BPF_RET | libc::BPF_K) as u16,
            jt: 0,
            jf: 0,
            k: libc::SECCOMP_RET_TRAP,
        });
    }
    filter.push(libc::sock_filter {
        code: (libc::BPF_RET | libc::BPF_K) as u16,
        jt: 0,
        jf: 0,
        k: libc::SECCOMP_RET_ALLOW,
    });
    let program = libc::sock_fprog {
        len: filter.len() as u16,
        filter: filter.as_mut_ptr(),
    };
    // SAFETY: both prctl calls use the Linux ABI; the program and its filter
    // remain alive until the kernel has copied them. No parent thread is filtered.
    unsafe {
        assert_eq!(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0), 0);
        assert_eq!(
            libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &program),
            0
        );
    }
}

fn child(case: &str, guarded: bool) -> Output {
    let control = tempfile::NamedTempFile::new().unwrap();
    Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "cold_regex_commands_do_not_access_file_descriptors",
            "--nocapture",
        ])
        .env(CHILD, case)
        .env("RV_HANDLE_IO_TEST_GUARDED", if guarded { "1" } else { "0" })
        .env("RV_HANDLE_IO_TEST_PATH", control.path())
        // glibc can read /proc/sys/vm/overcommit_memory when trimming a heap.
        .env("MALLOC_TRIM_THRESHOLD_", "-1")
        .output()
        .unwrap()
}

fn run_guarded(case: &str) -> ! {
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: limit is a valid rlimit; only this isolated child's core dumps are disabled.
    assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) }, 0);
    let mut editor = Editor::with_text(BODY.into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let path = std::env::var_os("RV_HANDLE_IO_TEST_PATH").unwrap();
    let (keys, expected, cursor) = match case {
        "linear" => ("/日本\r", BODY, (1, 0)),
        "backreference" => ("/\\(a\\+\\)b\\1\r", BODY, (0, 2)),
        "lookahead" => ("/\\(aa\\)\\@=aa\r", BODY, (0, 2)),
        "lookbehind" => ("/a\\@<=a\r", BODY, (0, 3)),
        "substitute" => (":%s/\\(a\\+\\)b\\1/[\\1]/g\r", "x [aa] y\n日本日本", (0, 0)),
        "japanese-substitute" => (":%s/\\(日本\\)\\1/X/g\r", "x aabaa y\nX", (1, 0)),
        "deny-open" | "deny-write" => ("", BODY, (0, 0)),
        _ => panic!("unknown child case: {case}"),
    };
    if std::env::var("RV_HANDLE_IO_TEST_GUARDED").unwrap() == "1" {
        block_descriptor_io();
    }
    match case {
        "deny-open" => drop(std::fs::File::open(path).unwrap()),
        "deny-write" => {
            // SAFETY: zero bytes are read from the valid static buffer; the
            // invalid descriptor is intentional and seccomp must trap first.
            unsafe { libc::write(-1, b"".as_ptr().cast(), 0) };
        }
        _ => {}
    }
    for c in keys.chars() {
        let key = if c == '\r' { Key::Enter } else { Key::Char(c) };
        editor.handle(Event::Key(key));
    }
    assert_eq!(editor.buffer().text(), expected);
    assert_eq!(editor.cursor(), cursor);
    // SAFETY: this isolated child must exit without the test harness writing
    // its result through the descriptor guard.
    unsafe { libc::_exit(0) }
}

#[test]
fn cold_regex_commands_do_not_access_file_descriptors() {
    if let Ok(case) = std::env::var(CHILD) {
        run_guarded(&case);
    }
    for case in CASES {
        let output = child(case, false);
        assert!(
            output.status.success(),
            "unguarded {case}: {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let failures: Vec<_> = CASES
        .into_iter()
        .filter_map(|case| {
            let output = child(case, true);
            (!output.status.success()).then(|| format!("{case}: {}", output.status))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn descriptor_guard_traps_deliberate_open_and_write() {
    for case in ["deny-open", "deny-write"] {
        assert_eq!(
            child(case, true).status.signal(),
            Some(libc::SIGSYS),
            "{case}"
        );
    }
}
