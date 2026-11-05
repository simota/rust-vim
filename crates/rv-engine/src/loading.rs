use crate::{BufferId, Editor, Effect, Event, Mode, RequestId};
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
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_load = Some(PendingLoad {
            request,
            buffer: self.windows[self.active_window].buffer,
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
                self.buffers[pending.buffer] = Buffer::new(loaded.text);
                self.saved_versions.insert(pending.buffer, 0);
                self.files.insert(
                    pending.buffer,
                    BufferFile {
                        path: pending.path,
                        recovery: loaded.recovery.clone(),
                        options: loaded.options,
                        meta: loaded.meta,
                        roundtrip_warning: loaded.roundtrip_warning,
                    },
                );
                for (_, window) in self
                    .windows
                    .iter_mut()
                    .filter(|(_, window)| window.buffer == pending.buffer)
                {
                    window.cursor = Pos::default();
                    window.topline = 0;
                    window.top_screen_row = 0;
                    window.desired_column = None;
                }
                self.mode = Mode::Normal;
                self.pending_g = false;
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
        let mut effects = Vec::new();
        while let Some(key) = self.load_keys.pop_front() {
            effects.extend(self.handle(Event::Key(key)));
        }
        effects
    }
}
