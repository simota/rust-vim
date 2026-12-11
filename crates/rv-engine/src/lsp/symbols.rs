use crate::{BufferId, Editor, Effect, ExSilence, Mode, WindowId};
use rv_core::{LspRequest, LspSymbol, LspSymbolQuery, Snapshot};

pub(super) struct Pending {
    pub(super) request: u64,
    window: WindowId,
    buffer: BufferId,
    snapshot: Snapshot,
    uri: Option<String>,
    revision: u64,
    title: String,
    silence: ExSilence,
}

impl Editor {
    pub fn request_lsp_symbols(
        &mut self,
        workspace_query: Option<&str>,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if !self.lsp.enabled {
            return Err("LSPサーバが設定されていません".into());
        }
        let (query, uri, title) = if let Some(text) = workspace_query {
            let text = text.trim();
            if text.is_empty() {
                return Err("E471: Argument required".into());
            }
            (
                LspSymbolQuery::Workspace(text.into()),
                None,
                format!(":lspworkspace {text}"),
            )
        } else {
            let (buffer, document) = self.lsp_document().ok_or("LSPにはファイル名が必要です")?;
            let path = self.syntax_path(buffer).expect("LSP document path");
            let title = format!(":lspsymbols {}", path.display());
            let uri = document.uri.clone();
            (LspSymbolQuery::Document(document), Some(uri), title)
        };
        let mut effects = self.refresh_lsp();
        let request = self.next_lsp_request();
        self.lsp.definition = None;
        self.lsp.locations = None;
        self.lsp.symbols = Some(Pending {
            request,
            window: self.active_window,
            buffer: self.windows[self.active_window].buffer,
            snapshot: self.buffer().snapshot(),
            uri,
            revision: self.quickfix.revision,
            title,
            silence,
        });
        effects.push(Effect::Lsp(LspRequest::Symbols { request, query }));
        Ok(effects)
    }

    pub(super) fn receive_lsp_symbols(
        &mut self,
        request: u64,
        result: Result<Vec<LspSymbol>, String>,
    ) -> Vec<Effect> {
        let Some(pending) = self
            .lsp
            .symbols
            .take_if(|pending| pending.request == request)
        else {
            return Vec::new();
        };
        let snapshot = self.buffer().snapshot();
        if self.active_window != pending.window
            || self.windows[self.active_window].buffer != pending.buffer
            || snapshot.version() != pending.snapshot.version()
            || !snapshot.shares_text(&pending.snapshot)
            || pending
                .uri
                .as_ref()
                .is_some_and(|uri| self.buffer_uri(pending.buffer).as_ref() != Some(uri))
            || self.quickfix.revision != pending.revision
            || self.mode != Mode::Normal
            || self.command_line.is_some()
            || self.command_is_pending()
        {
            return Vec::new();
        }
        let symbols = match result {
            Ok(symbols) => symbols,
            Err(error) => {
                if pending.silence != ExSilence::MessagesAndErrors {
                    let message = crate::format_native_message(error.as_bytes(), false);
                    self.report_text_cursor_message(format!("LSP: {}", message.display()));
                }
                return Vec::new();
            }
        };
        let items = symbols.into_iter().map(|symbol| {
            let container = symbol
                .container
                .map_or_else(String::new, |parent| format!("{parent} / "));
            let label = format!("[{}] {container}{}", symbol.kind, symbol.name);
            let text = crate::format_native_message(label.as_bytes(), false)
                .display()
                .to_owned();
            (symbol.location, text.into())
        });
        let empty =
            (pending.silence == ExSilence::Inherit).then_some("LSP: シンボルが見つかりません");
        self.show_lsp_locations(items, pending.title, empty)
    }
}
