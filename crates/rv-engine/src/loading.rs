use crate::{BufferId, Editor, Effect, Mode, RequestId, WindowId};
use rv_core::{
    Buffer, Edit, FileMeta, FileOptions, IoError, Loaded, MarkPolicy, Pos, Transaction, UndoSave,
};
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
    edit: bool,
}
impl Editor {
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
    pub fn file_state(&self) -> Option<&BufferFile> {
        self.files.get(&self.windows[self.active_window].buffer)
    }
    pub(super) fn is_pending_load(&self, request: RequestId) -> bool {
        self.pending_load
            .as_ref()
            .is_some_and(|pending| pending.request == request)
    }
    pub(super) fn cancel_ex_load(&mut self, request: RequestId) {
        if self.is_pending_load(request) {
            self.pending_load = None;
        }
    }
    pub(super) fn edit_command(
        &mut self,
        path: Option<PathBuf>,
        force: bool,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        if !force && self.is_modified() {
            return Err("未保存の変更があります。保存するか :e! で破棄してください".into());
        }
        let path = path
            .or_else(|| {
                self.buffer_names
                    .get(&self.windows[self.active_window].buffer)
                    .cloned()
            })
            .ok_or("ファイル名がありません")?;
        Ok(self.start_load(path, true))
    }
    pub fn open_file(&mut self, path: PathBuf) -> Vec<Effect> {
        self.start_load(path, false)
    }
    fn start_load(&mut self, path: PathBuf, edit: bool) -> Vec<Effect> {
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
            edit,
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
        let succeeded = result.is_ok();
        match result {
            Ok(loaded) => {
                let original = pending.buffer;
                let known = self
                    .buffer_names
                    .iter()
                    .find(|(_, name)| **name == pending.path)
                    .map(|(&id, _)| id);
                let target = if let Some(id) = known {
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
                let old_cursor = self.windows[pending.window].cursor;
                let reload = pending.edit && known.is_some();
                let cursor = if reload && target == original {
                    self.buffers[target].set_mark('"', old_cursor);
                    old_cursor
                } else if reload {
                    self.buffers[target].mark('"').unwrap_or_default()
                } else {
                    Pos::default()
                };
                if reload {
                    let before = if target == original {
                        reload_undo_cursor(&self.buffers[target], &loaded.text, old_cursor)
                    } else {
                        cursor
                    };
                    self.buffers[target].close_undo_group();
                    let length = self.buffers[target].len_bytes();
                    let tx = Transaction {
                        edits: vec![Edit {
                            range: 0..length,
                            text: loaded.text.into(),
                        }],
                        mark_policy: MarkPolicy::Reload { empty },
                        undo_save: if target == original {
                            UndoSave::Save
                        } else {
                            UndoSave::Reset
                        },
                        cursor_before: before,
                        cursor_after: cursor,
                    };
                    if target == original {
                        let context = &mut self.windows[pending.window].context_marks;
                        self.buffers[target].with_context_marks(context, |buffer| buffer.apply(tx));
                    } else {
                        self.buffers[target].apply(tx);
                    }
                    self.buffers[target].close_undo_group();
                    self.buffers[target].clear_operation_marks();
                    if !empty || loaded.meta.is_some() {
                        self.buffers[target].set_mark('[', Pos::default());
                    }
                    if !empty {
                        let last = self.buffers[target].line_count() - 1;
                        self.buffers[target].set_mark(
                            ']',
                            Pos {
                                line: last,
                                byte: 0,
                            },
                        );
                    }
                } else {
                    self.buffers[target] = Buffer::with_empty_buffer(loaded.text, empty);
                    if pending.edit && loaded.meta.is_none() && empty {
                        self.buffers[target].set_mark('"', Pos::default());
                    } else {
                        crate::visual::initialize_marks(&mut self.buffers[target]);
                    }
                }
                if target != original {
                    let cursor = self.windows[pending.window].cursor;
                    self.buffers[original].set_mark('"', cursor);
                    self.windows[pending.window].alternate = Some(original);
                }
                self.windows[pending.window].buffer = target;
                self.buffer_names
                    .entry(target)
                    .or_insert_with(|| pending.path.clone());
                self.saved_versions
                    .insert(target, self.buffers[target].state_version());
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
                let cursor = if pending.edit {
                    let row = cursor.line.min(self.buffers[target].line_count() - 1);
                    crate::motion::destination(
                        &self.buffers[target],
                        Pos { line: row, byte: 0 },
                        '^',
                        None,
                        1,
                    )
                    .unwrap()
                    .0
                } else {
                    Pos::default()
                };
                let context =
                    crate::motion::destination(&self.buffers[target], Pos::default(), '^', None, 1)
                        .unwrap()
                        .0;
                for (_, window) in self
                    .windows
                    .iter_mut()
                    .filter(|(_, window)| window.buffer == target)
                {
                    window.cursor = cursor;
                    if !pending.edit || target != original {
                        window.context_marks = [
                            Some(if pending.edit {
                                Pos::default()
                            } else {
                                context
                            }),
                            Some(Pos::default()),
                        ];
                    }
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
        if pending.edit
            && self
                .pending_ex
                .as_ref()
                .is_some_and(|ex| ex.request == request)
        {
            self.finish_ex_io(request, succeeded, Vec::new())
        } else {
            if pending.edit && !succeeded {
                self.flush_generated_input();
            }
            self.drain_input()
        }
    }
}

// Vimのu_find_first_changed()は新しい本文の最終行を比較しない。
fn reload_undo_cursor(buffer: &Buffer, text: &str, cursor: Pos) -> Pos {
    let lines: Vec<_> = text.split('\n').collect();
    let mut row = 0;
    while row + 1 < lines.len() && row < buffer.line_count() {
        if !buffer
            .line_content(row)
            .unwrap()
            .chars()
            .eq(lines[row].chars())
        {
            return Pos { line: row, byte: 0 };
        }
        row += 1;
    }
    if lines.len() != buffer.line_count() {
        Pos { line: row, byte: 0 }
    } else {
        cursor
    }
}
