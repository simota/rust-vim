use crate::{BufferId, Editor, Effect, OptionValue, RequestId, WindowId};
use rv_core::Snapshot;
use rv_regex::{CompileOptions, HighlightMap, Regex};
use std::{ops::RangeInclusive, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHighlightRequest {
    pub id: RequestId,
    pub snapshot: Snapshot,
    pub pattern: String,
    pub ignore_case: bool,
    pub smart_case: bool,
    pub visual: Option<RangeInclusive<usize>>,
}
impl SearchHighlightRequest {
    /// 実行ファイル側のワーカーから呼ぶ、I/Oのない走査。
    pub fn run(
        &self,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<Arc<HighlightMap>>, String> {
        if cancelled() {
            return Ok(None);
        }
        Regex::compile(
            &self.pattern,
            CompileOptions {
                ignore_case: self.ignore_case,
                smart_case: self.smart_case,
                ..Default::default()
            },
        )
        .map_err(|error| error.to_string())?
        .highlights(&self.snapshot, self.visual.clone(), cancelled)
        .map(|map| map.map(Arc::new))
        .map_err(|error| error.to_string())
    }
}

pub(super) struct HighlightState {
    job: SearchHighlightRequest,
    window: WindowId,
    buffer: BufferId,
    pending: bool,
    map: Option<Arc<HighlightMap>>,
}
fn enabled(editor: &Editor, name: &str) -> bool {
    matches!(editor.option(name), Some(OptionValue::Bool(true)))
}
impl HighlightState {
    fn matches(&self, editor: &Editor) -> bool {
        let snapshot = editor.buffer().snapshot();
        enabled(editor, "hlsearch")
            && self.window == editor.active_window
            && self.buffer == editor.windows[editor.active_window].buffer
            && self.job.snapshot.version() == snapshot.version()
            && self.job.snapshot.shares_text(&snapshot)
            && editor
                .search_pattern
                .as_ref()
                .map(|pattern| pattern.as_str())
                == Some(self.job.pattern.as_str())
            && self.job.ignore_case == enabled(editor, "ignorecase")
            && self.job.smart_case == enabled(editor, "smartcase")
            && (!self.job.pattern.contains(r"\%V")
                || self.job.visual == editor.search_visual_range())
    }
}
impl Editor {
    pub fn search_highlights(&self) -> Option<&HighlightMap> {
        self.search_highlights
            .as_ref()
            .filter(|state| state.matches(self))?
            .map
            .as_deref()
    }
    pub(super) fn refresh_search_highlights(&mut self) -> Vec<Effect> {
        if !enabled(self, "hlsearch") || self.search_pattern.is_none() {
            return if self.search_highlights.take().is_some() {
                vec![Effect::CancelSearchHighlights]
            } else {
                Vec::new()
            };
        }
        if self
            .search_highlights
            .as_ref()
            .is_some_and(|state| state.matches(self))
        {
            return Vec::new();
        }
        let pattern = self.search_pattern.as_ref().expect("search pattern");
        let visual = pattern
            .as_str()
            .contains(r"\%V")
            .then(|| self.search_visual_range())
            .flatten();
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let job = SearchHighlightRequest {
            id: RequestId(self.next_request),
            snapshot: self.buffer().snapshot(),
            pattern: pattern.as_str().to_owned(),
            ignore_case: enabled(self, "ignorecase"),
            smart_case: enabled(self, "smartcase"),
            visual,
        };
        self.search_highlights = Some(HighlightState {
            job: job.clone(),
            window: self.active_window,
            buffer: self.windows[self.active_window].buffer,
            pending: true,
            map: None,
        });
        vec![Effect::SearchHighlights(job)]
    }
    pub(super) fn finish_search_highlights(
        &mut self,
        request: RequestId,
        result: Result<Arc<HighlightMap>, String>,
    ) {
        if self
            .search_highlights
            .as_ref()
            .is_some_and(|state| state.pending && state.job.id == request && state.matches(self))
        {
            let state = self.search_highlights.as_mut().expect("pending search");
            state.pending = false;
            state.map = result.ok();
        }
    }
}
