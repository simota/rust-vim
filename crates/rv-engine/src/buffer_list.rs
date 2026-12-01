use crate::{BufferId, Editor};
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum BufferStep {
    First,
    Last,
    Next,
    Previous,
    Modified,
}

impl Editor {
    pub fn argument_list(&self) -> &[PathBuf] {
        &self.argument_list
    }

    pub fn argument_index(&self) -> usize {
        self.windows[self.active_window].argument_index
    }

    pub fn add_argument(&mut self, position: usize, path: PathBuf) {
        self.add_arguments(position, vec![path]);
    }

    pub fn add_arguments(&mut self, position: usize, paths: Vec<PathBuf>) {
        let was_empty = self.argument_list.is_empty();
        for path in &paths {
            self.add_buffer(path.clone());
        }
        let count = paths.len();
        self.argument_list.splice(position..position, paths);
        if !was_empty {
            self.remap_argument_positions(|i| if i >= position { i + count } else { i });
        }
    }

    pub(super) fn replace_arguments(&mut self, paths: Vec<PathBuf>) {
        let last = paths.len() - 1;
        for path in &paths {
            self.add_buffer(path.clone());
        }
        self.argument_list = paths;
        self.remap_argument_positions(|index| index.min(last));
        self.windows[self.active_window].argument_index = 0;
    }

    pub fn delete_arguments(&mut self, range: std::ops::Range<usize>) {
        self.argument_list.drain(range.clone());
        let last = self.argument_list.len().saturating_sub(1);
        self.remap_argument_positions(|index| {
            if index >= range.end {
                index - range.len()
            } else {
                index.min(range.start).min(last)
            }
        });
    }

    fn argument_path_key(&self, path: &std::path::Path) -> (Vec<u32>, Vec<u8>) {
        let full = self
            .working_directory
            .as_deref()
            .unwrap_or(std::path::Path::new(""))
            .join(path);
        let normalized: PathBuf = full
            .components()
            .filter(|c| *c != std::path::Component::CurDir)
            .collect();
        let bytes = normalized.as_os_str().as_encoded_bytes();
        if self.fileignorecase() {
            crate::special_register::folded_filename_key(bytes)
        } else {
            (Vec::new(), bytes.to_vec())
        }
    }

    pub fn deduplicate_arguments(&mut self) {
        let mut seen = std::collections::HashMap::new();
        let mut positions = Vec::with_capacity(self.argument_list.len());
        let mut keep = Vec::with_capacity(self.argument_list.len());
        for path in &self.argument_list {
            let next = seen.len();
            let index = *seen.entry(self.argument_path_key(path)).or_insert(next);
            positions.push(index);
            keep.push(index == next);
        }
        self.retain_arguments(keep, &positions);
    }

    pub fn delete_argument_patterns(
        &mut self,
        patterns: &[rv_core::ByteText],
    ) -> Result<(), String> {
        use rv_core::{Buffer, ByteText};
        use rv_regex::{CompileOptions, FilePatternError, Regex};

        enum Pattern {
            Current((Vec<u32>, Vec<u8>)),
            Filename(Box<Regex>),
        }

        let mut compiled = Vec::with_capacity(patterns.len());
        for pattern in patterns {
            if pattern.as_str() == "%" {
                let path = self.ex_filename('%').ok_or("E32: No file name")?;
                compiled.push(Pattern::Current(self.argument_path_key(path)));
                continue;
            }
            let (expression, _) =
                rv_regex::convert_file_pattern(&pattern.to_bytes(), &mut || Ok(())).map_err(
                    |e| match e {
                        FilePatternError::Invalid(msg) => msg.to_owned(),
                        FilePatternError::Io(err) => err.0,
                    },
                )?;
            let regex = Regex::compile_string_text(
                &expression,
                CompileOptions {
                    ignore_case: self.fileignorecase(),
                    ..Default::default()
                },
            )
            .map_err(|e| {
                e.native_message()
                    .unwrap_or("E54: Invalid pattern")
                    .to_owned()
            })?;
            compiled.push(Pattern::Filename(Box::new(regex)));
        }

        let mut matched = vec![false; patterns.len()];
        let mut keep = Vec::with_capacity(self.argument_list.len());
        for path in &self.argument_list {
            let mut name = None;
            let mut retain = true;
            for (pattern, matched) in compiled.iter().zip(&mut matched) {
                let matches = match pattern {
                    Pattern::Current(key) => self.argument_path_key(path) == *key,
                    Pattern::Filename(regex) => {
                        let snapshot = name.get_or_insert_with(|| {
                            Buffer::with_empty_buffer(
                                ByteText::from_bytes(path.as_os_str().as_encoded_bytes()),
                                false,
                            )
                            .snapshot()
                        });
                        regex
                            .find(snapshot, 0, None)
                            .map_err(|e| e.to_string())?
                            .is_some()
                    }
                };
                if matches {
                    *matched = true;
                    retain = false;
                }
            }
            keep.push(retain);
        }
        if let Some(index) = matched.iter().position(|&hit| !hit) {
            return Err(format!("E480: No match: {}", patterns[index].as_str()));
        }
        let mut survivors = 0;
        let positions: Vec<_> = keep
            .iter()
            .map(|&retain| {
                let index = survivors;
                survivors += usize::from(retain);
                index
            })
            .collect();
        self.retain_arguments(keep, &positions);
        Ok(())
    }

    fn retain_arguments(&mut self, keep: Vec<bool>, positions: &[usize]) {
        let mut keep = keep.into_iter();
        self.argument_list.retain(|_| keep.next().unwrap());
        let last = self.argument_list.len().saturating_sub(1);
        self.remap_argument_positions(|i| positions.get(i).copied().unwrap_or(last).min(last));
    }

    fn remap_argument_positions(&mut self, remap: impl Fn(usize) -> usize) {
        for window in self.windows.values_mut() {
            window.argument_index = remap(window.argument_index);
        }
        if let Some(index) = self
            .pending_load
            .as_mut()
            .and_then(|load| load.argument_index.as_mut())
        {
            *index = remap(*index);
        }
        if let Some(crate::saving::AfterAutoWrite::SwitchBuffer {
            argument_index: Some(index),
            ..
        }) = self
            .pending_save
            .as_mut()
            .and_then(|save| save.after_auto_write.as_mut())
        {
            *index = remap(*index);
        }
    }

    pub fn show_arguments(&mut self, output: &mut Vec<crate::MessageLine>) {
        let initial = output.len();
        for (index, path) in self.argument_list.iter().enumerate() {
            let name = path.as_os_str().as_encoded_bytes();
            let current = index == self.argument_index();
            let mut line = Vec::with_capacity(name.len() + 2);
            line.push(if current { b'[' } else { b' ' });
            line.extend_from_slice(name);
            line.push(if current { b']' } else { b' ' });
            output.push(crate::format_native_message(&line, false));
        }
        if output.len() != initial {
            self.show_print_output(output.clone(), self.cursor(), initial != 0);
        }
    }

    pub fn add_buffer(&mut self, path: PathBuf) {
        let id = self.name_buffer(path);
        self.relist_buffer(id);
    }

    pub fn buffer_step_target(&self, step: BufferStep, count: usize) -> Result<BufferId, String> {
        let current = self.windows[self.active_window].buffer;
        let current_number = self.buffer_numbers[&current];
        let modified = matches!(step, BufferStep::Modified);
        let mut buffers: Vec<_> = self
            .buffer_numbers
            .iter()
            .filter(|&(&id, _)| {
                if modified {
                    id == current || self.buffer_is_modified(id)
                } else {
                    !self.unlisted_buffers.contains(&id)
                }
            })
            .map(|(&id, &number)| (number, id))
            .collect();
        buffers.sort_unstable_by_key(|&(number, _)| number);
        let len = buffers.len();
        if len == 0 {
            return Err("E85: There is no listed buffer".into());
        }
        let position = buffers.partition_point(|&(number, _)| number < current_number);
        let exact = buffers.get(position).is_some_and(|&(_, id)| id == current);
        let offset = count % len;
        let index = match step {
            BufferStep::First => 0,
            BufferStep::Last => len - 1,
            BufferStep::Next | BufferStep::Modified => {
                (position + len - usize::from(!exact) + offset) % len
            }
            BufferStep::Previous => (position + len - offset) % len,
        };
        let (_, target) = buffers[index];
        if modified && !self.buffer_is_modified(target) {
            return Err("E84: No modified buffer found".into());
        }
        Ok(target)
    }
}
