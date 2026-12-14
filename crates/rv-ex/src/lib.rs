//! Exの純粋な構文解析と、同期のコマンド実行。
mod address;
mod completion;
mod cursor_text;
fn text_part(source: &rv_engine::ByteText, part: &str) -> rv_engine::ByteText {
    if part.is_empty() {
        return "".into();
    }
    let start = part.as_ptr() as usize - source.as_str().as_ptr() as usize;
    source.slice(start..start + part.len())
}

mod range;
/// Parser and range errors whose text the executor matches to choose a
/// follow-up (reporting, fallback, or Vim's error number). Producers and
/// matchers use these constants so the text and the control flow change
/// together.
pub(crate) const NO_RANGE_ALLOWED: &str = "E481: No range allowed";
pub(crate) const UNSUPPORTED_COMMAND: &str = "未対応のExコマンドです";
pub(crate) const LINE_OUT_OF_RANGE: &str = "行番号が範囲外です";
pub(crate) const BACKWARDS_RANGE: &str = "範囲の開始行が終了行より後です";

pub use range::{ResolvedRange, resolve_range};
mod executor;
mod filename;
pub use filename::{escape_completion_filename, escape_completion_shell_filename};
mod filename_completion;
pub use filename_completion::{
    expand_completion_filename_pattern, expand_completion_filename_pattern_with_shell,
};
mod global;
mod line_operation;
mod line_transfer;
mod options;
mod shell;
mod substitute;
pub use executor::Executor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarPolicy {
    Split,
    Keep,
    Substitute,
}

/// Per-command syntax and capability attributes, declared once in the
/// [`COMMANDS`] row of each command. The parser, address validation,
/// completion and the executor's modifier gates read these instead of keeping
/// their own lists of command names. Names follow Vim's `EX_*` flags in
/// `ex_cmds.h` where the meaning matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandFlags(u16);

impl CommandFlags {
    pub const NONE: Self = Self(0);
    /// `!` after the name is accepted (Vim's `EX_BANG`). A `!` delimiter of
    /// `:substitute` is not parsed as a bang.
    pub const BANG: Self = Self(1 << 0);
    /// A range may be given (Vim's `EX_RANGE`). Without it the range is
    /// rejected with E481.
    pub const RANGE: Self = Self(1 << 1);
    /// The range counts buffer lines and is checked against the buffer
    /// before the command runs. Commands whose range counts windows, tabs,
    /// arguments, buffers or quickfix entries do not have it.
    pub const LINES: Self = Self(1 << 2);
    /// Leading `++opt` arguments are skipped before looking for a shell
    /// command, bar or comment (Vim's `EX_ARGOPT`).
    pub const ARGOPT: Self = Self(1 << 3);
    /// A leading `+cmd` argument is skipped before looking for the end of
    /// the arguments (Vim's `EX_CMDARG`).
    pub const CMDARG: Self = Self(1 << 4);
    /// The arguments end like filenames: an unescaped `|` or `"` ends them,
    /// and `\` and Ctrl-V escape them.
    pub const FILES: Self = Self(1 << 5);
    /// A newline ends the arguments as `|` does.
    pub const NEWLINE: Self = Self(1 << 6);
    /// Command-line completion completes the arguments as filenames (Vim's
    /// `EX_XFILE`). `:quit`, `:argdelete` and the buffer and argument
    /// commands end their arguments like filenames but complete otherwise.
    pub const XFILE: Self = Self(1 << 7);
    /// The `:silent` modifier is implemented for this command; otherwise
    /// the executor rejects it.
    pub const SILENT: Self = Self(1 << 8);
    /// Arguments may hold bytes that are not valid UTF-8; otherwise the
    /// executor rejects them. `:undo`, `:earlier`, `:later` and `:undolist`
    /// also accept them under `:silent`.
    pub const RAW: Self = Self(1 << 9);

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandDef {
    pub name: &'static str,
    pub minimum: &'static str,
    pub bar_policy: BarPolicy,
    pub trailing_comment: bool,
    pub flags: CommandFlags,
}

impl CommandDef {
    pub const fn has(&self, flag: CommandFlags) -> bool {
        self.flags.contains(flag)
    }

    /// See [`CommandFlags::BANG`].
    pub fn accepts_bang(&self) -> bool {
        self.has(CommandFlags::BANG)
    }

    /// See [`CommandFlags::LINES`].
    fn uses_line_addresses(&self) -> bool {
        self.has(CommandFlags::LINES)
    }

    /// See [`CommandFlags::RANGE`].
    fn accepts_range(&self) -> bool {
        self.has(CommandFlags::RANGE)
    }

    fn is_print(&self) -> bool {
        matches!(self.name, "print" | "list" | "number" | "#")
    }

    fn navigation_name(&self) -> &str {
        self.name.strip_prefix('s').unwrap_or(self.name)
    }

    fn is_buffer_navigation(&self) -> bool {
        matches!(
            self.navigation_name(),
            "bnext" | "bprevious" | "bNext" | "bfirst" | "brewind" | "blast" | "bmodified"
        )
    }

    fn is_argument_navigation(&self) -> bool {
        matches!(
            self.navigation_name(),
            "argument" | "next" | "previous" | "Next" | "first" | "rewind" | "last"
        )
    }

    fn is_batch(&self) -> bool {
        matches!(
            self.name,
            "argdo" | "bufdo" | "cdo" | "cfdo" | "windo" | "tabdo"
        )
    }

    pub(crate) fn is_buffer_add(&self) -> bool {
        matches!(self.name, "badd" | "balt")
    }

    fn is_write_all(&self) -> bool {
        matches!(self.name, "wall" | "wqall" | "xall")
    }

    /// `:map`, `:nnoremap`, `:unmap`, `:mapclear` and the other mapping commands.
    pub(crate) fn is_mapping(&self) -> bool {
        self.name.ends_with("map") || self.name.ends_with("mapclear")
    }

    fn is_vimgrep(&self) -> bool {
        matches!(self.name, "vimgrep" | "vimgrepadd")
    }
}

/// `command!(name, minimum, BarPolicy[, literal][; FLAG | FLAG ...])`.
/// `literal` means a `"` does not start a trailing comment.
macro_rules! command {
    ($name:literal, $minimum:literal, $policy:ident $(; $($flag:ident)|+)?) => {
        CommandDef {
            name: $name,
            minimum: $minimum,
            bar_policy: BarPolicy::$policy,
            trailing_comment: true,
            flags: CommandFlags::NONE$($(.union(CommandFlags::$flag))+)?,
        }
    };
    ($name:literal, $minimum:literal, $policy:ident, literal $(; $($flag:ident)|+)?) => {
        CommandDef {
            trailing_comment: false,
            ..command!($name, $minimum, $policy $(; $($flag)|+)?)
        }
    };
}

pub const COMMANDS: &[CommandDef] = &[
    command!("write", "w", Split; BANG | RANGE | LINES | ARGOPT | FILES | XFILE | SILENT | RAW),
    command!("wall", "wa", Split; BANG | SILENT | RAW),
    command!("quit", "q", Split; BANG | RANGE | FILES | SILENT | RAW),
    command!("wq", "wq", Split; BANG | RANGE | LINES | ARGOPT | FILES | XFILE | SILENT | RAW),
    command!("wqall", "wqa", Split; BANG | ARGOPT | XFILE | SILENT | RAW),
    command!("edit", "e", Split; BANG | ARGOPT | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("enew", "ene", Split; BANG | SILENT),
    command!("read", "r", Split; BANG | RANGE | LINES | ARGOPT | FILES | XFILE | SILENT | RAW),
    command!("delete", "d", Split; RANGE | LINES | SILENT),
    command!("move", "m", Split; RANGE | LINES | SILENT | RAW),
    command!("copy", "co", Split; RANGE | LINES | SILENT | RAW),
    command!("t", "t", Split; RANGE | LINES | SILENT | RAW),
    command!("yank", "y", Split; RANGE | LINES | SILENT),
    command!("put", "pu", Split; BANG | RANGE | LINES | SILENT | RAW),
    command!("iput", "ip", Split; BANG | RANGE | LINES | SILENT | RAW),
    command!("substitute", "s", Substitute; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("&", "&", Split; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("~", "~", Split; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("global", "g", Keep, literal; BANG | RANGE | LINES | SILENT | RAW),
    command!("vglobal", "v", Keep, literal; RANGE | LINES | SILENT | RAW),
    command!("normal", "norm", Keep, literal; BANG | RANGE | LINES | SILENT | RAW),
    command!("set", "se", Split; BANG | NEWLINE | SILENT | RAW),
    command!("setlocal", "setl", Split; BANG | NEWLINE | SILENT | RAW),
    command!("setglobal", "setg", Split; BANG | NEWLINE | SILENT | RAW),
    command!("earlier", "ea", Split; SILENT),
    command!("later", "lat", Split; SILENT),
    command!("undolist", "undol", Split; SILENT),
    command!("undo", "u", Split; RANGE | SILENT | RAW),
    command!("buffer", "b", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("bufdo", "bufdo", Keep, literal; BANG | RANGE | SILENT | RAW),
    command!("sbuffer", "sb", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("sargument", "sa", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("snext", "sn", Split; BANG | RANGE | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("sprevious", "spr", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("sNext", "sN", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("sfirst", "sfir", Split; BANG | CMDARG | FILES | SILENT | RAW),
    command!("srewind", "sre", Split; BANG | CMDARG | FILES | SILENT | RAW),
    command!("slast", "sla", Split; BANG | CMDARG | FILES | SILENT | RAW),
    command!("sbnext", "sbn", Split; RANGE | CMDARG | FILES | SILENT | RAW),
    command!("sbprevious", "sbp", Split; RANGE | CMDARG | FILES | SILENT | RAW),
    command!("sbNext", "sbN", Split; RANGE | CMDARG | FILES | SILENT | RAW),
    command!("sbfirst", "sbf", Split; CMDARG | FILES | SILENT | RAW),
    command!("sbrewind", "sbr", Split; CMDARG | FILES | SILENT | RAW),
    command!("sblast", "sbl", Split; CMDARG | FILES | SILENT | RAW),
    command!("sbmodified", "sbm", Split; RANGE | CMDARG | FILES | SILENT | RAW),
    command!("args", "ar", Split; BANG | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("argument", "argu", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("argedit", "arge", Split; BANG | RANGE | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("argadd", "arga", Split; RANGE | FILES | XFILE | SILENT | RAW),
    command!("argdedupe", "argded", Split; SILENT),
    command!("argdelete", "argd", Split; RANGE | FILES | SILENT | RAW),
    command!("argdo", "argdo", Keep, literal; BANG | RANGE | SILENT | RAW),
    command!("next", "n", Split; BANG | RANGE | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("previous", "prev", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("Next", "N", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("first", "fir", Split; BANG | CMDARG | FILES | SILENT | RAW),
    command!("rewind", "rew", Split; BANG | CMDARG | FILES | SILENT | RAW),
    command!("last", "la", Split; BANG | CMDARG | FILES | SILENT | RAW),
    command!("badd", "bad", Split; CMDARG | FILES | XFILE | SILENT | RAW),
    command!("balt", "balt", Split; CMDARG | FILES | XFILE | SILENT | RAW),
    command!("split", "sp", Split; BANG | RANGE | ARGOPT | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("vsplit", "vs", Split; BANG | RANGE | ARGOPT | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("windo", "wind", Keep, literal; RANGE | SILENT | RAW),
    command!("tabdo", "tabd", Keep, literal; RANGE | SILENT | RAW),
    command!("wincmd", "winc", Split; RANGE | SILENT | RAW),
    command!("tabnew", "tabnew", Split; BANG | RANGE | ARGOPT | CMDARG | FILES | XFILE | SILENT | RAW),
    command!("tabnext", "tabn", Split; RANGE | SILENT),
    command!("tabmove", "tabm", Split; RANGE | SILENT),
    command!("tabs", "tabs", Split; SILENT),
    command!("tabfirst", "tabfir", Split; SILENT),
    command!("tabrewind", "tabr", Split; SILENT),
    command!("tablast", "tabl", Split; SILENT),
    command!("tabprevious", "tabp", Split; SILENT),
    command!("tabNext", "tabN", Split; SILENT),
    command!("clearjumps", "cle", Split; SILENT),
    command!("jumps", "ju", Split; SILENT),
    command!("recover", "rec", Split; BANG),
    command!("redraw", "redr", Split; BANG | SILENT | RAW),
    command!("lsphover", "lsphover", Keep),
    command!("lspdefinition", "lspdefinition", Keep; BANG),
    command!("lspformat", "lspf", Keep; RANGE | LINES),
    command!("lspformatcheck", "lspformatc", Keep; RANGE | LINES),
    command!("lspreferences", "lspref", Keep; BANG),
    command!("lspaction", "lspact", Keep; SILENT),
    command!("lspactions", "lspactions", Keep; RANGE | LINES | SILENT),
    command!("lsprename", "lspren", Keep; SILENT),
    command!("lspsymbols", "lspsy", Keep),
    command!("lspworkspace", "lspw", Keep),
    command!("lspdiagnostics", "lspdiagnostics", Keep),
    command!("lspdiagnext", "lspdiagnext", Keep),
    command!("lspdiagprev", "lspdiagprev", Keep),
    command!("lspquickfix", "lspq", Split; BANG | SILENT),
    command!("lspquickfixadd", "lspquickfixa", Split; BANG | SILENT),
    command!("print", "p", Split; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("list", "l", Split; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("number", "nu", Split; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("#", "#", Split; RANGE | LINES | NEWLINE | SILENT | RAW),
    command!("!", "!", Keep, literal; BANG | RANGE | LINES | XFILE | SILENT | RAW),
    command!("map", "map", Split, literal; BANG | SILENT | RAW),
    command!("noremap", "no", Split, literal; BANG | SILENT | RAW),
    command!("unmap", "unm", Split, literal; BANG | SILENT | RAW),
    command!("mapclear", "mapc", Split; BANG | SILENT | RAW),
    command!("nmap", "nm", Split, literal; SILENT | RAW),
    command!("nnoremap", "nn", Split, literal; SILENT | RAW),
    command!("nunmap", "nun", Split, literal; SILENT | RAW),
    command!("nmapclear", "nmapc", Split; SILENT | RAW),
    command!("vmap", "vm", Split, literal; SILENT | RAW),
    command!("vnoremap", "vn", Split, literal; SILENT | RAW),
    command!("vunmap", "vu", Split, literal; SILENT | RAW),
    command!("vmapclear", "vmapc", Split; SILENT | RAW),
    command!("smap", "smap", Split, literal; SILENT | RAW),
    command!("snoremap", "snor", Split, literal; SILENT | RAW),
    command!("sunmap", "sunm", Split, literal; SILENT | RAW),
    command!("smapclear", "smapc", Split; SILENT | RAW),
    command!("xmap", "xm", Split, literal; SILENT | RAW),
    command!("xnoremap", "xn", Split, literal; SILENT | RAW),
    command!("xunmap", "xu", Split, literal; SILENT | RAW),
    command!("xmapclear", "xmapc", Split; SILENT | RAW),
    command!("omap", "om", Split, literal; SILENT | RAW),
    command!("onoremap", "ono", Split, literal; SILENT | RAW),
    command!("ounmap", "ou", Split, literal; SILENT | RAW),
    command!("omapclear", "omapc", Split; SILENT | RAW),
    command!("imap", "im", Split, literal; SILENT | RAW),
    command!("inoremap", "ino", Split, literal; SILENT | RAW),
    command!("iunmap", "iu", Split, literal; SILENT | RAW),
    command!("imapclear", "imapc", Split; SILENT | RAW),
    command!("cmap", "cm", Split, literal; SILENT | RAW),
    command!("cnoremap", "cno", Split, literal; SILENT | RAW),
    command!("cunmap", "cu", Split, literal; SILENT | RAW),
    command!("cmapclear", "cmapc", Split; SILENT | RAW),
    command!("sort", "sor", Split, literal; BANG | RANGE | LINES | SILENT),
    command!("join", "j", Split; BANG | RANGE | LINES | SILENT),
    command!(">", ">", Split; RANGE | LINES | SILENT),
    command!("<", "<", Split; RANGE | LINES | SILENT),
    command!("left", "le", Split; RANGE | LINES | SILENT),
    command!("center", "ce", Split; RANGE | LINES | SILENT),
    command!("right", "ri", Split; RANGE | LINES | SILENT),
    command!("retab", "ret", Split; BANG | RANGE | LINES | SILENT),
    command!("nohlsearch", "noh", Split; SILENT),
    command!("Explorer", "Ex", Split),
    command!("palette", "pal", Split),
    command!("colorscheme", "colo", Split; SILENT),
    command!("highlight", "hi", Split; BANG | SILENT),
    command!("registers", "reg", Split, literal; SILENT),
    command!("display", "di", Split, literal; SILENT),
    command!("marks", "marks", Split, literal; SILENT),
    command!("mark", "ma", Split; RANGE | LINES | SILENT),
    command!("k", "k", Split; RANGE | LINES | SILENT),
    command!("delmarks", "delm", Split, literal; BANG | SILENT),
    command!("ls", "ls", Split; BANG | NEWLINE | SILENT | RAW),
    command!("buffers", "buffers", Split; BANG | NEWLINE | SILENT | RAW),
    command!("files", "files", Split; BANG | NEWLINE | SILENT | RAW),
    command!("bnext", "bn", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("bNext", "bN", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("bprevious", "bp", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("bfirst", "bf", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("brewind", "br", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("blast", "bl", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("bmodified", "bm", Split; BANG | RANGE | CMDARG | FILES | SILENT | RAW),
    command!("bdelete", "bd", Split; BANG | RANGE | SILENT),
    command!("xit", "x", Split; BANG | ARGOPT | FILES | XFILE | SILENT),
    command!("xall", "xa", Split; BANG | SILENT | RAW),
    command!("exit", "exi", Split; BANG | ARGOPT | FILES | XFILE | SILENT),
    command!("update", "up", Split; BANG | ARGOPT | FILES | XFILE | SILENT),
    command!("qall", "qa", Split; BANG | SILENT),
    command!("quitall", "quita", Split; BANG | SILENT),
    command!("close", "clo", Split; BANG | SILENT),
    command!("only", "on", Split; BANG | SILENT),
    command!("new", "new", Split; BANG | RANGE | ARGOPT | FILES | XFILE | SILENT),
    command!("vnew", "vne", Split; BANG | RANGE | ARGOPT | FILES | XFILE | SILENT),
    command!("tabclose", "tabc", Split; BANG | RANGE | SILENT),
    command!("tabonly", "tabo", Split; BANG | RANGE | SILENT),
    command!("cdo", "cdo", Keep, literal; BANG | RANGE | SILENT | RAW),
    command!("cfdo", "cfd", Keep, literal; BANG | RANGE | SILENT | RAW),
    command!("cc", "cc", Split; BANG | RANGE | SILENT),
    command!("cabove", "cabo", Split; RANGE | SILENT),
    command!("cbelow", "cbel", Split; RANGE | SILENT),
    command!("cbefore", "cbe", Split; RANGE | SILENT),
    command!("cafter", "caf", Split; RANGE | SILENT),
    command!("cnext", "cn", Split; BANG | RANGE | SILENT),
    command!("cNext", "cN", Split; BANG | RANGE | SILENT),
    command!("cprevious", "cp", Split; BANG | RANGE | SILENT),
    command!("cfile", "cf", Split; BANG | SILENT),
    command!("cfirst", "cfir", Split; BANG | RANGE | SILENT),
    command!("crewind", "cr", Split; BANG | RANGE | SILENT),
    command!("clast", "cla", Split; BANG | RANGE | SILENT),
    command!("cnfile", "cnf", Split; BANG | RANGE | SILENT),
    command!("cNfile", "cNf", Split; BANG | RANGE | SILENT),
    command!("cpfile", "cpf", Split; BANG | RANGE | SILENT),
    command!("Cfilter", "C", Keep, literal; BANG | SILENT),
    command!("clist", "cl", Split; BANG | SILENT),
    command!("caddfile", "caddf", Split; SILENT),
    command!("caddbuffer", "cad", Split; RANGE | SILENT),
    command!("cgetfile", "cg", Split; BANG | SILENT),
    command!("cbuffer", "cb", Split; BANG | RANGE | SILENT),
    command!("cgetbuffer", "cgetb", Split; BANG | RANGE | SILENT),
    command!("colder", "col", Split; RANGE | SILENT),
    command!("cnewer", "cnew", Split; RANGE | SILENT),
    command!("chistory", "chi", Split; RANGE | SILENT),
    command!("cbottom", "cbo", Split; SILENT),
    command!("copen", "cope", Split; RANGE | SILENT),
    command!("cclose", "ccl", Split; SILENT),
    command!("cwindow", "cw", Split; RANGE | SILENT),
    command!("make", "mak", Split, literal; BANG | SILENT),
    command!("grepadd", "grepa", Split, literal; BANG | SILENT),
    command!("grep", "gr", Split, literal; BANG | SILENT),
    command!("vimgrep", "vim", Split, literal; BANG | RANGE | SILENT | RAW),
    command!("vimgrepadd", "vimgrepa", Split, literal; BANG | RANGE | SILENT | RAW),
];

const LSP_DIAGNOSTIC_SEVERITIES: [rv_engine::DiagnosticSeverity; 4] = [
    rv_engine::DiagnosticSeverity::Error,
    rv_engine::DiagnosticSeverity::Warning,
    rv_engine::DiagnosticSeverity::Information,
    rv_engine::DiagnosticSeverity::Hint,
];

pub fn resolve_command(name: &str) -> Option<&'static CommandDef> {
    COMMANDS.iter().find(|entry| {
        !name.is_empty() && name.len() >= entry.minimum.len() && entry.name.starts_with(name)
    })
}

fn command_name_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    let byte = |index| bytes.get(index).copied().unwrap_or(0);
    let compact_substitute = byte(0) == b's'
        && match byte(1) {
            // Keep the prefixes of the other Ex commands in Native's lookup.
            b'c' => {
                !matches!(byte(2), b's' | b'r')
                    && (byte(2) == 0 || byte(3) == 0 || (byte(3) != b'i' && byte(4) != b'p'))
            }
            b'g' | b'I' => true,
            b'i' => !matches!(byte(2), b'm' | b'l' | b'g'),
            b'r' => byte(2) != b'e',
            _ => false,
        };
    // `:k{a-z}` needs no space; `:ke...` is a different command.
    let mark_command = byte(0) == b'k' && byte(1) != b'e' && byte(1).is_ascii_alphabetic();
    if compact_substitute || mark_command || text.starts_with(['!', '&', '~', '#', '>', '<']) {
        1
    } else {
        bytes
            .iter()
            .take_while(|byte| byte.is_ascii_alphabetic())
            .count()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressBase<'a> {
    Current,
    Last,
    Line(u64),
    Mark(char),
    Search { pattern: &'a str, forward: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address<'a> {
    pub base: AddressBase<'a>,
    pub offset: i64,
    pub search_offset: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separator {
    Comma,
    Semicolon,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RangeSpec<'a> {
    #[default]
    Default,
    Whole,
    Addresses {
        addresses: Vec<Address<'a>>,
        separators: Vec<Separator>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand<'a> {
    pub range: RangeSpec<'a>,
    pub command: &'static CommandDef,
    /// コマンド名の省略を、既定printの定義と区別する。
    pub implicit: bool,
    pub force: bool,
    pub silence: rv_engine::ExSilence,
    pub keep_marks: bool,
    pub arguments: &'a str,
    /// 引数を切った文字。:sの特別結合はbar/commentがある場合は選ばない。
    pub terminator: Option<char>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub offset: usize,
    pub message: &'static str,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (byte {})", self.message, self.offset)
    }
}
impl std::error::Error for ParseError {}

struct Cursor<'a> {
    text: &'a str,
    at: usize,
    saturate_line_numbers: bool,
    allow_unterminated_search: bool,
    magic: bool,
}
impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }
    fn take(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.take();
        }
    }
    fn error(&self, message: &'static str) -> ParseError {
        ParseError {
            offset: self.at,
            message,
        }
    }
    fn number(&mut self) -> Result<u64, ParseError> {
        let mut number = 0u64;
        while let Some(c) = self.peek().filter(char::is_ascii_digit) {
            number = number
                .checked_mul(10)
                .and_then(|n| n.checked_add(u64::from(c as u8 - b'0')))
                .ok_or_else(|| self.error("行番号またはオフセットが大きすぎます"))?;
            self.take();
        }
        Ok(number)
    }
    fn address(&mut self) -> Result<Option<Address<'a>>, ParseError> {
        let base = match self.peek() {
            Some('.') => {
                self.take();
                AddressBase::Current
            }
            Some('$') => {
                self.take();
                AddressBase::Last
            }
            Some(c) if c.is_ascii_digit() => {
                let line = if self.saturate_line_numbers {
                    let mut line = 0u64;
                    while let Some(c) = self.peek().filter(char::is_ascii_digit) {
                        line = line
                            .saturating_mul(10)
                            .saturating_add(u64::from(c as u8 - b'0'));
                        self.take();
                    }
                    line
                } else {
                    self.number()?
                };
                AddressBase::Line(line)
            }
            Some('\'') => {
                self.take();
                let name = self
                    .take()
                    .filter(|c| c.is_ascii_alphanumeric() || "[]<>.\"'`^".contains(*c))
                    .ok_or_else(|| self.error("不正なマーク名です"))?;
                AddressBase::Mark(name)
            }
            Some(delimiter @ ('/' | '?')) => {
                self.take();
                let start = self.at;
                let (end, pattern_end) = match rv_engine::search_pattern_end_with_magic(
                    self.text, start, delimiter, self.magic,
                ) {
                    Some(end) => (end, end - delimiter.len_utf8()),
                    None if self.allow_unterminated_search => (self.text.len(), self.text.len()),
                    None => return Err(self.error("検索アドレスが閉じられていません")),
                };
                self.at = end;
                AddressBase::Search {
                    pattern: &self.text[start..pattern_end],
                    forward: delimiter == '/',
                }
            }
            Some('+' | '-') => AddressBase::Current,
            _ => return Ok(None),
        };
        let mut offset = 0i64;
        let mut search_offset = None;
        let initial_at = self.at;
        loop {
            self.spaces();
            let adjacent_search =
                matches!(&base, AddressBase::Search { .. }) && self.at == initial_at;
            let explicit_sign = matches!(self.peek(), Some('+' | '-'));
            let sign = match self.peek() {
                Some('+') => 1i64,
                Some('-') => -1i64,
                Some(c) if c.is_ascii_digit() => 1i64,
                _ => break,
            };
            if explicit_sign {
                self.take();
            }
            if !adjacent_search {
                self.spaces();
            }
            let amount = if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.number()?
            } else {
                1
            };
            let amount = i64::try_from(amount)
                .ok()
                .and_then(|n| n.checked_mul(sign))
                .ok_or_else(|| self.error("アドレスのオフセットが大きすぎます"))?;
            if adjacent_search {
                search_offset = Some(amount);
            }
            offset = offset
                .checked_add(amount)
                .ok_or_else(|| self.error("アドレスのオフセットが大きすぎます"))?;
        }
        Ok(Some(Address {
            base,
            offset,
            search_offset,
        }))
    }
    fn range(&mut self) -> Result<RangeSpec<'a>, ParseError> {
        if self.peek() == Some('%') {
            self.take();
            self.spaces();
            return Ok(RangeSpec::Whole);
        }
        let first = self.address()?;
        if first.is_none() && !matches!(self.peek(), Some(',' | ';')) {
            return Ok(RangeSpec::Default);
        }
        let current = || Address {
            base: AddressBase::Current,
            offset: 0,
            search_offset: None,
        };
        let mut addresses = vec![first.unwrap_or_else(current)];
        let mut separators = Vec::new();
        while let Some(c @ (',' | ';')) = self.peek() {
            self.take();
            self.spaces();
            separators.push(if c == ',' {
                Separator::Comma
            } else {
                Separator::Semicolon
            });
            addresses.push(self.address()?.unwrap_or_else(current));
        }
        Ok(RangeSpec::Addresses {
            addresses,
            separators,
        })
    }
}

fn substitute_fields_end(text: &str, magic: bool) -> Option<usize> {
    let (replacement_start, delimiter) = if let Some(rest) = text.strip_prefix('\\') {
        let delimiter = rest
            .chars()
            .next()
            .filter(|c| matches!(c, '/' | '?' | '&'))?;
        (2, delimiter)
    } else {
        let delimiter = text.chars().next()?;
        let pattern_end =
            rv_engine::search_pattern_end_with_magic(text, delimiter.len_utf8(), delimiter, magic)?;
        (pattern_end, delimiter)
    };
    substitute::replacement_delimiter(&text[replacement_start..], delimiter)
        .map(|at| replacement_start + at + delimiter.len_utf8())
}

fn shell_argument_end(text: &str) -> (usize, Option<usize>) {
    text.match_indices('\n')
        .find(|&(at, _)| at == 0 || text.as_bytes()[at - 1] != b'\\')
        .map_or((text.len(), None), |(at, _)| (at, Some(at + 1)))
}

fn argument_separators(text: &str, trailing_comment: bool) -> impl Iterator<Item = (usize, char)> {
    let mut quoted = false;
    text.char_indices().filter(move |&(_, c)| {
        if std::mem::take(&mut quoted) {
            return false;
        }
        quoted = c == '\x16';
        matches!(c, '|' | '\n') || c == '"' && trailing_comment
    })
}

fn backslash_before(text: &str, at: usize) -> bool {
    at != 0 && text.as_bytes()[at - 1] == b'\\'
}

fn file_argument_separator(text: &str) -> Option<(usize, char)> {
    argument_separators(text, true).find(|&(at, _)| !backslash_before(text, at))
}

fn dequote_mapping_separators(
    source: &rv_engine::ByteText,
) -> std::borrow::Cow<'_, rv_engine::ByteText> {
    let text = source.as_str();
    let mut unquoted = rv_engine::ByteText::default();
    let mut start = 0;
    for (at, _) in argument_separators(text, false) {
        if backslash_before(text, at) {
            unquoted.push_text(&source.slice(start..at - 1));
            start = at;
        }
    }
    if start == 0 {
        std::borrow::Cow::Borrowed(source)
    } else {
        unquoted.push_text(&source.slice(start..source.len()));
        std::borrow::Cow::Owned(unquoted)
    }
}

fn dequote_ex_argument(
    text: &rv_engine::ByteText,
    retain_ctrl_v: bool,
) -> Option<rv_engine::ByteText> {
    let input = text.as_str();
    let mut unquoted = rv_engine::ByteText::default();
    let mut start = 0;
    let mut chars = input.char_indices();
    while let Some((at, c)) = chars.next() {
        let remove = if c == '\x16' {
            chars.next();
            (!retain_ctrl_v).then_some(at)
        } else if matches!(c, '|' | '\n' | '"') && backslash_before(input, at) {
            Some(at - 1)
        } else {
            None
        };
        if let Some(remove) = remove {
            unquoted.push_text(&text.slice(start..remove));
            start = remove + 1;
        }
    }
    if start == 0 {
        None
    } else {
        unquoted.push_text(&text.slice(start..text.len()));
        Some(unquoted)
    }
}

fn argument_end(
    text: &str,
    definition: &CommandDef,
    magic: bool,
    cpo_bar: bool,
    source: Option<&rv_engine::ByteText>,
) -> (usize, Option<usize>) {
    if definition.name == "!" {
        return shell_argument_end(text);
    }
    if definition.bar_policy == BarPolicy::Keep {
        return (text.len(), None);
    }
    if definition.is_vimgrep() {
        let Some((_, files)) = vimgrep_arguments(text, magic) else {
            return (text.len(), None);
        };
        return file_argument_separator(&text[files..]).map_or((text.len(), None), |(at, c)| {
            let at = files + at;
            (at, (c != '"').then_some(at + 1))
        });
    }
    if definition.is_mapping() {
        let backslash_quotes = !cpo_bar || definition.trailing_comment;
        return argument_separators(text, definition.trailing_comment)
            .find(|&(at, _)| !backslash_quotes || !backslash_before(text, at))
            .map_or((text.len(), None), |(at, c)| {
                (at, (c != '"').then_some(at + 1))
            });
    }
    let mut start = 0;
    if matches!(definition.name, "put" | "iput") && text.starts_with('"') {
        start = 1;
    }
    if definition.has(CommandFlags::ARGOPT) {
        // Native consumes ++opt before looking for shell, bar or comment syntax.
        while text[start..].starts_with("++") {
            start += if text[start..].starts_with("++edit") {
                "++edit".len()
            } else if let Some((length, _)) = binary_option_prefix(&text[start..]) {
                length
            } else {
                file_option_word_end(&text[start..])
            };
            start = text.len() - text[start..].trim_start_matches([' ', '\t']).len();
        }
        if matches!(definition.name, "write" | "read") && text[start..].starts_with('!') {
            return shell_argument_end(text);
        }
    }
    if definition.has(CommandFlags::CMDARG) && text[start..].starts_with('+') {
        let arguments = &text[start..];
        start = text.len() - plus_command_tail(arguments, plus_command_word_end(arguments)).len();
    }
    if definition.has(CommandFlags::FILES) {
        return file_argument_separator(&text[start..]).map_or((text.len(), None), |(at, c)| {
            (start + at, (c != '"').then_some(start + at + 1))
        });
    }
    if definition.bar_policy == BarPolicy::Substitute
        && text.as_bytes().first().is_some_and(|byte| !byte.is_ascii())
    {
        let argument = source.map_or_else(|| text.into(), |source| text_part(source, text));
        let bytes = argument.to_bytes();
        let fields = substitute::byte_fields(&bytes, magic);
        let Some(end) = substitute::internal_byte_boundary(&argument, fields.tail) else {
            // The rest starts inside a character, so it cannot begin a flag or Ex separator.
            return (text.len(), None);
        };
        start = end;
    } else if definition.bar_policy == BarPolicy::Substitute
        && text
            .chars()
            .next()
            .is_some_and(|c| !c.is_ascii_alphanumeric() && !matches!(c, ' ' | '\t' | '"' | '|'))
    {
        let Some(end) = substitute_fields_end(text, magic) else {
            return (text.len(), None);
        };
        start = end;
    }
    let set = matches!(definition.name, "set" | "setlocal" | "setglobal");
    let newline_separator = definition.has(CommandFlags::NEWLINE);
    let mut chars = text[start..].char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\u{16}' || (c == '\\' && !set) {
            chars.next();
        } else if set
            && matches!(c, '|' | '"' | '\n')
            && at
                .checked_sub(1)
                .and_then(|at| text.as_bytes().get(start + at))
                == Some(&b'\\')
        {
            continue;
        } else if c == '|' || (newline_separator && c == '\n') {
            return (start + at, Some(start + at + 1));
        } else if c == '"' && definition.trailing_comment {
            return (start + at, None);
        }
    }
    (text.len(), None)
}

fn vimgrep_arguments(text: &str, magic: bool) -> Option<(std::ops::Range<usize>, usize)> {
    let first = text.chars().next()?;
    if first.is_alphanumeric() || first == '_' {
        let end = text.find([' ', '\t']).unwrap_or(text.len());
        return Some((0..end, end));
    }
    let start = first.len_utf8();
    let end = rv_engine::search_pattern_end_with_magic(text, start, first, magic)?;
    let flags = text[end..]
        .bytes()
        .take_while(|flag| b"gjf".contains(flag))
        .count();
    Some((start..end - first.len_utf8(), end + flags))
}

fn plus_command_word_end(text: &str) -> usize {
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if matches!(c, '\t'..='\r' | ' ') {
            return at;
        }
    }
    text.len()
}

fn plus_command_tail(text: &str, word_end: usize) -> &str {
    let tail = &text[word_end..];
    let tail = if word_end > 1 && !tail.is_empty() {
        &tail[1..]
    } else {
        tail
    };
    tail.trim_start_matches([' ', '\t'])
}

fn binary_option_prefix(text: &str) -> Option<(usize, bool)> {
    let argument = text.strip_prefix("++")?;
    let (argument, prefix, binary) = argument
        .strip_prefix("no")
        .map_or((argument, 2, true), |rest| (rest, 4, false));
    let matched = argument
        .bytes()
        .zip(b"binary")
        .take_while(|(actual, expected)| actual == *expected)
        .count();
    (matched >= 3
        && !argument
            .as_bytes()
            .get(matched)
            .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_'))
    .then_some((prefix + matched, binary))
}

fn file_option_word_end(text: &str) -> usize {
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if matches!(c, ' ' | '\t') {
            return at;
        }
    }
    text.len()
}

fn trim_argument(text: &str) -> &str {
    let mut end = 0;
    let mut escaped = false;
    for (at, c) in text.char_indices() {
        if escaped || !matches!(c, ' ' | '\t') {
            end = at + c.len_utf8();
        }
        escaped = !escaped && matches!(c, '\\' | '\u{16}');
    }
    &text[..end]
}

// Native skip_rangeはコマンド名の事前走査では集合を解析しない。
fn preliminary_command(input: &str) -> Option<&'static str> {
    let (_, _, text) = leading_ex_modifiers(input);
    let mut chars = text.char_indices().peekable();
    while let Some(&(_, c)) = chars.peek() {
        if !" \t0123456789.$%'/?-+,;\\".contains(c) {
            break;
        }
        chars.next();
        match c {
            '\\' => {
                if chars
                    .peek()
                    .is_some_and(|(_, c)| matches!(c, '?' | '/' | '&'))
                {
                    chars.next();
                } else {
                    return None;
                }
            }
            '\'' => {
                chars.next();
            }
            '/' | '?' => {
                while let Some((_, next)) = chars.next() {
                    if next == '\\' {
                        chars.next();
                    } else if next == c {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    let at = chars.peek().map_or(text.len(), |(at, _)| *at);
    let rest = text[at..].trim_start_matches([' ', '\t', ':']);
    let end = command_name_len(rest);
    if rest.is_empty() || rest.starts_with(['|', '"']) {
        Some("print")
    } else {
        resolve_command(&rest[..end]).map(|command| command.name)
    }
}
fn leading_ex_modifiers(input: &str) -> (rv_engine::ExSilence, bool, &str) {
    use rv_engine::ExSilence;
    let mut rest = input.trim_start_matches([' ', '\t', ':']);
    let mut silence = ExSilence::Inherit;
    let mut keep_marks = false;
    loop {
        let name_len = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
        let (name, tail) = rest.split_at(name_len);
        if name.len() < 3 || tail.starts_with('(') {
            return (silence, keep_marks, rest);
        }
        if "keepmarks".starts_with(name) {
            keep_marks = true;
            rest = tail.trim_start_matches([' ', '\t', ':']);
            continue;
        }
        if !"silent".starts_with(name) {
            return (silence, keep_marks, rest);
        }
        if let Some(tail) = tail.strip_prefix('!') {
            silence = ExSilence::MessagesAndErrors;
            rest = tail.trim_start_matches([' ', '\t', ':']);
        } else {
            if silence == ExSilence::Inherit {
                silence = ExSilence::Messages;
            }
            rest = tail.trim_start_matches([' ', '\t', ':']);
        }
    }
}
fn range_prefix(input: &str, magic: bool) -> Result<RangeSpec<'_>, ParseError> {
    let (_, _, input) = leading_ex_modifiers(input);
    let mut cursor = Cursor {
        text: input,
        at: 0,
        saturate_line_numbers: false,
        allow_unterminated_search: false,
        magic,
    };
    cursor.spaces();
    if cursor.peek() == Some(':') {
        cursor.take();
        cursor.spaces();
    }
    cursor.range()
}

/// 一つずつ解析できるため、後続コマンドのエラー前に成功した編集を保てる。
///
/// 構文検査用の厳格な解析で、`magic`は常に有効とする。実行時の解析
/// （`Executor`）と異なり、範囲外の行番号や閉じていない検索アドレスはエラーになる。
pub fn parse_next(input: &str) -> Result<Option<(ParsedCommand<'_>, &str)>, ParseError> {
    parse_next_with_mode(input, false, true, false, None)
}
pub(crate) fn parse_next_for_execution(
    input: &str,
    magic: bool,
) -> Result<Option<(ParsedCommand<'_>, &str)>, ParseError> {
    parse_next_with_mode(input, true, magic, false, None)
}
pub(crate) fn parse_next_text<'a>(
    input: &'a str,
    source: &rv_engine::ByteText,
    magic: bool,
    cpo_bar: bool,
) -> Result<Option<(ParsedCommand<'a>, &'a str)>, ParseError> {
    parse_next_with_mode(input, true, magic, cpo_bar, Some(source))
}
/// `execution`はNativeの実行時解析に合わせ、上限を超える行番号を飽和させ、
/// 閉じていない検索アドレスは入力の末尾までをパターンとして受け付ける。
fn parse_next_with_mode<'a>(
    input: &'a str,
    execution: bool,
    magic: bool,
    cpo_bar: bool,
    source: Option<&rv_engine::ByteText>,
) -> Result<Option<(ParsedCommand<'a>, &'a str)>, ParseError> {
    let mut cursor = Cursor {
        text: input,
        at: 0,
        saturate_line_numbers: execution,
        allow_unterminated_search: execution,
        magic,
    };
    cursor.spaces();
    if cursor.peek() == Some(':') {
        cursor.take();
        cursor.spaces();
    }
    let (silence, keep_marks, rest) = leading_ex_modifiers(&input[cursor.at..]);
    if silence != rv_engine::ExSilence::Inherit || keep_marks {
        cursor.at = input.len() - rest.len();
    }
    if cursor.peek().is_none() || cursor.peek() == Some('"') {
        return Ok(None);
    }
    let range = cursor.range()?;
    cursor.spaces();
    let name_at = cursor.at;
    cursor.at += command_name_len(&input[name_at..]);
    let name = &input[name_at..cursor.at];
    if range != RangeSpec::Default && name.len() >= 3 && "silent".starts_with(name) {
        return Err(ParseError {
            offset: name_at,
            message: crate::NO_RANGE_ALLOWED,
        });
    }
    let implicit = name.is_empty();
    let command = if implicit && (range != RangeSpec::Default || cursor.peek() == Some('|')) {
        resolve_command("print").expect("print definition")
    } else {
        resolve_command(name).ok_or(ParseError {
            offset: name_at,
            message: crate::UNSUPPORTED_COMMAND,
        })?
    };
    // substituteの!は区切り文字であり、強制指定ではない。
    let force = command.name != "substitute" && command.name != "!" && cursor.peek() == Some('!');
    if force {
        cursor.take();
    }
    if command.name != "!" {
        cursor.spaces();
    }
    let arguments = &input[cursor.at..];
    let read_shell = command.name == "read" && force;
    let (end, next) = if read_shell {
        shell_argument_end(arguments)
    } else {
        argument_end(arguments, command, magic, cpo_bar, source)
    };
    let terminator = arguments[end..].chars().next();
    let raw = &arguments[..end];
    let arguments = if command.bar_policy == BarPolicy::Keep
        || read_shell
        || command.bar_policy == BarPolicy::Substitute
        || !command.trailing_comment
    {
        raw
    } else {
        trim_argument(raw)
    };
    let remaining = next.map_or("", |next| &input[cursor.at + next..]);
    Ok(Some((
        ParsedCommand {
            range,
            command,
            implicit,
            force,
            silence,
            keep_marks,
            arguments,
            terminator,
        },
        remaining,
    )))
}

/// コマンド引数中の単一アドレスを解析し、未消費部分を返す。`magic`は有効とする。
pub fn parse_address(input: &str) -> Result<(Address<'_>, &str), ParseError> {
    parse_address_with_magic(input, true)
}
fn parse_address_with_magic(input: &str, magic: bool) -> Result<(Address<'_>, &str), ParseError> {
    let mut cursor = Cursor {
        text: input,
        at: 0,
        saturate_line_numbers: false,
        allow_unterminated_search: false,
        magic,
    };
    cursor.spaces();
    let address = cursor
        .address()?
        .ok_or_else(|| cursor.error("移動先のアドレスがありません"))?;
    cursor.spaces();
    Ok((address, &input[cursor.at..]))
}

pub fn parse_line(input: &str) -> Result<Vec<ParsedCommand<'_>>, ParseError> {
    let mut commands = Vec::new();
    let mut remaining = input;
    while !remaining.is_empty() {
        let parsed = parse_next(remaining).map_err(|mut error| {
            error.offset += input.len() - remaining.len();
            error
        })?;
        let Some((command, tail)) = parsed else { break };
        commands.push(command);
        remaining = tail;
    }
    Ok(commands)
}

#[cfg(test)]
mod command_table_tests {
    use super::{COMMANDS, CommandFlags, resolve_command};

    #[test]
    fn every_command_resolves_from_its_minimum_abbreviation() {
        for command in COMMANDS {
            assert!(
                command.name.starts_with(command.minimum),
                "{}",
                command.name
            );
            assert_eq!(
                resolve_command(command.minimum).map(|found| found.name),
                Some(command.name)
            );
        }
    }

    #[test]
    fn attribute_flags_imply_the_attributes_they_refine() {
        for command in COMMANDS {
            // Buffer-line addresses are checked only when a range is accepted.
            if command.has(CommandFlags::LINES) {
                assert!(command.has(CommandFlags::RANGE), "{}", command.name);
            }
            // `+cmd` is skipped only before arguments that end like filenames.
            if command.has(CommandFlags::CMDARG) {
                assert!(command.has(CommandFlags::FILES), "{}", command.name);
            }
        }
    }
}
