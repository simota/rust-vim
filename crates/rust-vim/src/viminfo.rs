use std::{
    ffi::OsString,
    fs::OpenOptions,
    io::{self, BufRead, BufReader},
    os::unix::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
    },
    path::{Path, PathBuf},
};

const CTRL_V: u8 = 0x16;
const MAX_CONTINUATION: usize = 1_000_000;

pub(crate) fn startup_path(editor: &rv_engine::Editor, home: Option<&Path>) -> Option<PathBuf> {
    let rv_engine::OptionValue::Str(options) = editor.option("viminfo")? else {
        unreachable!("viminfo type");
    };
    let rv_engine::OptionValue::Str(file) = editor.option("viminfofile")? else {
        unreachable!("viminfofile type");
    };
    if options.is_empty() || file == "NONE" {
        return None;
    }
    let name = if file.is_empty() {
        let mut parts = options.as_bytes();
        loop {
            if let Some(name) = parts.strip_prefix(b"n") {
                break std::ffi::OsStr::from_bytes(name);
            }
            if let Some(split) = parts.iter().position(|&byte| byte == b',') {
                parts = &parts[split + 1..];
            } else {
                break std::ffi::OsStr::new("");
            }
        }
    } else {
        file.as_os_str()
    };
    if name.is_empty() {
        return home.map(|home| home.join(".viminfo"));
    }
    Some(crate::fileio::expand_environment(Path::new(name), |name| {
        std::env::var_os(name)
    }))
}

pub(crate) fn oldfiles(path: &Path) -> io::Result<Vec<PathBuf>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Ok(Vec::new());
    }
    read_oldfiles(BufReader::new(file))
}

fn read_oldfiles(input: impl BufRead) -> io::Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    let mut lines = input.split(b'\n');
    while let Some(line) = lines.next().transpose()? {
        let Some(header) = line.strip_prefix(b">") else {
            continue;
        };
        let header = header.trim_ascii_start();
        let continued;
        let name = if header.starts_with(&[CTRL_V]) && header.get(1).is_some_and(u8::is_ascii_digit)
        {
            let count = header[1..]
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let length = std::str::from_utf8(&header[1..1 + count])
                .ok()
                .and_then(|digits| digits.parse::<usize>().ok())
                .filter(|length| (2..MAX_CONTINUATION).contains(length));
            let Some(next) = lines.next().transpose()? else {
                break;
            };
            let Some(length) = length else {
                continue;
            };
            continued = next;
            &continued[1.min(continued.len())..continued.len().min(length - 1)]
        } else {
            header
        };
        result.push(PathBuf::from(OsString::from_vec(decode_name(name))));
    }
    Ok(result)
}

fn decode_name(name: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(name.len());
    let mut bytes = name.iter().copied().take_while(|&byte| byte != 0);
    while let Some(byte) = bytes.next() {
        if byte == CTRL_V {
            decoded.push(match bytes.next() {
                Some(b'n') => b'\n',
                _ => CTRL_V,
            });
        } else {
            decoded.push(byte);
        }
    }
    decoded.truncate(decoded.trim_ascii_end().len());
    decoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    #[test]
    fn mark_headers_keep_the_order_and_original_bytes() {
        let input = b"# history\r\n> \tfirst.txt  \r\n\t\"\t1\t0\n> raw\xff.txt\n> repeated\n> repeated\n> x\x16nx\x16\x16x\n";
        let names = read_oldfiles(&input[..]).unwrap();
        let names: Vec<_> = names
            .iter()
            .map(|path| path.as_os_str().as_bytes())
            .collect();
        assert_eq!(
            names,
            [
                b"first.txt".as_slice(),
                b"raw\xff.txt",
                b"repeated",
                b"repeated",
                b"x\nx\x16x"
            ]
        );
    }

    #[test]
    fn long_mark_names_consume_the_continuation_and_skip_impossible_lengths() {
        let name = vec![b'a'; 3000];
        let mut input = format!("> \u{16}{}\n<", name.len() + 3).into_bytes();
        input.extend_from_slice(&name);
        input.extend_from_slice(b"\n> \x160\n<invalid\n> second\n");
        let names = read_oldfiles(input.as_slice()).unwrap();
        assert_eq!(names[0].as_os_str().as_bytes(), name);
        assert_eq!(&names[1..], [PathBuf::from("second")]);
    }
}
