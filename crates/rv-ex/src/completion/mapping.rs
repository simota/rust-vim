use rv_engine::{CommandLineCompletion, Editor, Key, MappingMode, MappingScope};

#[derive(Clone, Copy)]
pub(super) struct Settings {
    backslash_literal: bool,
    special_literal: bool,
    magic: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            backslash_literal: true,
            special_literal: false,
            magic: true,
        }
    }
}
impl Settings {
    pub(super) fn for_editor(editor: &Editor) -> Self {
        Self {
            backslash_literal: editor.cpoptions_contains(b'B'),
            special_literal: editor.cpoptions_contains(b'<'),
            magic: editor.magic(),
        }
    }
}
fn translate(keys: &[Key], settings: Settings) -> Option<rv_engine::ByteText> {
    let mut result = rv_engine::ByteText::default();
    for &key in keys {
        let character = match key {
            Key::Native(value) => {
                result.push_text(&rv_engine::ByteText::from(value));
                continue;
            }
            Key::Char(c) => Some(c),
            Key::Escape => Some('\x1b'),
            Key::Enter => Some('\r'),
            _ => None,
        };
        if let Some(c) = character {
            if c == '\0' {
                if settings.special_literal {
                    return None;
                }
                continue;
            }
            if matches!(c, ' ' | '\t' | '\n' | '\x16')
                || (c == '<' && !settings.special_literal)
                || (c == '\\' && !settings.backslash_literal)
            {
                result.push(if settings.backslash_literal {
                    '\x16'
                } else {
                    '\\'
                });
            }
            result.push(c);
        } else {
            if settings.special_literal {
                return None;
            }
            let text = match key {
                Key::Backspace => "<BS>".to_owned(),
                Key::Left => "<Left>".to_owned(),
                Key::Right => "<Right>".to_owned(),
                Key::Up => "<Up>".to_owned(),
                Key::Down => "<Down>".to_owned(),
                Key::Special { name, modifiers } => {
                    crate::options::display_special_key(name, modifiers)
                }
                Key::Control(c) => {
                    crate::options::terminal_codes::command_line_special_key(c as i32, 4)
                        .as_str()
                        .to_owned()
                }
                Key::Alt(c) => {
                    crate::options::terminal_codes::command_line_special_key(c as i32, 8)
                        .as_str()
                        .to_owned()
                }
                Key::Modified {
                    character,
                    modifiers,
                } => crate::options::terminal_codes::command_line_special_key(
                    character as i32,
                    modifiers,
                )
                .as_str()
                .to_owned(),
                Key::Native(_) | Key::Char(_) | Key::Escape | Key::Enter => unreachable!(),
            };
            result.push_text(&text.into());
        }
    }
    Some(result)
}
fn pattern(text: &str, magic: bool) -> String {
    let mut result = String::from(if magic { "\\m^" } else { "\\M^" });
    let mut chars = text.chars();
    while let Some(mut c) = chars.next() {
        if c == '\\' {
            let Some(next) = chars.next() else {
                break;
            };
            c = next;
        }
        match c {
            '*' => result.push_str(".*"),
            '?' => result.push('.'),
            '~' => result.push_str("\\~"),
            c => result.push(c),
        }
    }
    result
}
pub(super) fn complete(
    editor: &Editor,
    command: &str,
    force: bool,
    mut text: &str,
    mut start: usize,
    settings: Settings,
) -> CommandLineCompletion {
    use MappingMode::{Command, Insert, Normal, Operator, Select, Visual};
    if force && !matches!(command, "map" | "unmap") {
        return CommandLineCompletion::Literal;
    }
    let modes = if command.ends_with("unmap") {
        match command {
            "unmap" if force => vec![Insert, Command],
            "unmap" => vec![Normal, Visual, Select, Operator],
            "nunmap" => vec![Normal],
            "vunmap" => vec![Visual, Select],
            "xunmap" => vec![Visual],
            "sunmap" => vec![Select],
            "ounmap" => vec![Operator],
            "iunmap" => vec![Insert],
            "cunmap" => vec![Command],
            _ => return CommandLineCompletion::Literal,
        }
    } else {
        vec![Normal, Visual, Select, Operator, Insert, Command]
    };
    let mut scope = MappingScope::Global;
    let attributes = [
        "<silent>",
        "<unique>",
        "<script>",
        "<expr>",
        "<buffer>",
        "<nowait>",
        "<special>",
    ];
    while let Some(attribute) = attributes.iter().find(|attr| text.starts_with(**attr)) {
        if *attribute == "<buffer>" {
            scope = MappingScope::Buffer;
        }
        let rest = text[attribute.len()..].trim_start_matches([' ', '\t']);
        start += text.len() - rest.len();
        text = rest;
    }
    let mut candidates: Vec<rv_engine::ByteText> = attributes
        .into_iter()
        .filter(|attr| *attr != "<buffer>" || scope == MappingScope::Global)
        .map(Into::into)
        .collect();
    candidates.extend(
        editor
            .mapping_completion_keys(scope, &modes)
            .iter()
            .filter_map(|keys| translate(keys, settings)),
    );
    let mut matches = match editor
        .filter_completion_text_candidates(&pattern(text, settings.magic), candidates)
    {
        Ok(matches) => matches,
        Err(message) => return CommandLineCompletion::LiteralWithDiagnostic(message),
    };
    matches.sort_by_cached_key(rv_engine::ByteText::to_bytes);
    matches.dedup();
    if matches.is_empty() {
        CommandLineCompletion::Literal
    } else {
        CommandLineCompletion::Matches { start, matches }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_engine::ExHandler;
    #[test]
    fn native_candidate_bytes_cover_modes_scopes_aliases_quoting_and_regex() {
        type Case = (
            &'static str,
            bool,
            bool,
            bool,
            bool,
            bool,
            &'static [&'static [u8]],
        );
        let setup: &[&str] = include!("../../tests/fixtures/mapping_completion_setup.rs");
        let cases: &[Case] = include!("../../tests/fixtures/mapping_completion.rs");
        assert_eq!(cases.len(), 159);
        let mut editor = Editor::with_text("alpha\n".into());
        for command in setup {
            crate::Executor.execute(&mut editor, command).unwrap();
        }
        let mut failures = Vec::new();
        for &(input, ic, scs, backslash_literal, special_literal, magic, wanted) in cases {
            editor
                .set_option("ignorecase", rv_engine::OptionValue::Bool(ic))
                .unwrap();
            editor
                .set_option("smartcase", rv_engine::OptionValue::Bool(scs))
                .unwrap();
            let (parsed, _) = crate::parse_next_for_execution(input, true)
                .unwrap()
                .unwrap();
            let offset = parsed.arguments.as_ptr() as usize - input.as_ptr() as usize;
            let actual = complete(
                &editor,
                parsed.command.name,
                parsed.force,
                &input[offset..],
                offset,
                Settings {
                    backslash_literal,
                    special_literal,
                    magic,
                },
            );
            let bytes: Vec<Vec<u8>> = match actual {
                CommandLineCompletion::Matches { matches, .. } => {
                    matches.iter().map(|m| m.to_bytes()).collect()
                }
                CommandLineCompletion::Literal => Vec::new(),
                CommandLineCompletion::Files { .. }
                | CommandLineCompletion::ShellFiles { .. }
                | CommandLineCompletion::EnvironmentNames { .. }
                | CommandLineCompletion::Unavailable
                | CommandLineCompletion::LiteralWithDiagnostic(_) => {
                    failures.push(format!("unavailable {input:?}"));
                    continue;
                }
            };
            if bytes.iter().map(Vec::as_slice).collect::<Vec<_>>() != wanted {
                failures.push(format!("{input:?} ic={ic} scs={scs} B={backslash_literal} special={special_literal} magic={magic}\nactual={bytes:?}\nwanted={wanted:?}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
