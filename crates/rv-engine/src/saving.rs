use crate::{BufferFile, BufferId, Editor, Effect, RequestId};
use rv_core::{FileOptions, IoError, SavedMeta, WriteOptions};
use std::path::PathBuf;

pub(super) struct PendingSave {
    recovery: bool,
    request: RequestId,
    buffer: BufferId,
    version: u64,
    path: PathBuf,
    options: FileOptions,
    quit: bool,
    associate: bool,
}
impl Editor {
    pub fn is_modified(&self) -> bool {
        let id = self.windows[self.active_window].buffer;
        self.files
            .get(&id)
            .is_some_and(|file| file.recovery.is_some())
            || self.buffers[id].version() != self.saved_versions.get(&id).copied().unwrap_or(0)
    }
    pub(super) fn file_command(&mut self, command: &str) -> Vec<Effect> {
        let command = command.trim();
        if matches!(command, "q" | "q!") {
            if command == "q!" || !self.is_modified() {
                return vec![Effect::Quit];
            }
            self.message = Some("未保存の変更があります。保存するか :q! で破棄してください".into());
            return Vec::new();
        }
        if command == "recover" {
            return self.recover_command();
        }
        let (name, argument) = command
            .split_once(char::is_whitespace)
            .unwrap_or((command, ""));
        if !matches!(name, "w" | "w!" | "wq" | "wq!") {
            self.message = Some(format!("未対応のコマンドです: {name}"));
            return Vec::new();
        }
        if self.pending_save.is_some() {
            self.message = Some("保存が完了するまでお待ちください".into());
            return Vec::new();
        }
        let file = self.file_state();
        let path = if argument.trim().is_empty() {
            file.map(|file| file.path.clone())
        } else {
            Some(PathBuf::from(argument.trim()))
        };
        let Some(path) = path else {
            self.message = Some("ファイル名がありません".into());
            return Vec::new();
        };
        let same_path = file.is_some_and(|file| file.path == path);
        if same_path && file.is_some_and(|file| file.recovery.is_some()) {
            self.message = Some("未完了の保存を先に :recover で復元してください".into());
            return Vec::new();
        }
        let format = file.map_or_else(FileOptions::default, |file| file.options);
        let mut options = WriteOptions {
            format,
            expected: file
                .filter(|_| same_path)
                .and_then(|file| file.meta.clone()),
            force: name.ends_with('!'),
            roundtrip_warning: file.is_some_and(|file| file.roundtrip_warning),
        };
        if options.roundtrip_warning && !options.force {
            self.message =
                Some("文字コードの往復変換が一致しません。上書きには :w! が必要です".into());
            return Vec::new();
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        let id = self.windows[self.active_window].buffer;
        let snapshot = self.buffers[id].snapshot();
        if snapshot.len_bytes() == 0
            && snapshot.version() == 0
            && self.file_state().is_none_or(|file| file.meta.is_none())
        {
            options.format.endofline = false;
        }
        self.pending_save = Some(PendingSave {
            recovery: false,
            request,
            buffer: id,
            version: snapshot.version(),
            path: path.clone(),
            options: format,
            quit: name.starts_with("wq"),
            associate: self.file_state().is_none() || same_path,
        });
        self.message = Some("保存中".into());
        vec![Effect::SaveFile {
            request,
            path,
            snapshot,
            options,
        }]
    }
    fn recover_command(&mut self) -> Vec<Effect> {
        if self.pending_save.is_some() {
            self.message = Some("保存または復元が完了するまでお待ちください".into());
            return Vec::new();
        }
        let Some(file) = self.file_state() else {
            self.message = Some("復元するファイルがありません".into());
            return Vec::new();
        };
        let Some(recovery) = file.recovery.clone() else {
            self.message = Some("復元するバックアップがありません".into());
            return Vec::new();
        };
        let path = file.path.clone();
        let options = file.options;
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_save = Some(PendingSave {
            request,
            buffer: self.windows[self.active_window].buffer,
            version: 0,
            path: path.clone(),
            options,
            quit: false,
            associate: true,
            recovery: true,
        });
        self.message = Some("元ファイルを復元中".into());
        vec![Effect::RecoverFile {
            request,
            path,
            recovery,
            version: 0,
        }]
    }
    pub(super) fn finish_save(
        &mut self,
        request: RequestId,
        result: Result<SavedMeta, IoError>,
    ) -> Vec<Effect> {
        if self
            .pending_save
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        let pending = self.pending_save.take().expect("matching save request");
        match result {
            Ok(saved) if saved.version == pending.version => {
                if pending.associate {
                    self.saved_versions.insert(pending.buffer, pending.version);
                    self.files.insert(
                        pending.buffer,
                        BufferFile {
                            path: pending.path,
                            recovery: None,
                            options: pending.options,
                            meta: Some(saved.meta),
                            roundtrip_warning: pending.recovery
                                && self
                                    .files
                                    .get(&pending.buffer)
                                    .is_some_and(|file| file.roundtrip_warning),
                        },
                    );
                }
                self.message = Some(
                    if pending.recovery {
                        "元ファイルを復元しました"
                    } else {
                        "保存しました"
                    }
                    .into(),
                );
                if pending.quit && self.buffers[pending.buffer].version() == pending.version {
                    return vec![Effect::Quit];
                }
            }
            Ok(_) => self.message = Some("保存結果のバージョンが一致しません".into()),
            Err(error) => self.message = Some(error.0),
        }
        Vec::new()
    }
}
