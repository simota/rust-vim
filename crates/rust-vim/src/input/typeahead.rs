use rv_engine::{Editor, InputBufferEvent, Key, KeySource};
use std::collections::VecDeque;

/// Fixed Vim 8.2 non-GUI typebuf geometry, separate from its 4096-byte UI buffer.
pub(crate) struct Typeahead {
    pub(crate) ui: VecDeque<u8>,
    offset: usize,
    capacity: usize,
    generated: VecDeque<Generated>,
    delivered: VecDeque<usize>,
}
struct Generated {
    source: KeySource,
    widths: Vec<usize>,
    index: usize,
    count: u32,
}
impl Generated {
    fn len(&self) -> usize {
        self.widths
            .iter()
            .sum::<usize>()
            .saturating_mul(self.count.saturating_sub(1) as usize)
            + self.widths[self.index..].iter().sum::<usize>()
    }
}
fn key_width(key: Key) -> usize {
    let bytes =
        |c: char| rv_tui::InputDecoder::native_bytes_len(c.encode_utf8(&mut [0; 4]).as_bytes());
    match key {
        Key::Special { modifiers, .. } => {
            if modifiers == 0 {
                3
            } else {
                6
            }
        }
        Key::Char(c) => bytes(c),
        Key::Native(value) => {
            rv_tui::InputDecoder::native_bytes_len(&rv_engine::ByteText::from(value).to_bytes())
        }
        Key::Enter | Key::Escape => 1,
        Key::Backspace | Key::Left | Key::Right | Key::Up | Key::Down => 3,
        Key::Alt(c) | Key::Control(c) | Key::Modified { character: c, .. } => 3 + bytes(c),
    }
}
const MAP_LEN: usize = 50;
const CAPACITY: usize = 5 * (MAP_LEN + 3);
impl Default for Typeahead {
    fn default() -> Self {
        Self {
            ui: VecDeque::new(),
            offset: MAP_LEN + 4,
            capacity: CAPACITY,
            generated: VecDeque::new(),
            delivered: VecDeque::new(),
        }
    }
}
impl Typeahead {
    pub(crate) fn observe(&mut self, events: Vec<InputBufferEvent>, queued: usize) {
        for event in events {
            match event {
                // Ownership acknowledgements do not change typebuf geometry.
                InputBufferEvent::TerminalConsumed { .. } => {}
                InputBufferEvent::MergeModifier { input, key } => {
                    let before = self.take_width(input.source);
                    if before == 0 {
                        continue;
                    }
                    let after = key_width(key);
                    self.replace_width(before, after, queued);
                    if input.source == KeySource::Typed {
                        self.delivered.push_front(after);
                    } else {
                        self.generated.push_front(Generated {
                            source: input.source,
                            widths: vec![after],
                            index: 0,
                            count: 1,
                        });
                    }
                }

                InputBufferEvent::SplitTerminal(keys) => {
                    if self.delivered.pop_back().is_some() {
                        self.delivered.extend(keys.into_iter().map(key_width));
                    }
                }
                InputBufferEvent::NormalizeTerminal { count, key } => {
                    let before: usize = (0..count)
                        .map(|_| self.delivered.pop_front().unwrap_or(0))
                        .sum();
                    if before == 0 {
                        continue;
                    }
                    let after = key_width(key);
                    self.replace_width(before, after, queued);
                    self.delivered.push_front(after);
                }

                InputBufferEvent::Consume(input) => {
                    let width = self.take_width(input.source);
                    self.consume_key(width);
                }
                InputBufferEvent::Mapping {
                    prefix,
                    replacement,
                } => {
                    let width = prefix
                        .into_iter()
                        .map(|key| self.take_width(key.source))
                        .sum();
                    self.consume(width);
                    self.insert(replacement, 1, KeySource::Mapped, queued);
                }
                InputBufferEvent::Macro { keys, count } => {
                    self.insert(keys, count, KeySource::Macro, queued)
                }
                InputBufferEvent::DiscardGenerated => {
                    let width: usize = self.generated.iter().map(Generated::len).sum();
                    self.generated.clear();
                    self.offset += width;
                }
            }
        }
    }
    fn replace_width(&mut self, before: usize, after: usize, queued: usize) {
        if after > before {
            let extra = after - before;
            if self.offset >= extra {
                self.offset -= extra;
            } else {
                self.offset = MAP_LEN + 4;
                self.capacity = queued + self.pending() + before + extra + 5 * (MAP_LEN + 4);
            }
        } else {
            self.consume(before - after);
        }
    }
    fn take_width(&mut self, source: KeySource) -> usize {
        if source == KeySource::Typed {
            return self.delivered.pop_front().unwrap_or(0);
        }
        let Some(front) = self
            .generated
            .front_mut()
            .filter(|run| run.source == source)
        else {
            return 0;
        };
        let width = front.widths[front.index];
        front.index += 1;
        if front.index == front.widths.len() {
            front.index = 0;
            front.count -= 1;
            if front.count == 0 {
                self.generated.pop_front();
            }
        }
        width
    }
    fn insert(&mut self, keys: Vec<Key>, count: u32, source: KeySource, queued: usize) {
        if keys.is_empty() || count == 0 {
            return;
        }
        let widths: Vec<_> = keys.into_iter().map(key_width).collect();
        let added = widths.iter().sum::<usize>();
        let mut remaining = queued + self.pending();
        let mut repeats = count as usize;
        while repeats > 0 {
            let fits = (self.offset / added).min(repeats);
            self.offset -= fits * added;
            remaining += fits * added;
            repeats -= fits;
            if repeats == 0 {
                break;
            }
            if remaining == 0 && self.capacity >= added + 3 * (MAP_LEN + 4) {
                self.offset = (self.capacity - added - 3 * (MAP_LEN + 4)) / 2;
            } else {
                self.offset = MAP_LEN + 4;
                self.capacity = remaining
                    .saturating_add(added)
                    .saturating_add(5 * (MAP_LEN + 4));
            }
            remaining += added;
            repeats -= 1;
            // Once allocation leaves the standard front gap, equal insertions
            // repeat the same allocation cycle; avoid expanding large counts.
            if self.offset == MAP_LEN + 4 && self.capacity == remaining + 5 * (MAP_LEN + 4) {
                let cycle = (MAP_LEN + 4) / added + 1;
                let cycles = repeats / cycle;
                self.capacity = self
                    .capacity
                    .saturating_add(cycles.saturating_mul(cycle).saturating_mul(added));
                remaining =
                    remaining.saturating_add(cycles.saturating_mul(cycle).saturating_mul(added));
                repeats %= cycle;
            }
        }
        self.generated.push_front(Generated {
            source,
            widths,
            index: 0,
            count,
        });
    }
    pub(crate) fn settle(&mut self, editor: &Editor) {
        let retained = editor
            .queued_keys()
            .filter(|key| key.source == KeySource::Typed)
            .count();
        let consumed = self.delivered.len().saturating_sub(retained);
        if editor
            .input_context()
            .is_some_and(|key| key.source == KeySource::Mapped)
        {
            let width = self.delivered.drain(..consumed).sum();
            self.consume(width);
        } else {
            for _ in 0..consumed {
                let width = self.delivered.pop_front().unwrap();
                self.consume_key(width);
            }
        }
    }
    pub(crate) fn pending(&self) -> usize {
        self.delivered.iter().sum::<usize>()
            + self.generated.iter().map(Generated::len).sum::<usize>()
    }
    pub(crate) fn limit(&self, queued: usize) -> usize {
        self.capacity
            .saturating_sub(self.offset + queued + self.pending() + 1)
            / 3
    }
    pub(crate) fn reclaim_terminal(&mut self, count: usize) {
        assert!(
            count <= self.delivered.len(),
            "reclaimed terminal keys exceed delivered input"
        );
        self.delivered.drain(..count);
    }
    pub(crate) fn delivered(&mut self, width: usize) {
        if width != 0 {
            self.delivered.push_back(width);
        }
    }
    pub(crate) fn consume_key(&mut self, width: usize) {
        for _ in 0..width {
            self.consume(1);
        }
    }
    fn consume(&mut self, width: usize) {
        if width == 0 {
            return;
        }
        if self.capacity.saturating_sub(self.offset + width) >= 3 * MAP_LEN + 3 {
            self.offset += width;
        } else {
            self.offset = self.offset.min(MAP_LEN);
        }
    }
    pub(crate) fn interrupt(&mut self) {
        self.ui.clear();
        self.delivered.clear();
        self.generated.clear();
        self.offset = MAP_LEN;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_batches_follow_the_measured_native_typebuf_offsets() {
        let mut state = Typeahead::default();
        state.consume_key(10); // :set noro<CR>
        for (offset, amount) in [
            (64, 66),
            (67, 65),
            (69, 65),
            (71, 64),
            (72, 64),
            (73, 63),
            (73, 63),
        ] {
            assert_eq!(state.offset, offset);
            assert_eq!(state.limit(0), amount);
            state.consume_key(amount);
        }
        state.interrupt();
        assert_eq!(state.offset, 50);
        assert_eq!(state.limit(0), 71);
    }
    #[test]
    fn bytes_retained_by_a_mapping_reduce_the_next_read_without_advancing_offset() {
        let mut state = Typeahead::default();
        state.delivered(3);
        assert_eq!(state.limit(0), 69);
        assert_eq!(state.offset, 54);
        let width = state.delivered.pop_front().unwrap();
        state.consume_key(width);
        assert_eq!(state.offset, 57);
    }
}

#[cfg(test)]
mod observation_tests {
    use super::*;
    use rv_engine::QueuedKey;
    #[test]
    fn mapped_expansion_grows_the_buffer_and_keeps_the_native_post_mapping_read_size() {
        let mut state = Typeahead {
            offset: 58,
            ..Default::default()
        };
        state.delivered(1);
        let mut events = vec![InputBufferEvent::Mapping {
            prefix: vec![QueuedKey::typed(Key::Char('Q'))],
            replacement: vec![Key::Char('l'); 300],
        }];
        events.extend((0..256).map(|_| {
            InputBufferEvent::Consume(QueuedKey {
                key: Key::Char('l'),
                source: KeySource::Mapped,
                remap: true,
            })
        }));
        state.observe(events, 1);
        assert_eq!(
            (state.capacity, state.offset, state.pending()),
            (571, 310, 44)
        );
        state.observe(
            (0..44)
                .map(|_| {
                    InputBufferEvent::Consume(QueuedKey {
                        key: Key::Char('l'),
                        source: KeySource::Mapped,
                        remap: true,
                    })
                })
                .collect(),
            1,
        );
        state.delivered(1);
        state.observe(
            vec![InputBufferEvent::Consume(QueuedKey::typed(Key::Char(
                '\x0c',
            )))],
            0,
        );
        assert_eq!(
            (state.capacity, state.offset, state.limit(0)),
            (571, 355, 71)
        );
    }
    #[test]
    fn repeated_macros_use_native_insertion_cycles_without_allocating_each_repeat() {
        let mut state = Typeahead::default();
        state.observe(
            vec![InputBufferEvent::Macro {
                keys: vec![Key::Char('l'); 2],
                count: 50,
            }],
            0,
        );
        assert_eq!(
            (state.capacity, state.offset, state.pending()),
            (326, 10, 100)
        );
        let mut reference = Typeahead::default();
        for _ in 0..50 {
            reference.insert(vec![Key::Char('l'); 2], 1, KeySource::Macro, 0);
        }
        assert_eq!(
            (state.capacity, state.offset),
            (reference.capacity, reference.offset)
        );
        let mut large = Typeahead::default();
        large.observe(
            vec![InputBufferEvent::Macro {
                keys: vec![Key::Char('l')],
                count: u32::MAX,
            }],
            0,
        );
        assert_eq!(large.generated.len(), 1);
        assert_eq!(large.pending(), u32::MAX as usize);
    }
}

#[cfg(test)]
mod terminal_conversion_tests {
    use super::*;
    use rv_engine::QueuedKey;
    #[test]
    fn conversion_expands_only_the_selected_delivered_slice() {
        let mut state = Typeahead::default();
        state.delivered(1);
        state.delivered(2);
        state.observe(
            vec![InputBufferEvent::SplitTerminal(vec![
                Key::Char('a'),
                Key::Char('b'),
            ])],
            0,
        );
        assert_eq!(
            state.delivered.iter().copied().collect::<Vec<_>>(),
            vec![1, 1, 1]
        );
        state.observe(
            vec![InputBufferEvent::Consume(QueuedKey::typed(Key::Char('x')))],
            0,
        );
        state.observe(
            vec![InputBufferEvent::NormalizeTerminal {
                count: 2,
                key: Key::Left,
            }],
            0,
        );
        assert_eq!(state.delivered.iter().copied().collect::<Vec<_>>(), vec![3]);
        assert_eq!(state.offset, 54);
        state.observe(
            vec![InputBufferEvent::Consume(QueuedKey::typed(Key::Left))],
            0,
        );
        assert_eq!(state.offset, 57);
        assert_eq!(state.pending(), 0);
    }
}

#[cfg(test)]
mod character_modifier_width_tests {
    use super::*;
    #[test]
    fn unmerged_ascii_modifier_prefix_is_counted_before_insertion() {
        assert_eq!(key_width(Key::Control('-')), 4);
        assert_eq!(key_width(Key::Control(' ')), 4);
        assert_eq!(key_width(Key::Alt('a')), 4);
    }
}
