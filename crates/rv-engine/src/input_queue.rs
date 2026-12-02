use crate::{Key, KeySource, QueuedKey, TerminalCandidate};
use std::collections::VecDeque;

pub(super) enum InputAction {
    NormalEnd,
    GlobalStep,
    ExBatch(Box<crate::ex_batch::ExBatch>),
    ExContinuation {
        command: rv_core::ByteText,
        input: Option<QueuedKey>,
        output: Option<Box<crate::ex::FileContinuationOutput>>,
    },
}

struct Segment {
    termcode: Option<Key>,
    terminal_id: Option<u64>,
    terminal_pending: bool,
    terminal_reparse: bool,
    action: Option<InputAction>,
    keys: Vec<QueuedKey>,
    next: usize,
    repetitions: u32,
    preparing: u32,
    silent: bool,
}
#[derive(Default)]
pub(super) struct InputQueue(VecDeque<Segment>, Vec<(u64, usize)>);
impl InputQueue {
    pub(super) fn innermost_ex_batch(&self) -> Option<&crate::ex_batch::ExBatch> {
        self.0.iter().find_map(|segment| match &segment.action {
            Some(InputAction::ExBatch(batch)) => Some(batch.as_ref()),
            _ => None,
        })
    }

    pub(super) fn has_ex_continuation(&self) -> bool {
        self.0
            .iter()
            .any(|segment| matches!(segment.action, Some(InputAction::ExContinuation { .. })))
    }
    pub(super) fn edit_continuation_background(
        &self,
    ) -> Option<crate::history_output::HistoryBackground> {
        self.0.iter().find_map(|segment| match &segment.action {
            Some(InputAction::ExContinuation {
                output: Some(output),
                ..
            }) => Some(output.background.copy_snapshot()),
            _ => None,
        })
    }
    pub(super) fn prepend_action(&mut self, action: InputAction) {
        self.0.push_front(Segment {
            termcode: None,
            terminal_id: None,
            terminal_pending: false,
            terminal_reparse: false,
            action: Some(action),
            keys: Vec::new(),
            next: 0,
            repetitions: 1,
            preparing: 0,
            silent: false,
        });
    }
    pub(super) fn normal_end_next(&self) -> bool {
        matches!(
            self.0.front().and_then(|segment| segment.action.as_ref()),
            Some(InputAction::NormalEnd)
        )
    }
    pub(super) fn take_action(&mut self) -> Option<InputAction> {
        self.0.front()?.action.as_ref()?;
        self.0.pop_front().unwrap().action
    }
    pub(super) fn prepend(&mut self, keys: Vec<QueuedKey>, repetitions: u32) {
        self.prepend_with_silence(keys, repetitions, self.front_is_silent());
    }
    pub(super) fn prepend_with_silence(
        &mut self,
        keys: Vec<QueuedKey>,
        repetitions: u32,
        silent: bool,
    ) {
        if !keys.is_empty() && repetitions > 0 {
            self.0.push_front(Segment {
                termcode: None,
                terminal_id: None,
                terminal_pending: false,
                terminal_reparse: false,
                action: None,
                keys,
                next: 0,
                repetitions,
                preparing: 0,
                silent,
            });
        }
    }
    pub(super) fn front_is_silent(&self) -> bool {
        self.0.front().is_some_and(|segment| {
            segment.silent
                && segment
                    .keys
                    .get(segment.next)
                    .is_some_and(|key| key.source != KeySource::Typed)
        })
    }
    pub(super) fn prepend_macro(&mut self, keys: Vec<QueuedKey>, repetitions: u32) {
        if keys.is_empty() || repetitions == 0 {
            return;
        }
        self.prepend(keys, repetitions);
        self.0.front_mut().expect("macro segment").preparing = repetitions;
    }
    pub(super) fn prepare_front(&mut self) -> bool {
        if let Some(segment) = self.0.front_mut()
            && segment.preparing > 0
        {
            // A counter reserves virtual copies without allocating their key tapes.
            segment.preparing = segment.preparing.saturating_sub(1024);
            return true;
        }
        false
    }
    pub(super) fn extend(&mut self, keys: Vec<QueuedKey>) {
        if !keys.is_empty() {
            self.0.push_back(Segment {
                termcode: None,
                terminal_id: None,
                terminal_pending: false,
                terminal_reparse: false,
                action: None,
                keys,
                next: 0,
                repetitions: 1,
                preparing: 0,
                silent: false,
            });
        }
    }
    pub(super) fn push_terminal(&mut self, raw: Vec<Key>, key: Key) {
        if raw.is_empty() {
            self.push_back(QueuedKey::typed(key));
            return;
        }
        self.0.push_back(Segment {
            termcode: Some(key),
            terminal_id: None,
            terminal_pending: false,
            terminal_reparse: false,
            action: None,
            keys: raw.into_iter().map(QueuedKey::typed).collect(),
            next: 0,
            repetitions: 1,
            preparing: 0,
            silent: false,
        });
    }
    pub(super) fn extend_terminal(&mut self, id: u64, raw: Vec<Key>, candidate: TerminalCandidate) {
        let existing = self
            .0
            .iter()
            .position(|segment| segment.terminal_id == Some(id));
        let index = if let Some(index) = existing {
            let segment = &mut self.0[index];
            segment.keys.drain(..segment.next);
            segment.next = 0;
            segment.keys.extend(raw.into_iter().map(QueuedKey::typed));
            index
        } else {
            if raw.is_empty() {
                return;
            }
            self.extend(raw.into_iter().map(QueuedKey::typed).collect());
            self.0.len() - 1
        };
        let segment = &mut self.0[index];
        segment.terminal_id = Some(id);
        segment.terminal_pending = candidate == TerminalCandidate::Pending;
        segment.terminal_reparse = false;
        segment.termcode = match candidate {
            TerminalCandidate::Complete(key) => Some(key),
            _ => None,
        };
    }
    pub(super) fn reparse_terminal(
        &mut self,
        id: u64,
        pieces: Vec<crate::TerminalInputPiece>,
    ) -> bool {
        self.reparse_terminal_span(&[id], Vec::new(), pieces)
    }
    pub(super) fn reclaim_terminal(&mut self) -> usize {
        let count = self
            .0
            .iter()
            .filter(|segment| segment.terminal_id.is_some())
            .map(|segment| segment.keys.len() - segment.next)
            .sum();
        self.0.retain(|segment| segment.terminal_id.is_none());
        count
    }
    pub(super) fn discard_terminal(&mut self, ids: &[u64]) {
        self.0
            .retain(|segment| !segment.terminal_id.is_some_and(|id| ids.contains(&id)));
    }
    pub(super) fn reparse_terminal_span(
        &mut self,
        ids: &[u64],
        raw: Vec<Key>,
        pieces: Vec<crate::TerminalInputPiece>,
    ) -> bool {
        let Some(first) = ids.first().and_then(|id| {
            self.0
                .iter()
                .position(|segment| segment.terminal_id == Some(*id))
        }) else {
            return false;
        };
        if first + ids.len() > self.0.len()
            || ids
                .iter()
                .enumerate()
                .any(|(offset, id)| self.0[first + offset].terminal_id != Some(*id))
        {
            return false;
        }
        let end = first + ids.len();
        let expected: Vec<Key> = self
            .0
            .iter()
            .skip(first)
            .take(ids.len())
            .flat_map(|segment| segment.keys[segment.next..].iter().map(|key| key.key))
            .chain(raw)
            .collect();
        let actual: Vec<Key> = pieces
            .iter()
            .flat_map(|piece| piece.raw.iter().copied())
            .collect();
        let mut unique = std::collections::BTreeSet::new();
        if expected != actual
            || pieces.iter().any(|piece| {
                piece.raw.is_empty()
                    || !unique.insert(piece.id)
                    || self.0.iter().enumerate().any(|(index, segment)| {
                        (index < first || index >= end) && segment.terminal_id == Some(piece.id)
                    })
            })
        {
            return false;
        }
        let silent = self.0[first].silent;
        self.0.drain(first..end);
        for (offset, piece) in pieces.into_iter().enumerate() {
            self.0.insert(
                first + offset,
                Segment {
                    termcode: match piece.candidate {
                        TerminalCandidate::Complete(key) => Some(key),
                        _ => None,
                    },
                    terminal_id: Some(piece.id),
                    terminal_pending: piece.candidate == TerminalCandidate::Pending,
                    terminal_reparse: false,
                    action: None,
                    keys: piece.raw.into_iter().map(QueuedKey::typed).collect(),
                    next: 0,
                    repetitions: 1,
                    preparing: 0,
                    silent,
                },
            );
        }
        true
    }
    fn terminal_index(&self, confirming: bool, paging: bool) -> Option<usize> {
        if paging {
            return Some(self.message_response_position()?.0);
        }
        let index = if confirming {
            self.0.iter().position(|segment| {
                !matches!(
                    segment.action,
                    Some(
                        InputAction::GlobalStep
                            | InputAction::ExBatch(_)
                            | InputAction::ExContinuation { .. }
                    )
                )
            })?
        } else {
            0
        };
        self.0
            .get(index)
            .filter(|segment| segment.action.is_none())
            .map(|_| index)
    }
    pub(super) fn literal_terminal_front(&mut self) {
        if let Some(segment) = self.0.front_mut() {
            segment.termcode = None;
            segment.terminal_pending = false;
            segment.terminal_reparse = false;
        }
    }
    pub(super) fn terminal_is_pending(&self, confirming: bool, paging: bool) -> bool {
        self.terminal_index(confirming, paging)
            .is_some_and(|index| self.0[index].terminal_pending)
    }
    pub(super) fn terminal_needs_reparse(&self, confirming: bool, paging: bool) -> bool {
        self.terminal_index(confirming, paging)
            .is_some_and(|index| self.0[index].terminal_reparse)
    }
    pub(super) fn take_terminal_consumed(&mut self) -> Vec<(u64, usize)> {
        std::mem::take(&mut self.1)
    }
    pub(super) fn has_terminal_front(&self) -> bool {
        self.0.front().is_some_and(|segment| {
            segment.next == 0
                && !segment.terminal_reparse
                && (segment.termcode.is_some() || segment.terminal_pending)
        })
    }
    pub(super) fn convert_terminal_front(
        &mut self,
        confirming: bool,
        paging: bool,
    ) -> Option<(usize, Key)> {
        let index = self.terminal_index(confirming, paging)?;
        let segment = self.0.get_mut(index)?;
        let key = segment.termcode.take()?;
        if segment.next != 0 {
            return None;
        }
        let count = segment.keys.len();
        if let Some(id) = segment.terminal_id.take() {
            self.1.push((id, count));
        }
        segment.keys = vec![QueuedKey::typed(key)];
        Some((count, key))
    }
    pub(super) fn merge_modifier_front(&mut self, remap: bool) -> Option<(QueuedKey, Key)> {
        let segment = self.0.front_mut()?;
        let input = segment.keys.get_mut(segment.next)?;
        if input.source != KeySource::Typed && (!input.remap || !remap) {
            return None;
        }
        let key = input.key.merge_character_modifier()?;
        let before = *input;
        input.key = key;
        Some((before, key))
    }
    pub(super) fn push_back(&mut self, key: QueuedKey) {
        self.extend(vec![key]);
    }
    pub(super) fn front_key(&self) -> Option<QueuedKey> {
        let segment = self.0.front()?;
        if segment.action.is_some() {
            return None;
        }
        segment.keys.get(segment.next).copied()
    }
    pub(super) fn pop_front(&mut self) -> Option<QueuedKey> {
        self.pop_front_context().map(|(key, _)| key)
    }
    pub(super) fn pop_front_context(&mut self) -> Option<(QueuedKey, bool)> {
        self.pop_at(0)
    }
    fn pop_at(&mut self, index: usize) -> Option<(QueuedKey, bool)> {
        let segment = self.0.get_mut(index)?;
        if segment.action.is_some() {
            return None;
        }
        let key = segment.keys[segment.next];
        if let Some(id) = segment.terminal_id {
            self.1.push((id, 1));
        }

        let silent = segment.silent && key.source != KeySource::Typed;
        segment.next += 1;
        if segment.next == segment.keys.len() {
            segment.next = 0;
            segment.repetitions -= 1;
            if segment.repetitions == 0 {
                self.0.remove(index);
            }
        } else if segment.terminal_id.is_some() {
            segment.termcode = None;
            segment.terminal_pending = true;
            segment.terminal_reparse = true;
        }
        Some((key, silent))
    }
    fn message_response_position(&self) -> Option<(usize, usize, u32)> {
        for (index, segment) in self.0.iter().enumerate() {
            if segment.action.is_some() {
                continue;
            }
            if let Some(offset) = segment.keys[segment.next..]
                .iter()
                .position(|key| key.source == KeySource::Typed)
            {
                return Some((index, segment.next + offset, 0));
            }
            if segment.repetitions > 1
                && let Some(offset) = segment
                    .keys
                    .iter()
                    .position(|key| key.source == KeySource::Typed)
            {
                return Some((index, offset, 1));
            }
        }
        None
    }
    pub(super) fn has_message_response(&self) -> bool {
        self.message_response_position().is_some()
    }
    pub(super) fn pop_message_response(&mut self) -> Option<(QueuedKey, bool)> {
        let (index, offset, cycle) = self.message_response_position()?;
        if cycle == 0 && offset == self.0[index].next && self.0[index].terminal_id.is_some() {
            return self.pop_at(index);
        }
        let segment = self.0.remove(index).expect("message response segment");
        let response = segment.keys[offset];
        let mut prefix = if cycle == 0 {
            segment.keys[segment.next..offset].to_vec()
        } else {
            segment.keys[segment.next..].to_vec()
        };
        if cycle > 0 {
            prefix.extend_from_slice(&segment.keys[..offset]);
        }
        let suffix = segment.keys[offset + 1..].to_vec();
        let mut remaining = VecDeque::new();
        let mut add = |keys: Vec<QueuedKey>, repetitions| {
            if !keys.is_empty() && repetitions > 0 {
                remaining.push_back(Segment {
                    termcode: None,
                    terminal_id: None,
                    terminal_pending: false,
                    terminal_reparse: false,
                    action: None,
                    keys,
                    next: 0,
                    repetitions,
                    preparing: 0,
                    silent: segment.silent,
                });
            }
        };
        add(prefix, 1);
        add(suffix, 1);
        add(segment.keys, segment.repetitions - cycle - 1);
        if let Some(first) = remaining.front_mut() {
            first.preparing = segment.preparing;
        }
        for (offset, segment) in remaining.into_iter().enumerate() {
            self.0.insert(index + offset, segment);
        }
        Some((response, false))
    }
    pub(super) fn has_substitute_response(&self) -> bool {
        self.0.iter().any(|segment| {
            !segment.keys.is_empty() || matches!(segment.action, Some(InputAction::NormalEnd))
        })
    }
    pub(super) fn pop_substitute_response(&mut self) -> Option<(QueuedKey, bool)> {
        for index in 0..self.0.len() {
            match self.0[index].action {
                Some(InputAction::NormalEnd) => {
                    return Some((
                        QueuedKey {
                            key: crate::Key::Escape,
                            source: KeySource::Script,
                            remap: false,
                        },
                        false,
                    ));
                }
                Some(
                    InputAction::GlobalStep
                    | InputAction::ExBatch(_)
                    | InputAction::ExContinuation { .. },
                ) => continue,
                None => return self.pop_at(index),
            }
        }
        None
    }
    pub(super) fn discard_generated(&mut self) {
        self.0
            .retain(|segment| !matches!(segment.action, Some(InputAction::ExBatch(_))));
        while let Some(segment) = self.0.front_mut() {
            if segment.action.is_some() {
                return;
            }
            if let Some(offset) = segment.keys[segment.next..]
                .iter()
                .position(|key| key.source == KeySource::Typed)
            {
                segment.next += offset;
                return;
            }
            if segment.repetitions > 1
                && let Some(next) = segment
                    .keys
                    .iter()
                    .position(|key| key.source == KeySource::Typed)
            {
                segment.next = next;
                segment.repetitions -= 1;
                return;
            }
            self.0.pop_front();
        }
    }
    pub(super) fn has_typed_interrupt(&self) -> bool {
        self.0.iter().any(|segment| {
            let start = if segment.repetitions > 1 {
                0
            } else {
                segment.next
            };
            segment.keys[start..]
                .iter()
                .any(|key| key.source == KeySource::Typed && key.key == crate::Key::Char('\x03'))
        })
    }
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub(super) fn mapping_prefix(&self, limit: usize) -> (Vec<QueuedKey>, bool) {
        let mut keys = Vec::new();
        for segment in &self.0 {
            if segment.action.is_some() {
                return (keys, true);
            }
            for key in std::iter::repeat_n(segment.keys.as_slice(), segment.repetitions as usize)
                .flatten()
                .skip(segment.next)
            {
                if keys.len() == limit {
                    return (keys, false);
                }
                keys.push(*key);
            }
        }
        (keys, false)
    }
    pub(super) fn keys_before_action(&self) -> impl Iterator<Item = &QueuedKey> {
        self.0
            .iter()
            .take_while(|segment| segment.action.is_none())
            .flat_map(|segment| {
                std::iter::repeat_n(segment.keys.as_slice(), segment.repetitions as usize)
                    .flatten()
                    .skip(segment.next)
            })
    }
    pub(super) fn iter(&self) -> impl Iterator<Item = &QueuedKey> {
        self.0.iter().flat_map(|segment| {
            std::iter::repeat_n(segment.keys.as_slice(), segment.repetitions as usize)
                .flatten()
                .skip(segment.next)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Key;

    #[test]
    fn lazy_segments_match_an_expanded_queue_after_consumption_and_failure() {
        let typed = |c| QueuedKey::typed(Key::Char(c));
        let generated = |c| QueuedKey {
            key: Key::Char(c),
            source: KeySource::Macro,
            remap: true,
        };
        for keys in [
            vec![generated('x')],
            vec![generated('x'), typed('t')],
            vec![typed('\x03'), generated('x')],
        ] {
            for repetitions in 0..=4 {
                for consumed in 0..=keys.len() * repetitions as usize {
                    let mut queue = InputQueue::default();
                    queue.extend(vec![typed('z')]);
                    queue.prepend(keys.clone(), repetitions);
                    let mut expected: VecDeque<_> = (0..repetitions)
                        .flat_map(|_| keys.iter().copied())
                        .chain([typed('z')])
                        .collect();
                    for _ in 0..consumed {
                        assert_eq!(queue.pop_front(), expected.pop_front());
                    }
                    assert_eq!(
                        queue.iter().copied().collect::<Vec<_>>(),
                        expected.iter().copied().collect::<Vec<_>>()
                    );
                    assert_eq!(
                        queue.has_typed_interrupt(),
                        expected
                            .iter()
                            .any(|key| key.source == KeySource::Typed
                                && key.key == Key::Char('\x03'))
                    );
                    while expected
                        .front()
                        .is_some_and(|key| key.source != KeySource::Typed)
                    {
                        expected.pop_front();
                    }
                    queue.discard_generated();
                    while let Some(key) = expected.pop_front() {
                        assert_eq!(queue.pop_front(), Some(key));
                    }
                    assert!(queue.is_empty());
                }
            }
        }
    }
    #[test]
    fn more_responses_remove_only_typed_keys_from_lazy_mixed_segments() {
        let pattern = vec![
            QueuedKey {
                key: Key::Char('x'),
                source: KeySource::Mapped,
                remap: true,
            },
            QueuedKey::typed(Key::Char(' ')),
            QueuedKey {
                key: Key::Char('l'),
                source: KeySource::Macro,
                remap: true,
            },
            QueuedKey::typed(Key::Enter),
        ];
        for repetitions in 1..=4 {
            for consumed in 0..=pattern.len() * repetitions as usize {
                let mut queue = InputQueue::default();
                queue.prepend_with_silence(pattern.clone(), repetitions, true);
                let mut oracle: VecDeque<_> =
                    (0..repetitions).flat_map(|_| pattern.clone()).collect();
                for _ in 0..consumed {
                    assert_eq!(queue.pop_front(), oracle.pop_front());
                }
                while let Some(index) = oracle.iter().position(|key| key.source == KeySource::Typed)
                {
                    assert!(queue.has_message_response());
                    assert_eq!(
                        queue.pop_message_response(),
                        Some((oracle.remove(index).unwrap(), false))
                    );
                }
                assert!(!queue.has_message_response());
                while let Some(key) = oracle.pop_front() {
                    assert_eq!(queue.pop_front(), Some(key));
                }
                assert!(queue.is_empty());
            }
        }
        let mut queue = InputQueue::default();
        queue.prepend(vec![pattern[0]], u32::MAX);
        assert!(!queue.has_message_response());
    }
}

#[cfg(test)]
mod terminal_token_tests {
    use super::*;
    #[test]
    fn literal_message_response_acknowledges_its_terminal_token() {
        let mut input = InputQueue::default();
        input.extend_terminal(9, vec![Key::Char('x')], TerminalCandidate::Literal);
        assert_eq!(input.pop_message_response().unwrap().0.key, Key::Char('x'));
        assert_eq!(input.take_terminal_consumed(), vec![(9, 1)]);
    }
}

#[cfg(test)]
mod terminal_reparse_tests {
    use super::*;
    #[test]
    fn retained_terminal_span_splits_without_duplication_or_reordering() {
        let mut input = InputQueue::default();
        input.extend_terminal(
            1,
            "abc".chars().map(Key::Char).collect(),
            TerminalCandidate::Pending,
        );
        input.pop_front();
        input.push_back(QueuedKey::typed(Key::Char('z')));
        assert!(input.reparse_terminal(
            1,
            vec![
                crate::TerminalInputPiece {
                    id: 2,
                    raw: vec![Key::Char('b')],
                    candidate: TerminalCandidate::Literal
                },
                crate::TerminalInputPiece {
                    id: 3,
                    raw: vec![Key::Char('c')],
                    candidate: TerminalCandidate::Pending
                },
            ]
        ));
        assert_eq!(
            input.iter().map(|key| key.key).collect::<Vec<_>>(),
            vec![Key::Char('b'), Key::Char('c'), Key::Char('z')]
        );
        assert!(!input.terminal_is_pending(false, false));
        input.pop_front();
        assert!(input.terminal_is_pending(false, false));
        assert_eq!(input.take_terminal_consumed(), vec![(1, 1), (2, 1)]);
    }
}

#[cfg(test)]
mod terminal_reparse_validation_tests {
    use super::*;
    use crate::TerminalInputPiece;
    #[test]
    fn invalid_reparse_preserves_raw_keys_and_other_live_tokens() {
        let piece = |id, text: &str| TerminalInputPiece {
            id,
            raw: text.chars().map(Key::Char).collect(),
            candidate: TerminalCandidate::Pending,
        };
        for pieces in [
            vec![],
            vec![piece(2, "b")],
            vec![piece(2, "bbc")],
            vec![piece(2, ""), piece(3, "bc")],
            vec![piece(2, "b"), piece(2, "c")],
            vec![piece(9, "bc")],
        ] {
            let mut input = InputQueue::default();
            input.extend_terminal(
                1,
                "abc".chars().map(Key::Char).collect(),
                TerminalCandidate::Pending,
            );
            input.pop_front();
            input.extend_terminal(9, vec![Key::Char('z')], TerminalCandidate::Pending);
            assert!(!input.reparse_terminal(1, pieces));
            assert!(input.terminal_is_pending(false, false));
            assert_eq!(
                input.iter().map(|key| key.key).collect::<Vec<_>>(),
                vec![Key::Char('b'), Key::Char('c'), Key::Char('z')]
            );
            assert_eq!(input.take_terminal_consumed(), vec![(1, 1)]);
        }
    }
}

#[cfg(test)]
mod terminal_span_tests {
    use super::*;
    #[test]
    fn multiple_terminal_tokens_and_new_raw_are_replaced_atomically() {
        let mut input = InputQueue::default();
        input.extend_terminal(1, vec![Key::Char('a')], TerminalCandidate::Pending);
        input.extend_terminal(2, vec![Key::Char('b')], TerminalCandidate::Pending);
        input.push_back(QueuedKey::typed(Key::Char('z')));
        assert!(input.reparse_terminal_span(
            &[1, 2],
            vec![Key::Char('c')],
            vec![crate::TerminalInputPiece {
                id: 3,
                raw: "abc".chars().map(Key::Char).collect(),
                candidate: TerminalCandidate::Pending,
            }]
        ));
        assert_eq!(
            input.iter().map(|key| key.key).collect::<Vec<_>>(),
            "abcz".chars().map(Key::Char).collect::<Vec<_>>()
        );
        assert!(input.take_terminal_consumed().is_empty());
    }
    #[test]
    fn a_nonterminal_segment_is_a_reparse_barrier() {
        let mut input = InputQueue::default();
        input.extend_terminal(1, vec![Key::Char('a')], TerminalCandidate::Pending);
        input.push_back(QueuedKey::typed(Key::Char('x')));
        input.extend_terminal(2, vec![Key::Char('b')], TerminalCandidate::Pending);
        assert!(!input.reparse_terminal_span(
            &[1, 2],
            vec![],
            vec![crate::TerminalInputPiece {
                id: 3,
                raw: "ab".chars().map(Key::Char).collect(),
                candidate: TerminalCandidate::Pending,
            }]
        ));
        assert_eq!(
            input.iter().map(|key| key.key).collect::<Vec<_>>(),
            "axb".chars().map(Key::Char).collect::<Vec<_>>()
        );
    }
}
