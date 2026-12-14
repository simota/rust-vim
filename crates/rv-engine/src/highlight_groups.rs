//! Vim's `:highlight` table for the syntax groups the renderer draws.

mod palettes;
use palettes::{Palette, THEMES};

use crate::{Editor, MessageHighlight, MessageLine, MessageStyle};
use rv_core::HighlightKind;

const ATTRIBUTE_NAMES: [(&str, u16); 12] = [
    ("bold", Attributes::BOLD),
    ("standout", Attributes::STANDOUT),
    ("underline", Attributes::UNDERLINE),
    ("undercurl", Attributes::UNDERCURL),
    ("underdouble", Attributes::UNDERDOUBLE),
    ("underdotted", Attributes::UNDERDOTTED),
    ("underdashed", Attributes::UNDERDASHED),
    ("italic", Attributes::ITALIC),
    ("reverse", Attributes::REVERSE),
    ("inverse", Attributes::REVERSE),
    ("nocombine", Attributes::NOCOMBINE),
    ("strikethrough", Attributes::STRIKETHROUGH),
];

/// Vim's number for a color name on 16, 88 and 256-color terminals; below
/// 16 colors the 16-color number splits into bold and its low three bits.
const COLOR_NAMES: [(&str, [u8; 3]); 27] = [
    ("black", [0, 0, 0]),
    ("darkblue", [4, 4, 4]),
    ("darkgreen", [2, 2, 2]),
    ("darkcyan", [6, 6, 6]),
    ("darkred", [1, 1, 1]),
    ("darkmagenta", [5, 5, 5]),
    ("brown", [3, 32, 130]),
    ("darkyellow", [3, 72, 3]),
    ("gray", [7, 84, 248]),
    ("grey", [7, 84, 248]),
    ("lightgray", [7, 7, 7]),
    ("lightgrey", [7, 7, 7]),
    ("darkgray", [8, 82, 242]),
    ("darkgrey", [8, 82, 242]),
    ("blue", [12, 12, 12]),
    ("lightblue", [12, 43, 81]),
    ("green", [10, 10, 10]),
    ("lightgreen", [10, 61, 121]),
    ("cyan", [14, 14, 14]),
    ("lightcyan", [14, 63, 159]),
    ("red", [9, 9, 9]),
    ("lightred", [9, 74, 224]),
    ("magenta", [13, 13, 13]),
    ("lightmagenta", [13, 75, 225]),
    ("yellow", [11, 11, 11]),
    ("lightyellow", [11, 78, 229]),
    ("white", [15, 15, 15]),
];

/// A `term=`, `cterm=` or `gui=` attribute list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attributes(u16);

impl Attributes {
    const BOLD: u16 = 1;
    const STANDOUT: u16 = 1 << 1;
    const UNDERLINE: u16 = 1 << 2;
    const UNDERCURL: u16 = 1 << 3;
    const UNDERDOUBLE: u16 = 1 << 4;
    const UNDERDOTTED: u16 = 1 << 5;
    const UNDERDASHED: u16 = 1 << 6;
    const ITALIC: u16 = 1 << 7;
    const REVERSE: u16 = 1 << 8;
    const NOCOMBINE: u16 = 1 << 9;
    const STRIKETHROUGH: u16 = 1 << 10;
    const UNDERLINES: u16 = Self::UNDERLINE
        | Self::UNDERCURL
        | Self::UNDERDOUBLE
        | Self::UNDERDOTTED
        | Self::UNDERDASHED;

    pub fn bold(self) -> bool {
        self.0 & Self::BOLD != 0
    }
    pub fn italic(self) -> bool {
        self.0 & Self::ITALIC != 0
    }
    /// Any of the underline styles; the terminal draws them all alike.
    pub fn underline(self) -> bool {
        self.0 & Self::UNDERLINES != 0
    }
    /// `reverse`, `inverse` or `standout`.
    pub fn reverse(self) -> bool {
        self.0 & (Self::REVERSE | Self::STANDOUT) != 0
    }

    fn parse(value: &str) -> Result<Self, String> {
        let mut bits = 0;
        for name in value.split(',') {
            let name = name.to_ascii_lowercase();
            if name == "none" {
                bits = 0;
                continue;
            }
            let (_, bit) = ATTRIBUTE_NAMES
                .iter()
                .find(|(known, _)| *known == name)
                .ok_or_else(|| format!("E418: Illegal value: {value}"))?;
            bits |= bit;
        }
        Ok(Self(bits))
    }

    fn names(self) -> String {
        let mut seen = 0;
        let mut names = Vec::new();
        for (name, bit) in ATTRIBUTE_NAMES {
            if self.0 & bit != 0 && seen & bit == 0 {
                seen |= bit;
                names.push(name);
            }
        }
        names.join(",")
    }
}

/// How one syntax kind is drawn, after following links.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyntaxStyle {
    /// Used when the terminal has no colors.
    pub term: Attributes,
    pub cterm: Attributes,
    pub foreground: Option<u8>,
    pub background: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxColors {
    styles: [SyntaxStyle; HighlightKind::ALL.len()],
    palette: Option<&'static Palette>,
}

impl SyntaxColors {
    pub fn style(&self, kind: HighlightKind) -> SyntaxStyle {
        self.styles[kind as usize]
    }

    pub fn next_scheme(&self) -> &'static str {
        let mut names = Self::schemes();
        names.find(|name| *name == self.scheme());
        names.next().unwrap_or(THEMES[0].name)
    }

    pub fn palette(&self) -> Option<&'static Palette> {
        self.palette
    }

    pub fn scheme(&self) -> &'static str {
        self.palette.map_or("classic", |p| p.name)
    }

    pub fn schemes() -> impl Iterator<Item = &'static str> {
        THEMES.iter().map(|p| p.name).chain(["classic"])
    }
}

impl Default for SyntaxColors {
    fn default() -> Self {
        HighlightGroups::default().resolve()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Settings {
    term: Attributes,
    cterm: Attributes,
    ctermfg: Option<u32>,
    ctermbg: Option<u32>,
    gui: Attributes,
    guifg: Option<String>,
    guibg: Option<String>,
    guisp: Option<String>,
}

#[derive(Clone, Debug)]
struct Group {
    name: String,
    settings: Settings,
    link: Option<String>,
    default: (Settings, Option<&'static str>),
    set_by_user: bool,
}

impl Group {
    fn new(name: &str, default: (Settings, Option<&'static str>)) -> Self {
        Self {
            name: name.to_owned(),
            settings: default.0.clone(),
            link: default.1.map(str::to_owned),
            default,
            set_by_user: false,
        }
    }

    fn reset(&mut self) {
        *self = Self::new(&self.name, self.default.clone());
    }

    fn describe(&self) -> String {
        let settings = &self.settings;
        let mut parts = Vec::new();
        for (key, attributes) in [("term", settings.term), ("cterm", settings.cterm)] {
            if attributes != Attributes::default() {
                parts.push(format!("{key}={}", attributes.names()));
            }
        }
        for (key, color) in [("ctermfg", settings.ctermfg), ("ctermbg", settings.ctermbg)] {
            if let Some(color) = color {
                parts.push(format!("{key}={color}"));
            }
        }
        if settings.gui != Attributes::default() {
            parts.push(format!("gui={}", settings.gui.names()));
        }
        for (key, color) in [
            ("guifg", &settings.guifg),
            ("guibg", &settings.guibg),
            ("guisp", &settings.guisp),
        ] {
            if let Some(color) = color {
                parts.push(format!("{key}={color}"));
            }
        }
        if let Some(link) = &self.link {
            parts.push(format!("links to {link}"));
        }
        if parts.is_empty() {
            "cleared".to_owned()
        } else {
            parts.join(" ")
        }
    }
}

fn default_for(kind: HighlightKind) -> (Settings, Option<&'static str>) {
    use HighlightKind::*;
    let colored = |color: u32| Settings {
        ctermfg: Some(color),
        ..Settings::default()
    };
    match kind {
        Comment => (colored(8), None),
        String => (colored(2), None),
        Constant => (colored(5), None),
        Keyword => (colored(3), None),
        Type => (colored(6), None),
        Function => (colored(14), None),
        Special => (colored(1), None),
        PreProc => (colored(13), None),
        Title => (
            Settings {
                cterm: Attributes(Attributes::BOLD),
                ..colored(5)
            },
            None,
        ),
        Underlined => (
            Settings {
                cterm: Attributes(Attributes::UNDERLINE),
                ..colored(5)
            },
            None,
        ),
        Number | Boolean => (Settings::default(), Some("Constant")),
        Label | Tag => (Settings::default(), Some("Keyword")),
        Operator | Identifier | Property | Delimiter => (Settings::default(), None),
    }
}

#[derive(Clone, Debug)]
pub(crate) struct HighlightGroups {
    groups: Vec<Group>,
    palette: Option<&'static Palette>,
    /// A warning the last command gave without failing.
    warning: Option<&'static str>,
}

const INVALID_GROUP_NAME: &str = "W18: Invalid character in group name";

impl Default for HighlightGroups {
    fn default() -> Self {
        Self::for_palette(None)
    }
}

impl HighlightGroups {
    fn for_palette(palette: Option<&'static Palette>) -> Self {
        Self {
            palette,
            groups: HighlightKind::ALL
                .iter()
                .map(|&kind| {
                    let (mut settings, link) = default_for(kind);
                    if let Some(p) = palette {
                        settings.ctermfg = p.foreground(kind).map(u32::from);
                    }
                    Group::new(kind.group(), (settings, link))
                })
                .collect(),
            warning: None,
        }
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.groups
            .iter()
            .position(|group| group.name.eq_ignore_ascii_case(name))
    }

    fn find_or_create(&mut self, name: &str) -> usize {
        if let Some(index) = self.find(name) {
            return index;
        }
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
        {
            self.warning = Some(INVALID_GROUP_NAME);
        }
        self.groups
            .push(Group::new(name, (Settings::default(), None)));
        self.groups.len() - 1
    }

    fn resolve(&self) -> SyntaxColors {
        let styles = HighlightKind::ALL.map(|kind| {
            let mut index = self.find(kind.group()).expect("syntax group");
            for _ in 0..100 {
                match self.groups[index]
                    .link
                    .as_deref()
                    .and_then(|link| self.find(link))
                {
                    Some(next) => index = next,
                    None => break,
                }
            }
            let settings = &self.groups[index].settings;
            SyntaxStyle {
                term: settings.term,
                cterm: settings.cterm,
                foreground: settings.ctermfg.and_then(|color| u8::try_from(color).ok()),
                background: settings.ctermbg.and_then(|color| u8::try_from(color).ok()),
            }
        });
        SyntaxColors {
            styles,
            palette: self.palette,
        }
    }

    fn line(&self, index: usize) -> MessageLine {
        let group = &self.groups[index];
        let mut text = group.name.clone();
        let width = text.len().max(14) + 1;
        text.extend(std::iter::repeat_n(' ', width - text.len()));
        let sample = text.len()..text.len() + 3;
        text.push_str("xxx ");
        text.push_str(&group.describe());
        let kind = HighlightKind::ALL
            .into_iter()
            .find(|kind| kind.group().eq_ignore_ascii_case(&group.name));
        let line = MessageLine::from(text);
        match kind {
            Some(kind) => line.with_highlights(vec![MessageHighlight {
                display: sample,
                style: MessageStyle::Syntax(kind),
            }]),
            None => line,
        }
    }

    /// Run `:highlight[!] {arguments}`; `true` when colors may have changed.
    fn execute(
        &mut self,
        arguments: &str,
        force: bool,
        colors: Option<i64>,
        output: &mut Vec<MessageLine>,
    ) -> Result<bool, String> {
        let mut words = Words(arguments);
        let Some(mut first) = words.next() else {
            output.extend((0..self.groups.len()).map(|index| self.line(index)));
            return Ok(false);
        };
        if first.eq_ignore_ascii_case("clear") {
            match words.next() {
                None => self.groups.iter_mut().for_each(Group::reset),
                Some(name) => {
                    let index = self.find_or_create(name);
                    let group = &mut self.groups[index];
                    group.settings = Settings::default();
                    group.link = group.default.1.map(str::to_owned);
                    group.set_by_user = false;
                }
            }
            return Ok(true);
        }
        let default = first.eq_ignore_ascii_case("default");
        if default {
            first = words
                .next()
                .ok_or_else(|| "E412: Not enough arguments: \":highlight link \"".to_owned())?;
        }
        if first.eq_ignore_ascii_case("link") {
            let after_link = words.0.trim_start_matches([' ', '\t']);
            let (Some(from), Some(to)) = (words.next(), words.next()) else {
                return Err(format!(
                    "E412: Not enough arguments: \":highlight link {after_link}\""
                ));
            };
            if words.next().is_some() {
                return Err(format!(
                    "E413: Too many arguments: \":highlight link {after_link}\""
                ));
            }
            let index = self.find_or_create(from);
            let group = &mut self.groups[index];
            if default && group.set_by_user {
                return Ok(false);
            }
            if group.settings != Settings::default() && !force && !default {
                return Err("E414: Group has settings, highlight link ignored".to_owned());
            }
            group.settings = Settings::default();
            group.link = (!to.eq_ignore_ascii_case("none")).then(|| to.to_owned());
            group.set_by_user = !default;
            return Ok(true);
        }

        let name = first;
        if words.0.trim().is_empty() && !default {
            let index = self
                .find(name)
                .ok_or_else(|| format!("E411: Highlight group not found: {name}"))?;
            output.push(self.line(index));
            return Ok(false);
        }
        let index = self.find_or_create(name);
        let mut settings = self.groups[index].settings.clone();
        while let Some(pair) = words.next_setting()? {
            apply(&mut settings, pair, colors)?;
        }
        let group = &mut self.groups[index];
        if default && group.set_by_user {
            return Ok(false);
        }
        group.settings = settings;
        group.link = None;
        group.set_by_user = !default;
        Ok(true)
    }
}

/// Apply one `key=value`; `colors` is the terminal's color count, which
/// decides the number a color name stands for.
fn apply(
    settings: &mut Settings,
    (key, value): (&str, &str),
    colors: Option<i64>,
) -> Result<(), String> {
    let mut bright = false;
    let mut color = |value: &str| -> Result<Option<u32>, String> {
        if value.eq_ignore_ascii_case("none") {
            return Ok(None);
        }
        let digits = value.bytes().take_while(u8::is_ascii_digit).count();
        if let Ok(number) = value[..digits].parse::<u32>() {
            return Ok(Some(number));
        }
        let lower = value.to_ascii_lowercase();
        let [ansi, eighty_eight, two_fifty_six] = COLOR_NAMES
            .iter()
            .find(|(name, _)| *name == lower)
            .map(|&(_, numbers)| numbers)
            .ok_or_else(|| format!("E421: Color name or number not recognized: {key}={value}"))?;
        Ok(Some(u32::from(match colors {
            Some(256..) => two_fifty_six,
            Some(88) => eighty_eight,
            Some(..16) => {
                bright = ansi >= 8;
                ansi & 7
            }
            _ => ansi,
        })))
    };
    let text = |value: &str| (!value.eq_ignore_ascii_case("none")).then(|| value.to_owned());
    match key.to_ascii_lowercase().as_str() {
        "term" => settings.term = Attributes::parse(value)?,
        "cterm" => settings.cterm = Attributes::parse(value)?,
        "gui" => settings.gui = Attributes::parse(value)?,
        "ctermfg" => {
            settings.ctermfg = color(value)?;
            if bright {
                settings.cterm.0 |= Attributes::BOLD;
            }
        }
        "ctermbg" => settings.ctermbg = color(value)?,
        "guifg" => settings.guifg = text(value),
        "guibg" => settings.guibg = text(value),
        "guisp" => settings.guisp = text(value),
        "ctermul" | "ctermfont" | "font" | "start" | "stop" => {}
        _ => return Err(format!("E423: Illegal argument: {key}={value}")),
    }
    Ok(())
}

/// Blank-separated words of a `:highlight` argument.
struct Words<'a>(&'a str);

impl<'a> Words<'a> {
    fn next(&mut self) -> Option<&'a str> {
        let rest = self.0.trim_start_matches([' ', '\t']);
        if rest.is_empty() {
            self.0 = rest;
            return None;
        }
        let end = rest.find([' ', '\t']).unwrap_or(rest.len());
        self.0 = &rest[end..];
        Some(&rest[..end])
    }

    /// `key=value`, where a value in single quotes may hold blanks.
    fn next_setting(&mut self) -> Result<Option<(&'a str, &'a str)>, String> {
        let rest = self.0.trim_start_matches([' ', '\t']);
        if rest.is_empty() {
            return Ok(None);
        }
        let key_end = rest.find(['=', ' ', '\t']).unwrap_or(rest.len());
        let key = &rest[..key_end];
        let Some(after) = rest[key_end..].strip_prefix('=') else {
            return Err(format!("E416: Missing equal sign: {rest}"));
        };
        let after = after.trim_start_matches([' ', '\t']);
        let (value, remaining) = if let Some(quoted) = after.strip_prefix('\'') {
            let end = quoted
                .find('\'')
                .ok_or_else(|| format!("E475: Invalid argument: {rest}"))?;
            (&quoted[..end], &quoted[end + 1..])
        } else {
            let end = after.find([' ', '\t']).unwrap_or(after.len());
            (&after[..end], &after[end..])
        };
        if value.is_empty() {
            return Err(format!("E417: Missing argument: {key}="));
        }
        self.0 = remaining;
        Ok(Some((key, value)))
    }
}

impl Editor {
    pub fn set_colorscheme(&mut self, name: &str) -> Result<(), String> {
        let palette = match name {
            "default" => Some(&THEMES[0]),
            "classic" => None,
            _ => Some(
                THEMES
                    .iter()
                    .find(|p| p.name == name)
                    .ok_or_else(|| format!("E185: Cannot find color scheme '{name}'"))?,
            ),
        };
        self.highlight_groups = HighlightGroups::for_palette(palette);
        self.refresh_colors();
        Ok(())
    }

    fn refresh_colors(&mut self) {
        let colors = self.highlight_groups.resolve();
        if colors != self.syntax_colors {
            self.syntax_colors = colors;
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
    }

    /// `:highlight[!] {arguments}`: list, change, link or clear groups.
    /// `Ok(true)` when it listed groups; `show` is false under `:silent`.
    pub fn highlight(
        &mut self,
        arguments: &str,
        force: bool,
        show: bool,
        output: &mut Vec<MessageLine>,
    ) -> Result<bool, String> {
        let initial = output.len();
        let colors = self
            .output_terminal_code(*b"Co")
            .and_then(|count| std::str::from_utf8(count).ok()?.trim().parse().ok());
        let changed = self
            .highlight_groups
            .execute(arguments, force, colors, output)?;
        if let Some(warning) = self.highlight_groups.warning.take() {
            self.message = Some(warning.into());
        }
        if output.len() > initial {
            if show {
                self.show_print_output(output.clone(), self.cursor(), initial != 0);
            } else {
                output.truncate(initial);
            }
            return Ok(true);
        }
        if changed {
            self.refresh_colors();
        }
        Ok(false)
    }

    pub fn syntax_colors(&self) -> &SyntaxColors {
        &self.syntax_colors
    }
}
