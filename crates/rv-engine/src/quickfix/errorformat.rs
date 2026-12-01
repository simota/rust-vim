//! `errorformat` parsing, ported from Vim's quickfix.c (`efm_to_regpat`,
//! `qf_parse_line` and the directory/file stacks). Pure apart from the file
//! system questions Vim asks while parsing, which go through [`QuickfixFs`].

use std::path::{Path, PathBuf};

/// The file system questions Vim's parser asks (`mch_getperm`, `mch_isdir`,
/// `expand_env`). Relative paths are relative to the editor's directory.
pub trait QuickfixFs {
    fn exists(&self, path: &Path) -> bool;
    fn is_dir(&self, path: &Path) -> bool;
    /// Expand `~` and `$VAR` like Vim's `expand_env()`.
    fn expand_env(&self, name: &str) -> String {
        name.to_owned()
    }
}

/// One quickfix entry as Vim's `qfline_T` holds it before the file name is
/// turned into a buffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuickfixEntry {
    /// File name as Vim passes it to `buflist_new()` (directory joined).
    pub filename: Option<PathBuf>,
    pub module: String,
    pub lnum: usize,
    pub end_lnum: usize,
    pub col: usize,
    pub end_col: usize,
    pub vcol: bool,
    /// Search pattern from `%s` (`^\V...\$`), empty when none.
    pub pattern: String,
    pub nr: i64,
    /// Type character (`E`, `W`, ...) or 0.
    pub kind: u8,
    pub text: String,
    pub valid: bool,
}

const PATTERNS: [(char, &str); 13] = [
    ('f', ".\\+"),
    ('n', "\\d\\+"),
    ('l', "\\d\\+"),
    ('e', "\\d\\+"),
    ('c', "\\d\\+"),
    ('k', "\\d\\+"),
    ('t', "."),
    ('m', ".\\+"),
    ('r', ".*"),
    ('p', "[-\t .]*"),
    ('v', "\\d\\+"),
    ('s', ".\\+"),
    ('o', ".\\+"),
];
const F: usize = 0;
const N: usize = 1;
const L: usize = 2;
const E: usize = 3;
const C: usize = 4;
const K: usize = 5;
const T: usize = 6;
const M: usize = 7;
const R: usize = 8;
const P: usize = 9;
const V: usize = 10;
const S: usize = 11;
const O: usize = 12;

struct Format {
    prefix: char,
    flags: char,
    addr: [usize; 13],
    conthere: bool,
    regex: rv_regex::Regex,
}

/// A compiled `errorformat`.
pub struct ErrorFormat {
    formats: Vec<Format>,
}

impl ErrorFormat {
    /// Default Unix 'isfname'.
    pub const DEFAULT_ISFNAME: &'static str = "@,48-57,/,.,-,_,+,,,#,$,%,~,=";

    pub fn new(efm: &str) -> Result<Self, String> {
        Self::with_isfname(efm, Self::DEFAULT_ISFNAME)
    }

    /// Compile `efm`; `\f` in the generated patterns follows `isfname`.
    pub fn with_isfname(efm: &str, isfname: &str) -> Result<Self, String> {
        let filename = rv_core::KeywordSet::parse_isfname(isfname).ok();
        let chars: Vec<char> = efm.chars().collect();
        let mut formats = Vec::new();
        let mut at = 0;
        while at < chars.len() {
            let mut len = 0;
            while at + len < chars.len() && chars[at + len] != ',' {
                if chars[at + len] == '\\' && at + len + 1 < chars.len() {
                    len += 1;
                }
                len += 1;
            }
            formats.push(format(&chars[at..at + len], filename)?);
            at += len;
            // skip_to_option_part(): the comma, then blanks.
            if at < chars.len() && chars[at] == ',' {
                at += 1;
            }
            while at < chars.len() && chars[at] == ' ' {
                at += 1;
            }
        }
        if formats.is_empty() {
            return Err("E378: 'errorformat' contains no pattern".into());
        }
        Ok(Self { formats })
    }
}

fn format(efm: &[char], filename: Option<rv_core::KeywordSet>) -> Result<Format, String> {
    let mut prefix = '\0';
    let mut flags = '\0';
    let mut addr = [0; 13];
    let mut conthere = false;
    let mut round = 0;
    let mut regpat = String::from("^");
    let len = efm.len();
    let mut i = 0;
    while i < len {
        if efm[i] == '%' {
            i += 1;
            let c = efm.get(i).copied().unwrap_or('\0');
            if let Some(idx) = PATTERNS.iter().position(|&(conv, _)| conv == c) {
                if addr[idx] != 0 {
                    return Err(format!("E372: Too many %{c} in format string"));
                }
                if (idx != 0 && idx < R && "DXOPQ".contains(prefix))
                    || (idx == R && !"OPQ".contains(prefix))
                {
                    return Err(format!("E373: Unexpected %{c} in format string"));
                }
                round += 1;
                addr[idx] = round;
                regpat.push_str("\\(");
                let next = efm.get(i + 1).copied();
                if c == 'f' && next.is_some() {
                    if next != Some('\\') && next != Some('%') {
                        regpat.push_str(".\\{-1,}");
                    } else {
                        regpat.push_str("\\f\\+");
                    }
                } else {
                    regpat.push_str(PATTERNS[idx].1);
                }
                regpat.push_str("\\)");
            } else if c == '*' {
                i += 1;
                let c = efm.get(i).copied().unwrap_or('\0');
                if c == '[' || c == '\\' {
                    regpat.push(c);
                    if c == '[' {
                        if efm.get(i + 1) == Some(&'^') {
                            i += 1;
                            regpat.push('^');
                        }
                        if i < len {
                            i += 1;
                            regpat.extend(efm.get(i)); // could be ']'
                            loop {
                                if i >= len {
                                    return Err("E374: Missing ] in format string".into());
                                }
                                i += 1;
                                match efm.get(i) {
                                    Some(&c) => {
                                        regpat.push(c);
                                        if c == ']' {
                                            break;
                                        }
                                    }
                                    None => {
                                        return Err("E374: Missing ] in format string".into());
                                    }
                                }
                            }
                        }
                    } else if i < len {
                        i += 1;
                        regpat.extend(efm.get(i));
                    }
                    regpat.push_str("\\+");
                } else {
                    return Err(format!("E375: Unsupported %{c} in format string"));
                }
            } else if "%\\.^$~[".contains(c) && c != '\0' {
                regpat.push(c);
            } else if c == '#' {
                regpat.push('*');
            } else if c == '>' {
                conthere = true;
            } else if i == 1 {
                let mut c = c;
                if c == '+' || c == '-' {
                    flags = c;
                    i += 1;
                    c = efm.get(i).copied().unwrap_or('\0');
                }
                if c != '\0' && "DXAEWINCZGOPQ".contains(c) {
                    prefix = c;
                } else {
                    return Err(format!("E376: Invalid %{c} in format string prefix"));
                }
            } else {
                return Err(format!("E377: Invalid %{c} in format string"));
            }
        } else {
            let mut c = efm[i];
            if c == '\\' && i + 1 < len {
                i += 1;
                c = efm[i];
            } else if ".*^$~[".contains(c) {
                regpat.push('\\');
            }
            regpat.push(c);
        }
        i += 1;
    }
    regpat.push('$');
    let regex = rv_regex::Regex::compile_string(
        &regpat,
        rv_regex::CompileOptions {
            ignore_case: true,
            filename,
            ..Default::default()
        },
    )
    .map_err(|error| {
        error
            .native_message()
            .map(str::to_owned)
            .unwrap_or_else(|| error.to_string())
    })?;
    Ok(Format {
        prefix,
        flags,
        addr,
        conthere,
        regex,
    })
}

#[derive(Default)]
struct Fields {
    namebuf: String,
    module: String,
    errmsg: String,
    lnum: usize,
    end_lnum: usize,
    col: usize,
    end_col: usize,
    use_viscol: bool,
    pattern: String,
    enr: i64,
    kind: u8,
    valid: bool,
}

enum Status {
    Ok,
    Fail,
    Ignore,
}

struct Parser<'a> {
    efm: &'a ErrorFormat,
    fs: &'a dyn QuickfixFs,
    entries: Vec<QuickfixEntry>,
    directory: Option<String>,
    currfile: Option<String>,
    dir_stack: Vec<String>,
    file_stack: Vec<String>,
    multiline: bool,
    multiignore: bool,
    multiscan: bool,
    fmt_start: Option<usize>,
}

/// Parse `lines` (without their newlines) like Vim's `qf_init_ext()`.
pub fn parse_lines<'l>(
    lines: impl IntoIterator<Item = &'l str>,
    efm: &ErrorFormat,
    fs: &dyn QuickfixFs,
) -> Result<Vec<QuickfixEntry>, String> {
    let mut parser = Parser {
        efm,
        fs,
        entries: Vec::new(),
        directory: None,
        currfile: None,
        dir_stack: Vec::new(),
        file_stack: Vec::new(),
        multiline: false,
        multiignore: false,
        multiscan: false,
        fmt_start: None,
    };
    let mut fields = Fields::default();
    for line in lines {
        match parser.parse_line(line, &mut fields)? {
            Status::Ok => parser.add_entry(&fields),
            Status::Ignore => {}
            Status::Fail => return Err(String::new()),
        }
    }
    Ok(parser.entries)
}

/// Split error file bytes into lines like `qf_get_next_file_line()`: only
/// the newline is removed, a carriage return stays on Unix.
pub fn split_error_lines(text: &str) -> impl Iterator<Item = &str> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let body = text.strip_suffix('\n').unwrap_or(text);
    let empty = text.is_empty();
    body.split('\n').filter(move |_| !empty)
}

fn atoi(text: &str) -> i64 {
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(i64::MAX)
}

fn is_printable(byte: u8) -> bool {
    byte >= 0x20 && byte != 0x7f && !(0x80..0xa0).contains(&byte)
}

impl Parser<'_> {
    fn parse_line(&mut self, line: &str, fields: &mut Fields) -> Result<Status, String> {
        let mut line = line.to_owned();
        loop {
            let mut index = self.fmt_start.take().unwrap_or(0);
            fields.valid = true;
            let mut found = None;
            let mut tail = None;
            while index < self.efm.formats.len() {
                let format = &self.efm.formats[index];
                match self.get_fields(&line, format, fields, &mut tail) {
                    Status::Ok => {
                        found = Some(index);
                        break;
                    }
                    _ => index += 1,
                }
            }
            self.multiscan = false;
            let prefix = found.map(|index| self.efm.formats[index].prefix);
            if found.is_none() || matches!(prefix, Some('D' | 'X')) {
                if found.is_some() {
                    if prefix == Some('D') {
                        if fields.namebuf.is_empty() {
                            return Err("E379: Missing or empty directory name".into());
                        }
                        let name = fields.namebuf.clone();
                        self.directory = self.push_dir(&name, false);
                        if self.directory.is_none() {
                            return Err("E379: Missing or empty directory name".into());
                        }
                    } else {
                        self.directory = pop_dir(&mut self.dir_stack);
                    }
                }
                fields.namebuf.clear();
                fields.lnum = 0;
                fields.valid = false;
                fields.errmsg = line.clone();
                if found.is_none() {
                    self.multiline = false;
                    self.multiignore = false;
                }
                return Ok(Status::Ok);
            }
            let index = found.expect("matched format");
            let format = &self.efm.formats[index];
            let (prefix, flags) = (format.prefix, format.flags);
            if format.conthere {
                self.fmt_start = Some(index);
            }
            if "AEWIN".contains(prefix) && prefix != '\0' {
                self.multiline = true;
                self.multiignore = false;
            } else if prefix == 'C' || prefix == 'Z' {
                return self.parse_multiline(prefix, fields);
            } else if "OPQ".contains(prefix) && prefix != '\0' {
                fields.valid = false;
                if fields.namebuf.is_empty() || self.fs.exists(Path::new(&fields.namebuf)) {
                    if !fields.namebuf.is_empty() && prefix == 'P' {
                        let name = fields.namebuf.clone();
                        self.currfile = self.push_dir(&name, true);
                    } else if prefix == 'Q' {
                        self.currfile = pop_dir(&mut self.file_stack);
                    }
                    fields.namebuf.clear();
                    if let Some(tail) = tail.filter(|tail: &String| !tail.is_empty()) {
                        line = tail.trim_start_matches([' ', '\t']).to_owned();
                        self.multiscan = true;
                        continue;
                    }
                }
            }
            if flags == '-' {
                if self.multiline {
                    self.multiignore = true;
                }
                return Ok(Status::Ignore);
            }
            return Ok(Status::Ok);
        }
    }

    fn get_fields(
        &self,
        line: &str,
        format: &Format,
        fields: &mut Fields,
        tail: &mut Option<String>,
    ) -> Status {
        if self.multiscan && (format.prefix == '\0' || !"OPQ".contains(format.prefix)) {
            return Status::Fail;
        }
        fields.namebuf.clear();
        fields.module.clear();
        fields.pattern.clear();
        if !self.multiscan {
            fields.errmsg.clear();
        }
        fields.lnum = 0;
        fields.end_lnum = 0;
        fields.col = 0;
        fields.end_col = 0;
        fields.use_viscol = false;
        fields.enr = -1;
        fields.kind = 0;
        *tail = None;
        let snapshot =
            rv_core::Buffer::with_empty_buffer(rv_core::ByteText::from(line), line.is_empty())
                .snapshot();
        let Ok(Some(found)) = format.regex.find(&snapshot, 0, None) else {
            return Status::Fail;
        };
        let group = |number: usize| -> Option<&str> {
            found
                .groups
                .get(number)
                .cloned()
                .flatten()
                .and_then(|range| line.get(range))
        };
        let idx = format.prefix;
        if (idx == 'C' || idx == 'Z') && !self.multiline {
            return Status::Fail;
        }
        fields.kind = if "EWIN".contains(idx) && idx != '\0' {
            idx as u8
        } else {
            0
        };
        for i in 0..PATTERNS.len() {
            let midx = format.addr[i];
            if i == F && midx > 0 {
                let Some(name) = group(midx) else {
                    return Status::Fail;
                };
                // expand_env() starts with skipwhite().
                fields.namebuf = self.fs.expand_env(name.trim_start_matches([' ', '\t']));
                if "OPQ".contains(idx) && idx != '\0' && !self.fs.exists(Path::new(&fields.namebuf))
                {
                    return Status::Fail;
                }
            } else if i == M {
                if format.flags == '+' && !self.multiscan {
                    fields.errmsg = line.to_owned();
                } else if midx > 0 {
                    let Some(text) = group(midx) else {
                        return Status::Fail;
                    };
                    fields.errmsg = text.to_owned();
                }
            } else if i == R && midx > 0 {
                let Some(text) = group(midx) else {
                    return Status::Fail;
                };
                *tail = Some(text.to_owned());
            } else if midx > 0 {
                let Some(text) = group(midx) else {
                    return Status::Fail;
                };
                match i {
                    N => fields.enr = atoi(text),
                    L => fields.lnum = atoi(text) as usize,
                    E => fields.end_lnum = atoi(text) as usize,
                    C => fields.col = atoi(text) as usize,
                    K => fields.end_col = atoi(text) as usize,
                    T => fields.kind = text.bytes().next().unwrap_or(0),
                    P => {
                        let mut col = 0;
                        for byte in text.bytes() {
                            col += 1;
                            if byte == b'\t' {
                                col += 7;
                                col -= col % 8;
                            }
                        }
                        fields.col = col + 1;
                        fields.use_viscol = true;
                    }
                    V => {
                        fields.col = atoi(text) as usize;
                        fields.use_viscol = true;
                    }
                    S => {
                        fields.pattern = format!("^\\V{text}\\$");
                    }
                    O => fields.module = text.to_owned(),
                    _ => unreachable!("conversion index"),
                }
            }
        }
        Status::Ok
    }

    fn parse_multiline(&mut self, prefix: char, fields: &Fields) -> Result<Status, String> {
        if !self.multiignore {
            // Vim gives up on the whole list (without a message) here.
            let Some(previous) = self.entries.last() else {
                return Err(String::new());
            };
            let filename = if previous.filename.is_none() {
                let name = self.entry_name(fields);
                self.resolve(name.as_deref())
            } else {
                None
            };
            let previous = self.entries.last_mut().expect("previous entry");
            if !fields.errmsg.is_empty() {
                previous.text.push('\n');
                previous.text.push_str(&fields.errmsg);
            }
            if previous.nr == -1 {
                previous.nr = fields.enr;
            }
            if is_printable(fields.kind) && previous.kind == 0 {
                previous.kind = fields.kind;
            }
            if previous.lnum == 0 {
                previous.lnum = fields.lnum;
            }
            if previous.end_lnum == 0 {
                previous.end_lnum = fields.end_lnum;
            }
            if previous.col == 0 {
                previous.col = fields.col;
                previous.vcol = fields.use_viscol;
            }
            if previous.end_col == 0 {
                previous.end_col = fields.end_col;
            }
            if previous.filename.is_none() {
                previous.filename = filename;
            }
        }
        if prefix == 'Z' {
            self.multiline = false;
            self.multiignore = false;
        }
        Ok(Status::Ignore)
    }

    /// The file name argument `qf_add_entry()` receives.
    fn entry_name(&self, fields: &Fields) -> Option<String> {
        if !fields.namebuf.is_empty() || self.directory.is_some() {
            Some(fields.namebuf.clone())
        } else if fields.valid {
            self.currfile.clone()
        } else {
            None
        }
    }

    /// `qf_get_fnum()` without the buffer: the name passed to `buflist_new()`.
    fn resolve(&mut self, name: Option<&str>) -> Option<PathBuf> {
        let name = name.filter(|name| !name.is_empty())?;
        if let Some(directory) = self.directory.clone()
            && !is_absolute(name)
        {
            let joined = concat(&directory, name);
            if self.fs.exists(Path::new(&joined)) {
                return Some(joined.into());
            }
            return Some(match self.guess_filepath(name) {
                Some(directory) => concat(&directory, name).into(),
                None => name.into(),
            });
        }
        Some(name.into())
    }

    fn guess_filepath(&mut self, name: &str) -> Option<String> {
        // The top of the stack is the last element; Vim starts below it.
        if self.dir_stack.is_empty() {
            return None;
        }
        let top = self.dir_stack.len() - 1;
        let mut found = None;
        for at in (0..top).rev() {
            if self
                .fs
                .exists(Path::new(&concat(&self.dir_stack[at], name)))
            {
                found = Some(at);
                break;
            }
        }
        // Clean up all directories already left.
        let keep = found.map_or(0, |at| at + 1);
        self.dir_stack.drain(keep..top);
        found.map(|at| self.dir_stack[at].clone())
    }

    fn push_dir(&mut self, name: &str, file_stack: bool) -> Option<String> {
        let stack = if file_stack {
            &mut self.file_stack
        } else {
            &mut self.dir_stack
        };
        if is_absolute(name) || stack.is_empty() || file_stack {
            stack.push(name.to_owned());
            return stack.last().cloned();
        }
        let mut found = None;
        for at in (0..stack.len()).rev() {
            let joined = concat(&stack[at], name);
            if self.fs.is_dir(Path::new(&joined)) {
                found = Some((at, joined));
                break;
            }
        }
        match found {
            Some((at, joined)) => {
                stack.truncate(at + 1);
                stack.push(joined);
            }
            None => {
                stack.clear();
                stack.push(name.to_owned());
            }
        }
        stack.last().cloned()
    }

    fn add_entry(&mut self, fields: &Fields) {
        let name = self.entry_name(fields);
        let filename = self.resolve(name.as_deref());
        let kind = if fields.kind != 1 && !is_printable(fields.kind) {
            0
        } else {
            fields.kind
        };
        self.entries.push(QuickfixEntry {
            filename,
            module: fields.module.clone(),
            lnum: fields.lnum,
            end_lnum: fields.end_lnum,
            col: fields.col,
            end_col: fields.end_col,
            vcol: fields.use_viscol,
            pattern: fields.pattern.clone(),
            nr: fields.enr,
            kind,
            text: fields.errmsg.clone(),
            valid: fields.valid,
        });
    }
}

fn pop_dir(stack: &mut Vec<String>) -> Option<String> {
    stack.pop();
    stack.last().cloned()
}

fn is_absolute(name: &str) -> bool {
    name.starts_with('/') || name.starts_with('~')
}

fn concat(directory: &str, name: &str) -> String {
    if directory.is_empty() || directory.ends_with('/') {
        format!("{directory}{name}")
    } else {
        format!("{directory}/{name}")
    }
}
