use std::{collections::HashMap, ffi::OsString, sync::LazyLock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OptionValue {
    Bool(bool),
    Int(i64),
    Str(OsString),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionScope {
    Global,
    Buffer,
    Window,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionTarget {
    Local,
    Global,
    Both,
}
/// What `:set` stores before reporting an error when a number is below the
/// option's `minimum`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BelowMinimum {
    /// Store the minimum itself.
    Clamp,
    /// Store this value instead (used by `report`).
    Value(i64),
}
#[derive(Clone, Debug)]
pub struct OptionDef {
    pub name: &'static str,
    pub short: Option<&'static str>,
    pub scope: OptionScope,
    pub expands_environment: bool,
    pub minimum: Option<i64>,
    pub below_minimum: BelowMinimum,
    pub default: OptionValue,
}
pub static OPTION_DEFS: LazyLock<Vec<OptionDef>> = LazyLock::new(|| {
    vec![
        OptionDef {
            name: "fileformats",
            short: Some("ffs"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("unix,dos".into()),
        },
        OptionDef {
            name: "viminfo",
            short: Some("vi"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("'100,<50,s10,h".into()),
        },
        OptionDef {
            name: "viminfofile",
            short: Some("vif"),
            scope: OptionScope::Global,
            expands_environment: true,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("".into()),
        },
        OptionDef {
            name: "fileencodings",
            short: Some("fencs"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("utf-8,cp932,euc-jp,latin1".into()),
        },
        OptionDef {
            name: "modified",
            short: Some("mod"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "modifiable",
            short: Some("ma"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "endofline",
            short: Some("eol"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "backspace",
            short: Some("bs"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("indent,eol,start".into()),
        },
        OptionDef {
            name: "esckeys",
            short: Some("ek"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "emacskeys",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "fileencoding",
            short: Some("fenc"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("".into()),
        },
        OptionDef {
            name: "fileformat",
            short: Some("ff"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("unix".into()),
        },
        OptionDef {
            name: "filetype",
            short: Some("ft"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("".into()),
        },
        OptionDef {
            name: "showtabline",
            short: Some("stal"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(1),
        },
        OptionDef {
            name: "laststatus",
            short: Some("ls"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(1),
        },
        OptionDef {
            name: "wildmenu",
            short: Some("wmnu"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "wildmode",
            short: Some("wim"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("full".into()),
        },
        OptionDef {
            name: "wildchar",
            short: Some("wc"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(9),
        },
        OptionDef {
            name: "wildcharm",
            short: Some("wcm"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(0),
        },
        OptionDef {
            name: "history",
            short: Some("hi"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: Some(0),
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(50),
        },
        OptionDef {
            name: "more",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "report",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: Some(0),
            below_minimum: BelowMinimum::Value(1),
            default: OptionValue::Int(2),
        },
        OptionDef {
            name: "joinspaces",
            short: Some("js"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "warn",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "startofline",
            short: Some("sol"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "hidden",
            short: Some("hid"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "autoread",
            short: Some("ar"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "autowrite",
            short: Some("aw"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "autowriteall",
            short: Some("awa"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "splitbelow",
            short: Some("sb"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "splitright",
            short: Some("spr"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "readonly",
            short: Some("ro"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "binary",
            short: Some("bin"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "paste",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "pastetoggle",
            short: Some("pt"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "expandtab",
            short: Some("et"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "textwidth",
            short: Some("tw"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(0),
        },
        OptionDef {
            name: "wrapmargin",
            short: Some("wm"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(0),
        },
        OptionDef {
            name: "modeline",
            short: Some("ml"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "modelines",
            short: Some("mls"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(5),
        },
        OptionDef {
            name: "cursorline",
            short: Some("cul"),
            scope: OptionScope::Window,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "number",
            short: Some("nu"),
            scope: OptionScope::Window,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "numberwidth",
            short: Some("nuw"),
            scope: OptionScope::Window,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(4),
        },
        OptionDef {
            name: "ruler",
            short: Some("ru"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "scroll",
            short: Some("scr"),
            scope: OptionScope::Window,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(0),
        },
        OptionDef {
            name: "tabstop",
            short: Some("ts"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(crate::cells::DEFAULT_TABSTOP.get() as i64),
        },
        OptionDef {
            name: "autoindent",
            short: Some("ai"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "shiftround",
            short: Some("sr"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "softtabstop",
            short: Some("sts"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(0),
        },
        OptionDef {
            name: "smarttab",
            short: Some("sta"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "paragraphs",
            short: Some("para"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str(crate::extra_motion::DEFAULT_PARAGRAPHS.into()),
        },
        OptionDef {
            name: "sections",
            short: Some("sect"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str(crate::extra_motion::DEFAULT_SECTIONS.into()),
        },
        OptionDef {
            name: "nrformats",
            short: Some("nf"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("bin,octal,hex".into()),
        },
        OptionDef {
            name: "shiftwidth",
            short: Some("sw"),
            scope: OptionScope::Buffer,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(8),
        },
        OptionDef {
            name: "shortmess",
            short: Some("shm"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("filnxtToOS".into()),
        },
        OptionDef {
            name: "showmode",
            short: Some("smd"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "ambiwidth",
            short: Some("ambw"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("single".into()),
        },
        OptionDef {
            name: "incsearch",
            short: Some("is"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "hlsearch",
            short: Some("hls"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "wrapscan",
            short: Some("ws"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "isident",
            short: Some("isi"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("@,48-57,_,192-255".into()),
        },
        OptionDef {
            name: "isfname",
            short: Some("isf"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("@,48-57,/,.,-,_,+,,,#,$,%,~,=".into()),
        },
        OptionDef {
            name: "wildignore",
            short: Some("wig"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "fileignorecase",
            short: Some("fic"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "wildignorecase",
            short: Some("wic"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "suffixes",
            short: Some("su"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str(".bak,~,.o,.h,.info,.swp,.obj".into()),
        },
        OptionDef {
            name: "cpoptions",
            short: Some("cpo"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Str("aABceFs".into()),
        },
        OptionDef {
            name: "gdefault",
            short: Some("gd"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "edcompatible",
            short: Some("ed"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "magic",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "ignorecase",
            short: Some("ic"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "smartcase",
            short: Some("scs"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "maxmapdepth",
            short: Some("mmd"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: Some(0),
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(1000),
        },
        OptionDef {
            name: "timeout",
            short: Some("to"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "ttimeout",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "timeoutlen",
            short: Some("tm"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: Some(0),
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(1000),
        },
        OptionDef {
            name: "ttimeoutlen",
            short: Some("ttm"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            default: OptionValue::Int(-1),
        },
        OptionDef {
            name: "errorformat",
            short: Some("efm"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str("%*[^\"]\"%f\"%*\\D%l: %m,\"%f\"%*\\D%l: %m,%-Gg%\\?make[%*\\d]: *** [%f:%l:%m,%-Gg%\\?make: *** [%f:%l:%m,%-G%f:%l: (Each undeclared identifier is reported only once,%-G%f:%l: for each function it appears in.),%-GIn file included from %f:%l:%c:,%-GIn file included from %f:%l:%c\\,,%-GIn file included from %f:%l:%c,%-GIn file included from %f:%l,%-G%*[ ]from %f:%l:%c,%-G%*[ ]from %f:%l:,%-G%*[ ]from %f:%l\\,,%-G%*[ ]from %f:%l,%f:%l:%c:%m,%f(%l):%m,%f:%l:%m,\"%f\"\\, line %l%*\\D%c%*[^ ] %m,%D%*\\a[%*\\d]: Entering directory %*[`']%f',%X%*\\a[%*\\d]: Leaving directory %*[`']%f',%D%*\\a: Entering directory %*[`']%f',%X%*\\a: Leaving directory %*[`']%f',%DMaking %*\\a in %f,%f|%l| %m".into()),
        },
        OptionDef {
            name: "errorfile",
            short: Some("ef"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: true,
            default: OptionValue::Str("errors.err".into()),
        },
        OptionDef {
            name: "grepformat",
            short: Some("gfm"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str("%f:%l:%m,%f:%l%m,%f  %l%m".into()),
        },
        OptionDef {
            name: "grepprg",
            short: Some("gp"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: true,
            default: OptionValue::Str("grep -n $* /dev/null".into()),
        },
        OptionDef {
            name: "makeprg",
            short: Some("mp"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: true,
            default: OptionValue::Str("make".into()),
        },
        OptionDef {
            name: "shellpipe",
            short: Some("sp"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str("2>&1| tee".into()),
        },
        OptionDef {
            name: "shell",
            short: Some("sh"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: true,
            default: OptionValue::Str("/bin/sh".into()),
        },
        OptionDef {
            name: "shelltemp",
            short: Some("stmp"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "shellredir",
            short: Some("srr"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str(">%s 2>&1".into()),
        },
        OptionDef {
            name: "shellquote",
            short: Some("shq"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellxquote",
            short: Some("sxq"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellxescape",
            short: Some("sxe"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellcmdflag",
            short: Some("shcf"),
            scope: OptionScope::Global,
            minimum: None,
            below_minimum: BelowMinimum::Clamp,
            expands_environment: false,
            default: OptionValue::Str("-c".into()),
        },
    ]
});

pub fn option_definition(name: &str) -> Option<&'static OptionDef> {
    OPTION_DEFS
        .iter()
        .find(|def| def.name == name || def.short == Some(name))
}

pub(super) type OptionValues = HashMap<&'static str, OptionValue>;

pub(super) struct Options {
    values: HashMap<&'static str, OptionValue>,
    defaults: HashMap<&'static str, OptionValue>,
    redirect_was_set: bool,
    ambiwidth_was_set: bool,
    paste_effects_active: bool,
}
impl Default for Options {
    fn default() -> Self {
        let defaults: HashMap<_, _> = OPTION_DEFS
            .iter()
            .map(|def| (def.name, def.default.clone()))
            .collect();
        Self {
            values: defaults.clone(),
            defaults,
            redirect_was_set: false,
            ambiwidth_was_set: false,
            paste_effects_active: false,
        }
    }
}

fn validate_viminfo(value: &std::ffi::OsStr) -> Result<(), String> {
    let value = value.as_encoded_bytes();
    if value.is_empty() {
        return Ok(());
    }
    let mut marks = false;
    let mut parts = value.split(|&byte| byte == b',').peekable();
    while let Some(part) = parts.next() {
        match part {
            [b'n', ..] => break,
            [b'r', ..] => continue,
            [] if parts.peek().is_none() => break,
            [] => return Err("E539: Illegal character <,>".into()),
            [flag, argument @ ..] => match flag {
                b'!' | b'h' | b'c' if argument.is_empty() => {}
                b'%' if argument.iter().all(u8::is_ascii_digit) => {}
                b'\'' | b'"' | b'/' | b':' | b'<' | b'@' | b'f' | b's' => {
                    if !argument.first().is_some_and(u8::is_ascii_digit) {
                        return Err(format!(
                            "E526: Missing number after <{}>",
                            char::from(*flag)
                        ));
                    }
                    if !argument.iter().all(u8::is_ascii_digit) {
                        return Err("E527: Missing comma".into());
                    }
                    marks |= *flag == b'\'';
                }
                b'!' | b'h' | b'c' | b'%' => return Err("E527: Missing comma".into()),
                _ => return Err(format!("E539: Illegal character <{}>", char::from(*flag))),
            },
        }
    }
    if marks {
        Ok(())
    } else {
        Err("E528: Must specify a ' value".into())
    }
}

// New buffers inherit these saved values. The saved expandtab is buffer-local.
const INHERITED_BINARY_OPTIONS: [&str; 3] = [
    "textwidth_before_binary",
    "wrapmargin_before_binary",
    "modeline_before_binary",
];

pub(super) fn update_options_for_binary(values: &mut OptionValues, was_binary: bool, binary: bool) {
    for (name, saved, default) in [
        (
            "expandtab",
            "expandtab_before_binary",
            OptionValue::Bool(false),
        ),
        (
            "textwidth",
            INHERITED_BINARY_OPTIONS[0],
            OptionValue::Int(0),
        ),
        (
            "wrapmargin",
            INHERITED_BINARY_OPTIONS[1],
            OptionValue::Int(0),
        ),
        (
            "modeline",
            INHERITED_BINARY_OPTIONS[2],
            OptionValue::Bool(false),
        ),
    ] {
        if binary {
            if !was_binary {
                values.insert(saved, values[name].clone());
            }
            values.insert(name, default);
        } else if was_binary {
            values.insert(name, values.get(saved).cloned().unwrap_or(default));
        }
    }
}

const PASTE_BUFFER_OPTIONS: [(&str, &str, OptionValue); 5] = [
    (
        "autoindent",
        "autoindent_before_paste",
        OptionValue::Bool(false),
    ),
    (
        "softtabstop",
        "softtabstop_before_paste",
        OptionValue::Int(0),
    ),
    (
        "expandtab",
        "expandtab_before_paste",
        OptionValue::Bool(false),
    ),
    ("textwidth", "textwidth_before_paste", OptionValue::Int(0)),
    ("wrapmargin", "wrapmargin_before_paste", OptionValue::Int(0)),
];

fn update_paste_options(values: &mut OptionValues, was_paste: bool, paste: bool, global: bool) {
    for (name, saved, fallback) in PASTE_BUFFER_OPTIONS {
        if paste {
            if !was_paste {
                values.insert(saved, values[name].clone());
            }
            if !global || name != "expandtab" {
                values.insert(name, fallback);
            }
        } else if was_paste && let Some(previous) = values.remove(saved) {
            values.insert(name, previous);
        }
    }
}

impl Options {
    pub(super) fn scope_values(&self, scope: OptionScope) -> OptionValues {
        let mut values: OptionValues = OPTION_DEFS
            .iter()
            .filter(|def| def.scope == scope && def.name != "scroll")
            .map(|def| (def.name, self.values[def.name].clone()))
            .collect();
        if scope == OptionScope::Buffer {
            values.extend(
                INHERITED_BINARY_OPTIONS
                    .into_iter()
                    .chain(PASTE_BUFFER_OPTIONS.map(|(_, saved, _)| saved))
                    .filter_map(|name| self.values.get(name).cloned().map(|value| (name, value))),
            );
        }
        values
    }
}
impl super::Editor {
    pub fn paste_enabled(&self) -> bool {
        self.options.values["paste"] == OptionValue::Bool(true)
    }
    pub fn show_mode(&self) -> bool {
        self.options.values["showmode"] == OptionValue::Bool(true)
    }
    pub(crate) fn short_message(&self, flag: u8) -> bool {
        let Some(OptionValue::Str(value)) = self.option("shortmess") else {
            unreachable!("shortmess type");
        };
        let flags = value.as_encoded_bytes();
        flags.contains(&flag) || b"rmfixlnw".contains(&flag) && flags.contains(&b'a')
    }
    pub fn ruler_enabled(&self) -> bool {
        self.options.values["ruler"] == OptionValue::Bool(true)
    }
    pub fn ruler_column(&self) -> u16 {
        self.ruler_reserved_column().max(self.cols.div_ceil(2))
    }
    fn ruler_reserved_column(&self) -> u16 {
        // Vim reserves 17 columns for the ruler and one for terminal wrap.
        self.cols.saturating_sub(18).max(1)
    }
    pub(super) fn message_footer_columns(&self) -> u16 {
        if self.ruler_enabled() && self.status_line_rows() == 0 {
            self.ruler_reserved_column()
        } else {
            self.cols
        }
    }

    pub fn ensure_modifiable(&self) -> Result<(), String> {
        if self.option("modifiable") == Some(&OptionValue::Bool(true)) {
            Ok(())
        } else {
            Err("E21: Cannot make changes, 'modifiable' is off".into())
        }
    }

    pub(super) fn reject_unmodifiable(&mut self) -> bool {
        if let Err(message) = self.ensure_modifiable() {
            self.report_text_cursor_message(message);
            self.flush_generated_input();
            true
        } else {
            false
        }
    }

    /// all&は変更済みflagを戻すが、個別nomodifiedと違って形式の保存基準を更新しない。
    pub fn reset_modified_option_with_target(&mut self, target: OptionTarget) {
        if target != OptionTarget::Local {
            self.options
                .values
                .insert("modified", OptionValue::Bool(false));
        }
        if target != OptionTarget::Global {
            let buffer = self.windows[self.active_window].buffer;
            self.buffer_options
                .get_mut(&buffer)
                .expect("buffer options")
                .insert("modified", OptionValue::Bool(false));
            let saved = self.saved_versions.get(&buffer).copied().unwrap_or(0);
            self.buffers[buffer].set_modified(false, saved);
        }
    }
    pub(super) fn report_threshold(&self) -> usize {
        match self.option("report") {
            Some(OptionValue::Int(value)) => usize::try_from(*value).unwrap_or(usize::MAX),
            _ => unreachable!("report is an integer option"),
        }
    }
    pub fn ambiwidth(&self) -> crate::Ambiwidth {
        if matches!(self.option("ambiwidth"), Some(OptionValue::Str(value)) if value == "double") {
            crate::Ambiwidth::Double
        } else {
            crate::Ambiwidth::Single
        }
    }
    pub fn should_probe_ambiwidth(&self) -> bool {
        !self.options.ambiwidth_was_set
    }
    pub(super) fn apply_terminal_ambiwidth(&mut self, column: u16) {
        if column != 3
            || !self.should_probe_ambiwidth()
            || self.ambiwidth() == crate::Ambiwidth::Double
        {
            return;
        }
        self.set_option("ambiwidth", OptionValue::Str("double".into()))
            .expect("valid terminal ambiwidth");
        self.options.ambiwidth_was_set = false;
        self.request_terminal_redraw();
    }
    pub fn tabstop(&self) -> std::num::NonZeroUsize {
        let Some(OptionValue::Int(stop)) = self.option("tabstop") else {
            unreachable!("tabstop type");
        };
        usize::try_from(*stop as i32)
            .ok()
            .and_then(std::num::NonZeroUsize::new)
            .unwrap_or(crate::cells::DEFAULT_TABSTOP)
    }
    pub fn text_metrics(&self) -> crate::TextMetrics {
        self.text_metrics_with_gutter(self.number_gutter_width(), self.tabstop())
    }
    pub(super) fn text_metrics_with_gutter(
        &self,
        gutter: u16,
        tabstop: std::num::NonZeroUsize,
    ) -> crate::TextMetrics {
        crate::TextMetrics {
            columns: self.cols.saturating_sub(gutter),
            continuation_columns: if self.cpoptions_contains(b'n') {
                self.cols
            } else {
                0
            },
            ambiwidth: self.ambiwidth(),
            tabstop,
        }
    }
    pub(super) fn minimum_number_width(&self) -> Option<u16> {
        (self.option("number") == Some(&OptionValue::Bool(true)))
            .then(|| self.number_width_option())
    }
    pub(super) fn number_width_option(&self) -> u16 {
        let Some(OptionValue::Int(width)) = self.option("numberwidth") else {
            unreachable!("numberwidth type");
        };
        (*width).clamp(1, i64::from(u16::MAX)) as u16
    }
    pub(super) fn gutter_for_lines(lines: usize, width: Option<u16>) -> u16 {
        let Some(width) = width else {
            return 0;
        };
        let digits = lines.max(1).ilog10() as u16 + 1;
        (digits + 1).max(width)
    }
    pub fn number_gutter_width(&self) -> u16 {
        Self::gutter_for_lines(self.buffer().line_count(), self.minimum_number_width())
    }
    pub fn presentation_number_gutter_width(&self) -> u16 {
        let width = self.history_output.as_ref().map_or_else(
            || self.minimum_number_width(),
            |output| output.background.number_width,
        );
        Self::gutter_for_lines(self.presentation_buffer().line_count(), width)
    }
    pub fn presentation_text_metrics(&self) -> crate::TextMetrics {
        self.text_metrics_with_gutter(
            self.presentation_number_gutter_width(),
            self.history_output
                .as_ref()
                .map_or_else(|| self.tabstop(), |output| output.background.tabstop),
        )
    }
    pub fn message_paging_enabled(&self) -> bool {
        matches!(self.option("more"), Some(OptionValue::Bool(true)))
    }
    pub fn status_line_rows(&self) -> u16 {
        u16::from(self.rows > 1 && self.option("laststatus") == Some(&OptionValue::Int(2)))
    }
    pub fn option(&self, name: &str) -> Option<&OptionValue> {
        let def = option_definition(name)?;
        if def.name == "modified" {
            static VALUES: [OptionValue; 2] = [OptionValue::Bool(false), OptionValue::Bool(true)];
            return Some(&VALUES[usize::from(self.is_modified())]);
        }
        if is_global_local(def.name)
            && let Some(value) = self.local_quickfix_option(def.name)
        {
            return Some(value);
        }
        self.window_option(&self.windows[self.active_window], def)
    }

    /// The buffer-local value of a global-local option ('makeprg',
    /// 'grepprg', 'errorformat'), when one is set.
    fn local_quickfix_option(&self, name: &str) -> Option<&OptionValue> {
        let buffer = self.windows[self.active_window].buffer;
        self.buffer_options
            .get(&buffer)?
            .get(name)
            .filter(|value| !matches!(value, OptionValue::Str(text) if text.is_empty()))
    }

    /// The value `:setlocal {option}?` shows: for a global-local option the
    /// local value, empty when the buffer uses the global one.
    pub fn option_for_target(&self, name: &str, target: OptionTarget) -> Option<&OptionValue> {
        static EMPTY: std::sync::LazyLock<OptionValue> =
            std::sync::LazyLock::new(|| OptionValue::Str("".into()));
        let def = option_definition(name)?;
        match target {
            OptionTarget::Global => self.global_option(name),
            OptionTarget::Local if is_global_local(def.name) => {
                Some(self.local_quickfix_option(def.name).unwrap_or(&EMPTY))
            }
            _ => self.option(name),
        }
    }

    fn window_option<'a>(
        &'a self,
        window: &'a crate::Window,
        def: &OptionDef,
    ) -> Option<&'a OptionValue> {
        if def.name == "scroll" {
            return Some(&window.scroll);
        }
        match def.scope {
            OptionScope::Global => self.options.values.get(def.name),
            OptionScope::Buffer => self.buffer_options.get(&window.buffer)?.get(def.name),
            OptionScope::Window => window.options.get(&window.buffer)?.get(def.name),
        }
    }
    pub fn window_cursorline_enabled(&self, window: crate::WindowId) -> bool {
        let definition = option_definition("cursorline").expect("cursorline option");
        self.windows
            .get(window)
            .and_then(|window| self.window_option(window, definition))
            == Some(&OptionValue::Bool(true))
    }

    pub fn window_text_metrics(
        &self,
        window: crate::WindowId,
        columns: u16,
    ) -> Option<(crate::TextMetrics, u16)> {
        let window = self.windows.get(window)?;
        let option = |name| self.window_option(window, option_definition(name)?);
        let number_width = match (option("number"), option("numberwidth")) {
            (Some(OptionValue::Bool(true)), Some(OptionValue::Int(width))) => {
                Some((*width).clamp(1, i64::from(u16::MAX)) as u16)
            }
            _ => None,
        };
        let gutter = Self::gutter_for_lines(self.buffers[window.buffer].line_count(), number_width);
        let tabstop = match option("tabstop") {
            Some(OptionValue::Int(value)) => usize::try_from(*value)
                .ok()
                .and_then(std::num::NonZeroUsize::new),
            _ => None,
        }
        .unwrap_or(crate::cells::DEFAULT_TABSTOP);
        let metrics = crate::TextMetrics {
            columns: columns.saturating_sub(gutter),
            continuation_columns: if self.cpoptions_contains(b'n') {
                columns
            } else {
                0
            },
            ambiwidth: self.ambiwidth(),
            tabstop,
        };
        Some((metrics, gutter))
    }
    pub fn global_option(&self, name: &str) -> Option<&OptionValue> {
        let definition = option_definition(name)?;
        if definition.scope == OptionScope::Window {
            self.windows[self.active_window]
                .option_defaults
                .get(definition.name)
        } else {
            self.options.values.get(definition.name)
        }
    }
    pub fn option_is_default(&self, name: &str, target: OptionTarget) -> bool {
        let Some(def) = option_definition(name) else {
            return true;
        };
        if def.name == "modified" && target != OptionTarget::Global {
            return !self.buffer_text_is_modified(self.windows[self.active_window].buffer);
        }
        let value = if target == OptionTarget::Global {
            self.global_option(name)
        } else {
            self.option(name)
        };
        value == self.options.defaults.get(def.name)
    }
    pub(super) fn ensure_window_options(
        &mut self,
        window: crate::WindowId,
        buffer: crate::BufferId,
    ) {
        let window = &mut self.windows[window];
        window
            .options
            .entry(buffer)
            .or_insert_with(|| window.option_defaults.clone());
    }
    pub fn set_option(&mut self, name: &str, value: OptionValue) -> Result<(), String> {
        self.set_option_with_target(name, value, OptionTarget::Both)
    }

    fn set_scroll(&mut self, lines: i64, target: OptionTarget) -> Result<(), String> {
        let height = self.scroll_height();
        let invalid = target != OptionTarget::Global && (lines < 0 || lines > i64::from(height));
        let value = if invalid || (target != OptionTarget::Global && lines == 0) {
            crate::half_page::default_scroll(height)
        } else {
            OptionValue::Int(lines)
        };
        if target != OptionTarget::Global {
            self.windows[self.active_window].scroll = value.clone();
        }
        if target != OptionTarget::Local {
            self.windows[self.active_window]
                .option_defaults
                .insert("scroll", value);
        }
        if invalid {
            return Err("E49: Invalid scroll size".into());
        }
        Ok(())
    }

    pub fn set_option_with_target(
        &mut self,
        name: &str,
        value: OptionValue,
        target: OptionTarget,
    ) -> Result<(), String> {
        let def = option_definition(name).ok_or_else(|| format!("不明なオプションです: {name}"))?;
        let numeric =
            matches!(value, OptionValue::Int(_)) && matches!(def.default, OptionValue::Int(_));
        if def.name == "hlsearch" {
            // Setting 'hlsearch' (even to its current value) ends :nohlsearch.
            self.resume_search_highlights();
        }
        let result = self.assign_option(def, value, target);
        if numeric && matches!(self.option("sw"), Some(OptionValue::Int(value)) if *value < 0) {
            let shiftwidth_target = if def.name == "shiftwidth" && target == OptionTarget::Both {
                OptionTarget::Both
            } else {
                OptionTarget::Local
            };
            let def_shiftwidth = option_definition("shiftwidth").expect("declared shiftwidth");
            let fallback = self.option("ts").expect("declared tabstop").clone();
            self.assign_option(def_shiftwidth, fallback, shiftwidth_target)?;
            return result.and(Err("E487: Argument must be positive".into()));
        }
        result
    }

    fn assign_option(
        &mut self,
        def: &OptionDef,
        mut value: OptionValue,
        target: OptionTarget,
    ) -> Result<(), String> {
        if std::mem::discriminant(&def.default) != std::mem::discriminant(&value) {
            return Err(format!("オプションの型が違います: {}", def.name));
        }
        if is_global_local(def.name) {
            // `:setlocal` sets the buffer's value, `:set` the global one and
            // clears the buffer's, `:setglobal` only the global one.
            let buffer = self.windows[self.active_window].buffer;
            let local = self
                .buffer_options
                .get_mut(&buffer)
                .expect("buffer options");
            match target {
                OptionTarget::Local => {
                    local.insert(def.name, value);
                    return Ok(());
                }
                OptionTarget::Both => {
                    local.remove(def.name);
                }
                OptionTarget::Global => {}
            }
            self.options.values.insert(def.name, value);
            return Ok(());
        }
        if def.name == "scroll" {
            let OptionValue::Int(lines) = value else {
                unreachable!("scroll type");
            };
            return self.set_scroll(lines, target);
        }
        if def.name == "binary" {
            let OptionValue::Bool(binary) = value else {
                unreachable!("binary type");
            };
            let buffer = self.windows[self.active_window].buffer;
            let was_binary = self.binary_for(buffer);
            if target == OptionTarget::Both {
                update_options_for_binary(&mut self.options.values, was_binary, binary);
            }
            if target != OptionTarget::Local {
                self.options
                    .values
                    .insert("binary", OptionValue::Bool(binary));
            }
            if target != OptionTarget::Global {
                self.set_buffer_binary(buffer, binary, true);
            }
            return Ok(());
        }
        if def.name == "paste" {
            let OptionValue::Bool(paste) = value else {
                unreachable!("paste type");
            };
            let was_paste = std::mem::replace(&mut self.options.paste_effects_active, paste);
            update_paste_options(&mut self.options.values, was_paste, paste, true);
            for values in self.buffer_options.values_mut() {
                update_paste_options(values, was_paste, paste, false);
            }
            self.options.values.insert("paste", value);
            return Ok(());
        }
        if def.name == "pastetoggle" {
            use std::os::unix::ffi::OsStrExt;
            let OptionValue::Str(keys) = &value else {
                unreachable!("pastetoggle type");
            };
            self.paste_toggle_keys = crate::decode_pastetoggle(keys.as_bytes())
                .into_iter()
                .map(|key| crate::pastetoggle::key(key.code, key.modifiers))
                .collect();
        }
        if target != OptionTarget::Global && matches!(def.name, "fileencoding" | "fileformat") {
            self.ensure_modifiable()?;
        }
        let manual_modified = if def.name == "modified" && target != OptionTarget::Global {
            let OptionValue::Bool(value) = &value else {
                unreachable!("modified type")
            };
            Some(*value)
        } else {
            None
        };
        if def.name == "fileencoding" {
            use std::os::unix::ffi::{OsStrExt, OsStringExt};
            let OptionValue::Str(name) = &value else {
                unreachable!("encoding type")
            };
            value = OptionValue::Str(OsString::from_vec(
                rv_core::Encoding::from_name(&rv_core::ByteText::from_bytes(name.as_bytes()))
                    .name_bytes(),
            ));
        }
        if matches!(def.name, "cpoptions" | "shortmess") {
            use std::os::unix::ffi::{OsStrExt, OsStringExt};
            let allowed: &[u8] = if def.name == "shortmess" {
                b"rmfixlnwaWtToOsAIcqFS"
            } else {
                br"!#$%&*+-./;<>ABCDEFHIJKLMOPRSWXZ\abcdefgijklmnopqrstuvwxy{|"
            };
            let OptionValue::Str(flags) = &value else {
                unreachable!("flag list type");
            };
            let mut kept = [false; 128];
            let mut unique = Vec::new();
            for &flag in flags.as_bytes() {
                if !allowed.contains(&flag) {
                    return Err(format!("E539: Illegal character <{}>", char::from(flag)));
                }
            }
            for &flag in flags.as_bytes().iter().rev() {
                if !std::mem::replace(&mut kept[usize::from(flag)], true) {
                    unique.push(flag);
                }
            }
            unique.reverse();
            value = OptionValue::Str(OsString::from_vec(unique));
        }
        if def.name == "fileformat" {
            use std::os::unix::ffi::OsStrExt;
            let OptionValue::Str(name) = &value else {
                unreachable!("format type")
            };
            if !matches!(name.as_bytes(), b"" | b"unix" | b"dos" | b"mac") {
                return Err("fileformatの値が無効です".into());
            }
        }
        if def.name == "filetype" {
            use std::os::unix::ffi::OsStrExt;
            let OptionValue::Str(name) = &value else {
                unreachable!("filetype type")
            };
            if !name
                .as_bytes()
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
            {
                return Err("E474: Invalid argument".into());
            }
        }
        if def.name == "backspace" {
            use std::os::unix::ffi::OsStrExt;
            let OptionValue::Str(value) = &value else {
                unreachable!("backspace type")
            };
            let valid = match value.as_bytes() {
                [b'0'..=b'3'] => true,
                [b'0'..=b'9', ..] => false,
                items => items
                    .split(|&byte| byte == b',')
                    .all(|item| matches!(item, b"" | b"indent" | b"eol" | b"start" | b"nostop")),
            };
            if !valid {
                return Err("E474: Invalid argument".into());
            }
        }
        if def.name == "nrformats" {
            use std::os::unix::ffi::OsStrExt;
            let OptionValue::Str(value) = &value else {
                unreachable!("nrformats type")
            };
            let valid = value.as_bytes().split(|&byte| byte == b',').all(|item| {
                matches!(
                    item,
                    b"" | b"alpha" | b"octal" | b"hex" | b"bin" | b"unsigned"
                )
            });
            if !valid {
                return Err("E474: Invalid argument".into());
            }
        }
        if def.name == "fileformats" {
            let OptionValue::Str(value) = &value else {
                unreachable!("fileformats type")
            };
            crate::FileFormats::parse(value)?;
        }
        let changed_file_options = (target != OptionTarget::Global
            && matches!(def.name, "fileencoding" | "fileformat" | "endofline"))
        .then(|| self.file_options());
        let old_number_gutter = (def.name == "numberwidth" && target != OptionTarget::Global)
            .then(|| self.number_gutter_width());
        if let (Some(minimum), OptionValue::Int(number)) = (def.minimum, &value)
            && *number < minimum
        {
            let fallback = match def.below_minimum {
                BelowMinimum::Clamp => OptionValue::Int(minimum),
                BelowMinimum::Value(value) => OptionValue::Int(value),
            };
            self.assign_option(def, fallback, target)?;
            if matches!(def.name, "history" | "report" | "timeoutlen") {
                return Err("E487: Argument must be positive".into());
            }
            return Err(format!("{}は{}以上にしてください", def.name, minimum));
        }
        if def.name == "history" && matches!(value, OptionValue::Int(n) if n > 10000) {
            self.assign_option(def, OptionValue::Int(10000), target)?;
            return Err("historyは10000以下にしてください".into());
        }
        if def.name == "tabstop"
            && target != OptionTarget::Global
            && matches!(value, OptionValue::Int(..=0))
        {
            self.assign_option(def, def.default.clone(), target)?;
            return Err("E487: Argument must be positive".into());
        }
        if def.name == "numberwidth"
            && target != OptionTarget::Global
            && let OptionValue::Int(width) = value
            && !(1..=20).contains(&width)
        {
            self.assign_option(def, OptionValue::Int(width.clamp(1, 20)), target)?;
            return Err(if width < 1 {
                "E487: Argument must be positive".into()
            } else {
                "E474: Invalid argument".into()
            });
        }
        if def.name == "textwidth"
            && target != OptionTarget::Global
            && matches!(value, OptionValue::Int(n) if n < 0)
        {
            self.assign_option(def, OptionValue::Int(0), target)?;
            return Err("E487: Argument must be positive".into());
        }
        if def.name == "ambiwidth"
            && !matches!(&value, OptionValue::Str(value) if value == "single" || value == "double")
        {
            return Err("ambiwidthはsingleまたはdoubleにしてください".into());
        }
        if def.name == "wildmode"
            && let OptionValue::Str(mode) = &value
            && crate::command_line_completion::parse_wildmode(mode).is_none()
        {
            return Err("E474: Invalid argument".into());
        }
        if def.name == "viminfo" {
            let OptionValue::Str(value) = &value else {
                unreachable!("viminfo type");
            };
            validate_viminfo(value)?;
        }
        if def.name == "isfname" {
            let OptionValue::Str(value) = &value else {
                unreachable!("isfname type")
            };
            crate::FilenameCharacters::parse(value)?;
        }
        if def.name == "isident" {
            let OptionValue::Str(value) = &value else {
                unreachable!("isident type")
            };
            crate::IdentifierCharacters::parse(value)?;
        }
        if def.name == "shellredir" {
            self.options.redirect_was_set = true;
        }
        if def.name == "readonly"
            && value == OptionValue::Bool(true)
            && target != OptionTarget::Global
        {
            self.readonly_warned
                .remove(&self.windows[self.active_window].buffer);
        }
        let setting_ambiwidth = def.name == "ambiwidth";
        let changed_width = setting_ambiwidth && self.option(def.name) != Some(&value);
        self.options.ambiwidth_was_set |= setting_ambiwidth;
        let changed_tabstop = def.name == "tabstop"
            && target != OptionTarget::Global
            && self.option(def.name) != Some(&value);
        let old_laststatus = (def.name == "laststatus").then(|| self.option(def.name).cloned());
        let old_tab_rows = (def.name == "showtabline").then(|| self.tab_line_rows());
        match (def.name, &value) {
            ("timeoutlen", OptionValue::Int(value)) => {
                self.timeoutlen = std::time::Duration::from_millis(*value as u64);
            }
            ("ttimeoutlen", OptionValue::Int(value)) => {
                self.ttimeoutlen =
                    (*value >= 0).then(|| std::time::Duration::from_millis(*value as u64));
            }
            _ => {}
        }
        if def.scope == OptionScope::Window {
            if target != OptionTarget::Local {
                self.windows[self.active_window]
                    .option_defaults
                    .insert(def.name, value.clone());
            }
        } else if def.scope == OptionScope::Global || target != OptionTarget::Local {
            self.options.values.insert(def.name, value.clone());
        }
        if let Some(rows) = old_tab_rows {
            self.update_tab_line(rows);
        }
        if old_laststatus.is_some_and(|before| before.as_ref() != self.option(def.name)) {
            self.reset_scroll_for_height();
        }
        if target != OptionTarget::Global {
            let window = &mut self.windows[self.active_window];
            match def.scope {
                OptionScope::Global => {}
                OptionScope::Buffer => {
                    self.buffer_options
                        .get_mut(&window.buffer)
                        .expect("buffer options")
                        .insert(def.name, value);
                }
                OptionScope::Window => {
                    window
                        .options
                        .get_mut(&window.buffer)
                        .expect("window buffer options")
                        .insert(def.name, value);
                }
            }
        }
        if let Some(mut options) = changed_file_options {
            use std::os::unix::ffi::OsStrExt;
            let buffer = self.windows[self.active_window].buffer;
            match (def.name, self.option(def.name)) {
                ("endofline", Some(OptionValue::Bool(value))) => options.endofline = *value,
                ("fileencoding", Some(OptionValue::Str(name))) => {
                    options.encoding = rv_core::Encoding::from_name(
                        &rv_core::ByteText::from_bytes(name.as_bytes()),
                    );
                }
                ("fileformat", Some(OptionValue::Str(name))) => {
                    options.format = match name.as_bytes() {
                        b"" => rv_core::FileFormat::Empty,
                        b"dos" => rv_core::FileFormat::Dos,
                        b"mac" => rv_core::FileFormat::Mac,
                        _ => rv_core::FileFormat::Unix,
                    };
                }
                _ => unreachable!("file option type"),
            }
            self.set_file_options_for(buffer, options);
        }
        if let Some(value) = manual_modified {
            self.set_buffer_modified(self.windows[self.active_window].buffer, value);
        }
        let changed_number_gutter =
            old_number_gutter.is_some_and(|width| width != self.number_gutter_width());
        if (def.name == "number" && target != OptionTarget::Global) || changed_number_gutter {
            self.windows[self.active_window].top_screen_row = 0;
        }
        if matches!(def.name, "number" | "ambiwidth") || changed_number_gutter || changed_tabstop {
            let window = &mut self.windows[self.active_window];
            if !matches!(window.desired_column, Some(crate::motion::Column::End)) {
                window.desired_column = None;
            }
        }
        if def.name == "more" {
            let paging = self.message_paging_enabled();
            if let Some(output) = self.history_output.as_mut() {
                output.set_paging_enabled(paging, self.cols, self.rows);
            }
        }
        if changed_width {
            for (_, window) in &mut self.windows {
                window.top_screen_row = 0;
            }
            self.resize_command_line_echo();
            let width = self.ambiwidth();
            if let Some(output) = self.history_output.as_mut() {
                output.set_ambiwidth(width, self.cols, self.rows);
            }
        }
        Ok(())
    }
    pub fn set_option_default(&mut self, name: &str, value: OptionValue) -> Result<(), String> {
        self.set_option(name, value.clone())?;
        if option_definition(name).expect("validated option").name == "shell"
            && !self.options.redirect_was_set
        {
            use std::os::unix::ffi::OsStrExt;
            let OptionValue::Str(shell) = &value else {
                unreachable!("shell type")
            };
            let first = shell
                .as_bytes()
                .split(|b| matches!(b, b' ' | b'\t'))
                .next()
                .expect("first shell word");
            let tail = first.rsplit(|b| *b == b'/').next().expect("shell tail");
            let redirect = match tail {
                b"csh" | b"tcsh" => ">&",
                b"sh" | b"ksh" | b"mksh" | b"pdksh" | b"zsh" | b"zsh-beta" | b"bash" | b"fish"
                | b"ash" | b"dash" | b"pwsh" => ">%s 2>&1",
                _ => ">",
            };
            self.options
                .values
                .insert("shellredir", OptionValue::Str(redirect.into()));
            self.options
                .defaults
                .insert("shellredir", OptionValue::Str(redirect.into()));
        }
        self.options.defaults.insert(
            option_definition(name).expect("validated option").name,
            value,
        );
        Ok(())
    }
    pub fn reset_option(&mut self, name: &str) -> Result<(), String> {
        self.reset_option_with_target(name, OptionTarget::Both)
    }
    pub fn fileignorecase(&self) -> bool {
        matches!(self.option("fileignorecase"), Some(OptionValue::Bool(true)))
    }

    pub fn cpoptions_contains(&self, flag: u8) -> bool {
        use std::os::unix::ffi::OsStrExt;
        matches!(self.option("cpo"), Some(OptionValue::Str(value)) if value.as_bytes().contains(&flag))
    }

    pub fn reset_option_with_target(
        &mut self,
        name: &str,
        target: OptionTarget,
    ) -> Result<(), String> {
        let def = option_definition(name).ok_or_else(|| format!("不明なオプションです: {name}"))?;
        self.set_option_with_target(name, self.options.defaults[def.name].clone(), target)
    }
    pub fn reset_all_options(&mut self, target: OptionTarget) -> Result<(), String> {
        self.reset_modified_option_with_target(target);
        for def in OPTION_DEFS.iter() {
            let value = self.options.defaults[def.name].clone();
            match def.name {
                "modified" | "scroll" => {}
                "paste" => {
                    self.options.values.insert("paste", value);
                }
                "binary" => {
                    if target != OptionTarget::Local {
                        self.options.values.insert("binary", value.clone());
                    }
                    if target != OptionTarget::Global {
                        let OptionValue::Bool(binary) = value else {
                            unreachable!("binary type");
                        };
                        let buffer = self.windows[self.active_window].buffer;
                        self.set_buffer_binary(buffer, binary, false);
                    }
                }
                _ => self.assign_option(def, value, target)?,
            }
        }
        self.reset_scroll_for_height();
        self.request_terminal_redraw();
        Ok(())
    }
    pub fn report_text_cursor_message(&mut self, message: String) {
        self.remember_ex_scrollback_output(&message);
        self.set_text_cursor_message(message, false);
    }
    /// Raw C1 bytes advance without replacing the existing message cells.
    pub fn report_raw_text_cursor_message(&mut self, message: String) {
        self.set_text_cursor_message(message, true);
    }
    fn set_text_cursor_message(&mut self, message: String, preserve_echo: bool) {
        self.edit_file_report = None;
        let echo = (preserve_echo && message.chars().any(|c| matches!(c, '\u{80}'..='\u{9f}')))
            .then(|| {
                self.command_line_echo
                    .as_ref()
                    .map(|echo| echo.cells.clone())
            })
            .flatten();
        self.text_cursor_message = Some(crate::TextCursorMessage {
            text: message.clone(),
            bytes: message.as_bytes().to_vec(),
            display: message.clone(),
            lines: None,
            echo,
            native_echo: None,
            keep_cursor: true,
            clear_on_redraw: false,
        });
        self.message = Some(message);
    }
    pub fn report_text_cursor_lines(&mut self, lines: Vec<String>) {
        self.report_text_cursor_message_lines(lines.into_iter().map(Into::into).collect());
    }
    pub fn text_cursor_message_lines(&self) -> Option<&[crate::MessageLine]> {
        self.text_cursor_message
            .as_ref()
            .filter(|message| self.message() == Some(message.text.as_str()))?
            .lines
            .as_deref()
    }
    pub fn report_text_cursor_message_lines(&mut self, lines: Vec<crate::MessageLine>) {
        if lines.is_empty() {
            return;
        }
        if let [line] = lines.as_slice()
            && self.edit_file_report_visible()
            && self.file_message_echo().is_some()
            && self.message_bytes() == Some(line.bytes())
            && self.presentation_message() == Some(line.display())
        {
            return;
        }
        let text = lines
            .iter()
            .map(|line| line.text())
            .collect::<Vec<_>>()
            .join("\n");
        let display = lines
            .iter()
            .map(|line| line.display())
            .collect::<Vec<_>>()
            .join("\n");
        let display = match lines.as_slice() {
            [line] => line
                .wrap_print(self.cols, self.ambiwidth())
                .map_or(display, |(rows, _)| rows.join("\n")),
            _ => display,
        };
        let mut bytes = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            if index > 0 {
                bytes.push(b'\n');
            }
            bytes.extend_from_slice(line.bytes());
        }
        self.remember_ex_scrollback_output(&display);
        self.set_text_cursor_message(text, false);
        let message = self.text_cursor_message.as_mut().unwrap();
        message.lines = Some(lines);
        message.bytes = bytes;
        message.display = display;
    }
    pub fn report_option_messages(&mut self, lines: Vec<crate::MessageLine>) {
        let single = lines.len() == 1;
        self.report_text_cursor_message_lines(lines);
        if single
            && let Some(message) = self.text_cursor_message.as_mut()
            && !message.display.contains('\n')
        {
            message.clear_on_redraw = true;
        }
    }
    pub fn option_report_clears_on_redraw(&self) -> bool {
        self.history_output.is_none()
            && self.text_cursor_message_visible()
            && self
                .text_cursor_message
                .as_ref()
                .is_some_and(|message| message.clear_on_redraw)
    }
    pub fn message_bytes(&self) -> Option<&[u8]> {
        if let Some(question) = self.substitute_question() {
            return Some(question.bytes());
        }
        if self.text_cursor_message_visible() {
            return self
                .text_cursor_message
                .as_ref()
                .map(|message| message.bytes.as_slice());
        }
        self.message.as_deref().map(str::as_bytes)
    }
    pub fn presentation_message(&self) -> Option<&str> {
        if let Some(question) = self.substitute_question() {
            return Some(question.display());
        }
        if self.text_cursor_message_visible() {
            return self
                .text_cursor_message
                .as_ref()
                .map(|message| message.display.as_str());
        }
        self.message.as_deref()
    }
    pub fn text_cursor_message_visible(&self) -> bool {
        self.text_cursor_message
            .as_ref()
            .is_some_and(|message| self.message.as_ref() == Some(&message.text))
    }
    pub fn text_cursor_message_echo(&self) -> Option<&[crate::CommandLineEchoCell]> {
        self.text_cursor_message_visible().then_some(())?;
        self.text_cursor_message.as_ref()?.echo.as_deref()
    }
    pub fn file_message_echo(&self) -> Option<&crate::CommandLineEcho> {
        self.text_cursor_message_visible().then_some(())?;
        self.text_cursor_message.as_ref()?.native_echo.as_ref()
    }
    pub(super) fn file_message_line(&self, text: &rv_core::ByteText) -> crate::MessageLine {
        let echo = crate::CommandLineEcho::message_echo(text, "", self.cols, self.ambiwidth());
        crate::MessageLine::new(text.to_bytes(), echo.physical_text())
    }
    pub(super) fn report_file_message(&mut self, text: &rv_core::ByteText) {
        if self.ruler_enabled() && self.message_footer_columns() == 1 && self.cols > 1 {
            self.show_message_output_lines(vec![self.file_message_line(text)]);
            return;
        }
        let echo = self.range_file_report_echo(text).unwrap_or_else(|| {
            crate::CommandLineEcho::message_echo(text, "", self.cols, self.ambiwidth())
        });
        self.report_file_message_echo(text, echo);
    }
    pub(super) fn report_file_message_echo(
        &mut self,
        text: &rv_core::ByteText,
        mut echo: crate::CommandLineEcho,
    ) {
        echo.cursor = None;
        let display = echo.physical_text();
        self.report_text_cursor_message_lines(vec![crate::MessageLine::new(
            text.to_bytes(),
            display,
        )]);
        self.text_cursor_message.as_mut().unwrap().native_echo = Some(echo);
    }
    /// メッセージと表示位置を所有する付随状態を解除する。
    pub fn clear_message(&mut self) {
        self.edit_file_report = None;
        self.text_cursor_message = None;
        self.message = None;
    }
    pub fn report_message(&mut self, message: String) {
        self.edit_file_report = None;
        self.text_cursor_message = None;
        self.message = Some(message);
    }
    pub(super) fn shell_xquote(&self) -> OsString {
        let OptionValue::Str(value) = self.option("shellxquote").expect("quote option") else {
            unreachable!("quote option type")
        };
        value.clone()
    }
    pub(super) fn shell_xescape(&self) -> OsString {
        let OptionValue::Str(value) = self.option("shellxescape").expect("quote option") else {
            unreachable!("quote option type")
        };
        value.clone()
    }
    pub(super) fn shell_command_flag(&self) -> OsString {
        let OptionValue::Str(value) = self.option("shellcmdflag").expect("shellcmdflag option")
        else {
            unreachable!("shellcmdflag type")
        };
        value.clone()
    }
    pub(super) fn shell(&self) -> std::path::PathBuf {
        let OptionValue::Str(value) = self.option("shell").expect("shell option") else {
            unreachable!("shell type")
        };
        value.into()
    }
}

/// Options with a global value that a buffer can override (Vim's
/// global-local options) among those rust-vim knows.
pub fn is_global_local(name: &str) -> bool {
    matches!(name, "makeprg" | "grepprg" | "errorformat")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_values_are_independent_while_buffer_values_are_shared() {
        let mut editor = crate::Editor::default();
        editor.set_option("nu", OptionValue::Bool(true)).unwrap();
        let first = editor.active_window;
        let second = editor.windows.insert(editor.windows[first].clone());
        editor.active_window = second;
        editor
            .set_option_with_target("nu", OptionValue::Bool(false), OptionTarget::Local)
            .unwrap();
        editor
            .set_option_with_target("sw", OptionValue::Int(3), OptionTarget::Local)
            .unwrap();
        editor.active_window = first;
        assert_eq!(editor.option("nu"), Some(&OptionValue::Bool(true)));
        assert_eq!(editor.option("sw"), Some(&OptionValue::Int(3)));
        editor.active_window = second;
        assert_eq!(editor.option("nu"), Some(&OptionValue::Bool(false)));
    }
}
