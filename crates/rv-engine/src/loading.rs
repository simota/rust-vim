use crate::{BufferId, Editor, Effect, Mode, RequestId, WindowId};
use rv_core::{Buffer, FileMeta, FileOptions, IoError, Loaded, Pos};
use std::path::PathBuf;

pub struct BufferFile {
    pub recovery: Option<rv_core::RecoveryInfo>,
    pub path: PathBuf,
    pub options: FileOptions,
    pub meta: Option<FileMeta>,
    pub roundtrip_warning: bool,
}
pub(super) struct PendingLoad {
    request: RequestId,
    buffer: BufferId,
    window: WindowId,
    path: PathBuf,
}
impl Editor {
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
    pub fn file_state(&self) -> Option<&BufferFile> {
        self.files.get(&self.windows[self.active_window].buffer)
    }
    pub fn open_file(&mut self, path: PathBuf) -> Vec<Effect> {
        self.pending_clipboard = None;
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_load = Some(PendingLoad {
            request,
            buffer: self.windows[self.active_window].buffer,
            window: self.active_window,
            path: path.clone(),
        });
        self.message = Some("読み込み中".into());
        vec![Effect::LoadFile { request, path }]
    }
    pub(super) fn finish_load(
        &mut self,
        request: RequestId,
        result: Result<Loaded, IoError>,
    ) -> Vec<Effect> {
        if self
            .pending_load
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        let pending = self.pending_load.take().expect("matching load request");
        match result {
            Ok(loaded) => {
                let original = pending.buffer;
                let target = if let Some((&id, _)) = self
                    .buffer_names
                    .iter()
                    .find(|(_, name)| **name == pending.path)
                {
                    id
                } else if !self.buffer_names.contains_key(&original)
                    && self.buffers[original].len_bytes() == 0
                    && self.buffers[original].state_version() == 0
                {
                    original
                } else {
                    self.new_buffer(String::new())
                };
                let empty = loaded.text.is_empty()
                    && (!loaded.options.endofline
                        || loaded.meta.as_ref().is_none_or(|meta| meta.len == 0));
                self.buffers[target] = Buffer::with_empty_buffer(loaded.text, empty);
                crate::visual::initialize_marks(&mut self.buffers[target]);
                if target != original {
                    let cursor = self.windows[pending.window].cursor;
                    self.buffers[original].set_mark('"', cursor);
                    self.windows[pending.window].alternate = Some(original);
                }
                self.windows[pending.window].buffer = target;
                self.buffer_names
                    .entry(target)
                    .or_insert_with(|| pending.path.clone());
                self.saved_versions.insert(target, 0);
                self.files.insert(
                    target,
                    BufferFile {
                        path: pending.path,
                        recovery: loaded.recovery.clone(),
                        options: loaded.options,
                        meta: loaded.meta,
                        roundtrip_warning: loaded.roundtrip_warning,
                    },
                );
                let context =
                    crate::motion::destination(&self.buffers[target], Pos::default(), '^', None, 1)
                        .unwrap()
                        .0;
                for (_, window) in self
                    .windows
                    .iter_mut()
                    .filter(|(_, window)| window.buffer == target)
                {
                    window.cursor = Pos::default();
                    window.context_marks = [Some(context), Some(Pos::default())];
                    window.topline = 0;
                    window.top_screen_row = 0;
                    window.desired_column = None;
                }
                self.mode = Mode::Normal;
                self.insert_recording = None;
                self.insert_count = 1;
                self.pending_change = None;
                self.parser.reset();
                self.record_register_pending = false;
                self.command_line = None;
                self.message = if loaded.recovery.is_some() {
                    Some("未完了の保存を検出しました。保存前の内容です。:recover で元ファイルを復元してください".into())
                } else {
                    loaded.roundtrip_warning.then(|| {
                        "文字コードの往復変換が一致しません。上書きには :w! が必要です".into()
                    })
                };
            }
            Err(error) => self.message = Some(error.0),
        }
        self.drain_input()
    }
}
