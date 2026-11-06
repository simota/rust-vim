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
    pub default: OptionValue,
}
pub static OPTION_DEFS: LazyLock<Vec<OptionDef>> = LazyLock::new(|| {
    vec![
        OptionDef {
            name: "shell",
            short: Some("sh"),
            scope: OptionScope::Global,
            expands_environment: true,
            default: OptionValue::Str("/bin/sh".into()),
        },
        OptionDef {
            name: "shellquote",
            short: Some("shq"),
            scope: OptionScope::Global,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellxquote",
            short: Some("sxq"),
            scope: OptionScope::Global,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellxescape",
            short: Some("sxe"),
            scope: OptionScope::Global,
            expands_environment: false,
            default: OptionValue::Str(OsString::new()),
        },
        OptionDef {
            name: "shellcmdflag",
            short: Some("shcf"),
            scope: OptionScope::Global,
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
    pub fn option(&self, name: &str) -> Option<&OptionValue> {
        self.options.values.get(option_definition(name)?.name)
    }
    pub fn set_option(&mut self, name: &str, value: OptionValue) -> Result<(), String> {
        let def = option_definition(name).ok_or_else(|| format!("不明なオプションです: {name}"))?;
        if std::mem::discriminant(&def.default) != std::mem::discriminant(&value) {
            return Err(format!("オプションの型が違います: {name}"));
        }
        self.options.values.insert(def.name, value);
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
