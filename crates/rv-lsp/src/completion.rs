use crate::PositionEncoding;
use lsp_types::{
    CompletionClientCapabilities, CompletionItem, CompletionItemCapability, CompletionResponse,
    CompletionTextEdit, InsertTextFormat,
};
use rv_core::{LspCompletionItem, LspTextEdit, Pos, Snapshot};
use serde::Deserialize;
use serde_json::Value;
use std::ops::Range;

pub(super) fn capabilities() -> CompletionClientCapabilities {
    CompletionClientCapabilities {
        completion_item: Some(CompletionItemCapability {
            snippet_support: Some(false),
            insert_replace_support: Some(true),
            ..Default::default()
        }),
        context_support: Some(true),
        ..Default::default()
    }
}

pub(super) fn decode(
    encoding: PositionEncoding,
    snapshot: &Snapshot,
    message: &Value,
) -> Result<Vec<LspCompletionItem>, String> {
    if let Some(error) = message.get("error") {
        return Err(error["message"]
            .as_str()
            .unwrap_or("completion request failed")
            .to_owned());
    }
    let response = message.get("result").ok_or("invalid completion response")?;
    let response = Option::<CompletionResponse>::deserialize(response)
        .map_err(|_| "invalid completion response")?;
    let mut items = match response {
        None => return Ok(Vec::new()),
        Some(CompletionResponse::Array(items)) => items,
        Some(CompletionResponse::List(list)) => list.items,
    };
    fn order(item: &CompletionItem) -> &str {
        item.sort_text.as_deref().unwrap_or(&item.label)
    }
    items.sort_by(|left, right| order(left).cmp(order(right)));
    let range = |range: lsp_types::Range| -> Option<Range<Pos>> {
        let start = encoding.decode(snapshot, range.start)?;
        let end = encoding.decode(snapshot, range.end)?;
        ((start.line, start.byte) <= (end.line, end.byte)).then_some(start..end)
    };
    let convert = |item: CompletionItem| {
        if item.insert_text_format == Some(InsertTextFormat::SNIPPET) {
            return None;
        }
        let (text, primary) = match item.text_edit {
            Some(CompletionTextEdit::Edit(edit)) => (edit.new_text, Some(range(edit.range)?)),
            Some(CompletionTextEdit::InsertAndReplace(edit)) => {
                (edit.new_text, Some(range(edit.insert)?))
            }
            None => (item.insert_text.unwrap_or_else(|| item.label.clone()), None),
        };
        let additional_edits = item
            .additional_text_edits
            .unwrap_or_default()
            .into_iter()
            .map(|edit| {
                Some(LspTextEdit {
                    range: range(edit.range)?,
                    text: edit.new_text,
                })
            })
            .collect::<Option<_>>()?;
        Some(LspCompletionItem {
            label: item.label,
            text,
            range: primary,
            additional_edits,
        })
    };
    Ok(items.into_iter().filter_map(convert).collect())
}
