use rv_core::HighlightKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub name: &'static str,
    pub background: u8,
    pub text: u8,
    pub panel: u8,
    pub selection: u8,
    pub muted: u8,
    pub accent: u8,
    pub keyword: u8,
    pub function: u8,
    pub constant: u8,
    pub string: u8,
    pub warning: u8,
    pub added: u8,
    pub removed: u8,
}

impl Palette {
    pub(super) fn foreground(self, kind: HighlightKind) -> Option<u8> {
        use HighlightKind::*;
        Some(match kind {
            Comment => self.muted,
            String => self.string,
            Constant => self.constant,
            Keyword => self.keyword,
            Type | Underlined => self.accent,
            Function | Title => self.function,
            Special => self.warning,
            PreProc => self.keyword,
            Operator | Delimiter => self.muted,
            Property => self.accent,
            Identifier | Number | Boolean | Label | Tag => return None,
        })
    }
}

pub(super) const THEMES: &[Palette] = &[
    Palette {
        name: "sumi",
        background: 233,
        text: 253,
        panel: 235,
        selection: 24,
        muted: 246,
        accent: 80,
        keyword: 209,
        function: 117,
        constant: 222,
        string: 150,
        warning: 210,
        added: 22,
        removed: 52,
    },
    Palette {
        name: "catppuccin",
        background: 235,
        text: 189,
        panel: 237,
        selection: 239,
        muted: 146,
        accent: 183,
        keyword: 183,
        function: 111,
        constant: 216,
        string: 157,
        warning: 211,
        added: 22,
        removed: 52,
    },
    Palette {
        name: "dracula",
        background: 236,
        text: 255,
        panel: 235,
        selection: 60,
        muted: 147,
        accent: 141,
        keyword: 212,
        function: 120,
        constant: 141,
        string: 228,
        warning: 210,
        added: 22,
        removed: 52,
    },
    Palette {
        name: "gruvbox",
        background: 235,
        text: 223,
        panel: 237,
        selection: 239,
        muted: 248,
        accent: 214,
        keyword: 203,
        function: 142,
        constant: 175,
        string: 142,
        warning: 210,
        added: 234,
        removed: 52,
    },
    Palette {
        name: "monokai",
        background: 235,
        text: 255,
        panel: 237,
        selection: 239,
        muted: 248,
        accent: 81,
        keyword: 204,
        function: 148,
        constant: 141,
        string: 228,
        warning: 203,
        added: 22,
        removed: 52,
    },
    Palette {
        name: "nord",
        background: 236,
        text: 254,
        panel: 237,
        selection: 60,
        muted: 146,
        accent: 116,
        keyword: 110,
        function: 117,
        constant: 182,
        string: 151,
        warning: 210,
        added: 23,
        removed: 52,
    },
    Palette {
        name: "one-dark",
        background: 236,
        text: 252,
        panel: 237,
        selection: 24,
        muted: 146,
        accent: 75,
        keyword: 176,
        function: 75,
        constant: 180,
        string: 150,
        warning: 210,
        added: 22,
        removed: 52,
    },
    Palette {
        name: "solarized-dark",
        background: 234,
        text: 250,
        panel: 235,
        selection: 238,
        muted: 246,
        accent: 37,
        keyword: 142,
        function: 74,
        constant: 37,
        string: 108,
        warning: 203,
        added: 234,
        removed: 52,
    },
    Palette {
        name: "solarized-light",
        background: 230,
        text: 239,
        panel: 254,
        selection: 153,
        muted: 240,
        accent: 24,
        keyword: 58,
        function: 25,
        constant: 23,
        string: 22,
        warning: 124,
        added: 194,
        removed: 224,
    },
    Palette {
        name: "tokyo-night",
        background: 234,
        text: 189,
        panel: 236,
        selection: 24,
        muted: 146,
        accent: 111,
        keyword: 141,
        function: 111,
        constant: 215,
        string: 150,
        warning: 211,
        added: 23,
        removed: 52,
    },
];

#[cfg(test)]
mod tests {
    use super::THEMES;

    fn luminance(index: u8) -> f64 {
        let [r, g, b] = if index >= 232 {
            [8 + (index - 232) * 10; 3]
        } else {
            let cube = index - 16;
            [cube / 36, cube / 6 % 6, cube % 6].map(|n| [0, 95, 135, 175, 215, 255][n as usize])
        }
        .map(|v| {
            let s = f64::from(v) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn theme_text_has_contrast_on_the_xterm_palette() {
        for p in THEMES {
            for (fg, bg) in [
                (p.text, p.background),
                (p.text, p.panel),
                (p.text, p.selection),
                (p.muted, p.panel),
                (p.accent, p.panel),
                (p.string, p.added),
                (p.warning, p.removed),
            ]
            .into_iter()
            .chain(
                [
                    p.muted, p.accent, p.keyword, p.function, p.constant, p.string, p.warning,
                ]
                .map(|fg| (fg, p.background)),
            ) {
                let (a, b) = (luminance(fg), luminance(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    ratio >= 4.5,
                    "{}: {fg} on {bg} has contrast {ratio}",
                    p.name
                );
            }
        }
    }
}
