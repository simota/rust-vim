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
#[derive(Clone, Debug)]
pub struct OptionDef {
    pub name: &'static str,
    pub short: Option<&'static str>,
    pub scope: OptionScope,
    pub expands_environment: bool,
    pub minimum: Option<i64>,
    pub default: OptionValue,
}
pub static OPTION_DEFS: LazyLock<Vec<OptionDef>> = LazyLock::new(|| {
    vec![
        OptionDef {
            name: "ambiwidth",
            short: Some("ambw"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Str("single".into()),
        },
        OptionDef {
            name: "incsearch",
            short: Some("is"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "hlsearch",
            short: Some("hls"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "wrapscan",
            short: Some("ws"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "ignorecase",
            short: Some("ic"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "smartcase",
            short: Some("scs"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "maxmapdepth",
            short: Some("mmd"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: Some(0),
            default: OptionValue::Int(1000),
        },
        OptionDef {
            name: "timeout",
            short: Some("to"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(true),
        },
        OptionDef {
            name: "ttimeout",
            short: None,
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Bool(false),
        },
        OptionDef {
            name: "timeoutlen",
            short: Some("tm"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: Some(0),
            default: OptionValue::Int(1000),
        },
        OptionDef {
            name: "ttimeoutlen",
            short: Some("ttm"),
            scope: OptionScope::Global,
            expands_environment: false,
            minimum: None,
            default: OptionValue::Int(-1),
        },
        OptionDef {
            name: "shell",
            short: Some("sh"),
            scope: OptionScope::Global,
            minimum: None,
            expands_environment: true,
            default: OptionValue::Str("/bin/sh".into()),
        },
        OptionDef {
            name: "shellquote",
            short: Some("shq"),
            scope: OptionScope::Global,
            minimum: None,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellxquote",
            short: Some("sxq"),
            scope: OptionScope::Global,
            minimum: None,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellxescape",
            short: Some("sxe"),
            scope: OptionScope::Global,
            minimum: None,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellcmdflag",
            short: Some("shcf"),
            scope: OptionScope::Global,
            minimum: None,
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

pub(super) struct Options {
    values: HashMap<&'static str, OptionValue>,
    defaults: HashMap<&'static str, OptionValue>,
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
        }
    }
}
impl super::Editor {
    pub fn ambiwidth(&self) -> crate::Ambiwidth {
        if matches!(self.option("ambiwidth"), Some(OptionValue::Str(value)) if value == "double") {
            crate::Ambiwidth::Double
        } else {
            crate::Ambiwidth::Single
        }
    }
    pub fn text_metrics(&self) -> crate::TextMetrics {
        crate::TextMetrics {
            columns: self.cols,
            ambiwidth: self.ambiwidth(),
        }
    }
    pub fn option(&self, name: &str) -> Option<&OptionValue> {
        self.options.values.get(option_definition(name)?.name)
    }
    pub fn set_option(&mut self, name: &str, value: OptionValue) -> Result<(), String> {
        let def = option_definition(name).ok_or_else(|| format!("不明なオプションです: {name}"))?;
        if std::mem::discriminant(&def.default) != std::mem::discriminant(&value) {
            return Err(format!("オプションの型が違います: {name}"));
        }
        if let (Some(minimum), OptionValue::Int(number)) = (def.minimum, &value)
            && *number < minimum
        {
            self.set_option(name, OptionValue::Int(minimum))?;
            return Err(format!("{}は{}以上にしてください", def.name, minimum));
        }
        if def.name == "ambiwidth"
            && !matches!(&value, OptionValue::Str(value) if value == "single" || value == "double")
        {
            return Err("ambiwidthはsingleまたはdoubleにしてください".into());
        }
        let changed_width = def.name == "ambiwidth" && self.option(def.name) != Some(&value);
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
        self.options.values.insert(def.name, value);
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
        self.options.defaults.insert(
            option_definition(name).expect("validated option").name,
            value,
        );
        Ok(())
    }
    pub fn reset_option(&mut self, name: &str) -> Result<(), String> {
        let def = option_definition(name).ok_or_else(|| format!("不明なオプションです: {name}"))?;
        self.set_option(name, self.options.defaults[def.name].clone())
    }
    pub fn report_message(&mut self, message: String) {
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
