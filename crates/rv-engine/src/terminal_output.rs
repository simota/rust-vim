use crate::Editor;

impl Editor {
    /// Install the output capability values for the terminal chosen by the caller.
    pub fn set_terminal_output_profile<'a>(
        &mut self,
        initial: impl IntoIterator<Item = ([u8; 2], &'a [u8])>,
    ) {
        self.initial_output_terminal_codes = initial
            .into_iter()
            .map(|(name, bytes)| (name, bytes.to_vec()))
            .collect();
    }

    pub fn output_terminal_code(&self, name: [u8; 2]) -> Option<&[u8]> {
        self.output_terminal_codes
            .get(&name)
            .map(Vec::as_slice)
            .or_else(|| self.default_output_terminal_code(name))
    }
    pub fn default_output_terminal_code(&self, name: [u8; 2]) -> Option<&[u8]> {
        self.initial_output_terminal_codes
            .get(&name)
            .map(Vec::as_slice)
    }

    pub fn set_output_terminal_code(&mut self, name: [u8; 2], mut bytes: Vec<u8>) {
        if let Some(nul) = bytes.iter().position(|&byte| byte == 0) {
            bytes.truncate(nul);
        }
        if name == *b"Co" {
            let previous = decimal_prefix(self.output_terminal_code(name).unwrap_or_default());
            let next = decimal_prefix(&bytes);
            if previous != next {
                if next <= 1 {
                    bytes.clear();
                } else {
                    bytes = next.to_string().into_bytes();
                }
            }
        }
        let starts_terminal_palette =
            is_palette_channel(name) && self.configured_color_count().is_none();
        if name == *b"me" {
            if self.startup_prints.is_some() && !bytes.is_empty() {
                self.startup_terminal_resets.push(bytes.clone());
            }
            self.request_terminal_redraw();
        } else if starts_terminal_palette
            || (name == *b"Co" && self.output_terminal_codes.get(&name) != Some(&bytes))
        {
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
        self.output_terminal_codes.insert(name, bytes);
    }

    pub fn configured_color_count(&self) -> Option<i64> {
        self.output_terminal_override(*b"Co")
            .or_else(|| {
                (self.output_terminal_override(*b"AF").is_some()
                    || self.output_terminal_override(*b"AB").is_some())
                .then(|| self.output_terminal_code(*b"Co"))
                .flatten()
            })
            .map(decimal_prefix)
    }

    pub fn output_terminal_override(&self, name: [u8; 2]) -> Option<&[u8]> {
        self.output_terminal_codes.get(&name).map(Vec::as_slice)
    }

    pub fn reset_output_terminal_code(&mut self, name: [u8; 2]) {
        let removed = self.output_terminal_codes.remove(&name);
        if name == *b"me" {
            if self.startup_prints.is_some()
                && let Some(bytes) = self.default_output_terminal_code(name)
                && !bytes.is_empty()
            {
                self.startup_terminal_resets.push(bytes.to_vec());
            }
            self.request_terminal_redraw();
        } else if removed.is_some()
            && (name == *b"Co"
                || (is_palette_channel(name) && self.configured_color_count().is_none()))
        {
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
    }

    pub fn request_terminal_redraw(&mut self) {
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        self.clear_completed_command_line_echo();
    }

    pub fn take_startup_terminal_resets(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.startup_terminal_resets)
    }
}

fn is_palette_channel(name: [u8; 2]) -> bool {
    matches!(name, [b'A', b'F' | b'B'])
}

fn decimal_prefix(bytes: &[u8]) -> i64 {
    let start = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let bytes = &bytes[start..];
    let sign = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let digits = bytes[sign..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    std::str::from_utf8(&bytes[..sign + digits])
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}
