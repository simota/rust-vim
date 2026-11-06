use crate::{Editor, OptionValue};
use rv_core::Pos;

impl Editor {
    /// Ex用の1始まりの行アドレス。検索履歴は失敗時も更新する。
    pub fn search_address(
        &mut self,
        pattern: &str,
        forward: bool,
        current: usize,
    ) -> Result<usize, String> {
        self.search_forward = forward;
        if !pattern.is_empty() {
            self.set_search_pattern(pattern.to_owned());
        }
        let pattern = self
            .search_pattern
            .as_ref()
            .ok_or("直前の検索がありません")?;
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        let regex = rv_regex::Regex::compile(
            pattern.as_str(),
            rv_regex::CompileOptions {
                ignore_case: enabled("ignorecase"),
                smart_case: enabled("smartcase"),
                ..Default::default()
            },
        )
        .map_err(|error| error.to_string())?;
        let snapshot = self.buffer().snapshot();
        let total = self.buffer().line_count();
        let origin = current.saturating_sub(1).min(total - 1);
        let wrap = enabled("wrapscan");
        let visual = self.mark('<').zip(self.mark('>')).and_then(|(a, b)| {
            let a = self.buffer().pos_to_byte(a)?;
            let b = self.buffer().pos_to_byte(b)?;
            Some(a.min(b)..=a.max(b))
        });
        let mut start = 0;
        let mut best = None;
        while let Some(found) = regex
            .find(&snapshot, start, visual.clone())
            .map_err(|error| error.to_string())?
        {
            let consumed = self
                .buffer()
                .byte_to_pos(found.consumed.start)
                .expect("match start")
                .line;
            let reported = self
                .buffer()
                .byte_to_pos(found.range.start)
                .expect("reported start")
                .line;
            let rank = if forward && current == 0 {
                Some(consumed)
            } else if forward {
                if consumed == origin && reported > origin {
                    Some(0)
                } else if consumed > origin {
                    Some(consumed - origin)
                } else if wrap {
                    Some(total - origin + consumed)
                } else {
                    None
                }
            } else if consumed <= origin && reported < origin {
                Some(origin - consumed)
            } else if wrap && consumed >= origin {
                Some(origin + total - consumed)
            } else {
                None
            };
            if let Some(rank) = rank
                && best
                    .is_none_or(|(previous, _)| rank < previous || (!forward && rank == previous))
            {
                best = Some((rank, reported + 1));
            }
            // 後方検索は同じ行の最後の一致を使う。前方の初行では、
            // 通常の一致を飛ばした後に別の一致が\zsで次行へ届く場合がある。
            let continue_line = reported == consumed && (!forward || consumed == origin);
            if continue_line {
                if let Some((chunk, offset)) = snapshot.chunk_at_byte(found.range.start)
                    && let Some(c) = chunk[found.range.start - offset..].chars().next()
                {
                    start = found.range.start + c.len_utf8();
                    continue;
                }
                break;
            }
            if consumed + 1 >= total {
                break;
            }
            start = self
                .buffer()
                .pos_to_byte(Pos {
                    line: consumed + 1,
                    byte: 0,
                })
                .expect("next line");
        }
        best.map(|(_, line)| line)
            .ok_or_else(|| "検索パターンが見つかりません".into())
    }
    pub fn search_forward(&self) -> bool {
        self.search_forward
    }
}
