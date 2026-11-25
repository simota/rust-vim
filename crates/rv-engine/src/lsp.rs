use crate::{Editor, Effect};
use rv_core::{LspDocument, LspMessage, LspRequest, Pos, file_uri};

#[derive(Default)]
pub(super) struct LspState {
    enabled: bool,
    document: Option<LspDocument>,
    hover: Option<u64>,
}

impl Editor {
    pub fn enable_lsp(&mut self) {
        self.lsp.enabled = true;
    }

    fn lsp_document(&self) -> Option<LspDocument> {
        let buffer = self.window(self.active_window_id())?.buffer_id();
        let path = self.syntax_path(buffer)?;
        let uri = if path.is_absolute() {
            file_uri(path)?
        } else {
            file_uri(&self.working_directory.as_ref()?.join(path))?
        };
        let language = match path.extension().and_then(std::ffi::OsStr::to_str) {
            Some("rs") => "rust",
            Some("py") => "python",
            Some("js") => "javascript",
            Some("ts") => "typescript",
            Some("lua") => "lua",
            Some("c") => "c",
            Some("h" | "cpp" | "hpp" | "cc") => "cpp",
            _ => "plaintext",
        };
        Some(LspDocument {
            uri,
            language: language.to_owned(),
            snapshot: self.buffer().snapshot(),
        })
    }

    pub fn refresh_lsp(&mut self) -> Vec<Effect> {
        if !self.lsp.enabled {
            return Vec::new();
        }
        let current = self.lsp_document();
        if let (Some(previous), Some(next)) = (&self.lsp.document, &current)
            && same_document(previous, next)
        {
            return Vec::new();
        }
        self.lsp.hover = None;
        let mut effects = Vec::new();
        if let Some(previous) = self.lsp.document.take()
            && current.as_ref().is_none_or(|next| next.uri != previous.uri)
        {
            effects.push(Effect::Lsp(LspRequest::Close { uri: previous.uri }));
        }
        if let Some(document) = current {
            effects.push(Effect::Lsp(LspRequest::Track(document.clone())));
            self.lsp.document = Some(document);
        }
        effects
    }

    pub fn request_lsp_hover(&mut self) -> Result<Vec<Effect>, String> {
        if !self.lsp.enabled {
            return Err("LSPサーバが設定されていません".into());
        }
        let document = self.lsp_document().ok_or("LSPにはファイル名が必要です")?;
        let mut effects = self.refresh_lsp();
        let (line, byte) = self.cursor();
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("LSP request overflow");
        let request = self.next_request;
        self.lsp.hover = Some(request);
        effects.push(Effect::Lsp(LspRequest::Hover {
            document,
            request,
            position: Pos { line, byte },
        }));
        Ok(effects)
    }

    pub(super) fn receive_lsp(&mut self, message: LspMessage) {
        match message {
            LspMessage::Error { message } => {
                self.report_text_cursor_message(format!("LSP: {message}"));
            }
            LspMessage::Hover {
                request,
                uri,
                version,
                text,
                ..
            } => {
                if self.lsp.hover != Some(request) {
                    return;
                }
                self.lsp.hover = None;
                let Some(current) = self.lsp_document() else {
                    return;
                };
                if current.uri != uri
                    || current.snapshot.version() != version
                    || self
                        .lsp
                        .document
                        .as_ref()
                        .is_none_or(|previous| !same_document(previous, &current))
                {
                    return;
                }
                if let Some(text) = text {
                    let lines = text
                        .lines()
                        .map(|line| {
                            crate::format_native_message(line.as_bytes(), false)
                                .display()
                                .to_owned()
                        })
                        .collect();
                    self.show_message_output(lines);
                } else {
                    self.report_text_cursor_message("LSP: 表示する情報がありません".into());
                }
            }
        }
    }
}

fn same_document(left: &LspDocument, right: &LspDocument) -> bool {
    left.uri == right.uri
        && left.snapshot.version() == right.snapshot.version()
        && left.snapshot.shares_text(&right.snapshot)
}
