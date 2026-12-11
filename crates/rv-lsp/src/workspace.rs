use crate::PositionEncoding;
use lsp_types::{DocumentChanges, OneOf, Position, TextDocumentEdit, TextEdit, WorkspaceEdit};
use rv_core::{LspDocumentEdits, LspEncodedEdit, LspPoint, LspWorkspaceEdit};
use serde::Deserialize;
use serde_json::Value;

pub(super) fn rename_reply(
    message: &Value,
    encoding: PositionEncoding,
) -> Result<LspWorkspaceEdit, String> {
    if let Some(error) = message.get("error") {
        return Err(error["message"].as_str().unwrap_or("rename failed").into());
    }
    let invalid = "invalid LSP rename response";
    let result = message.get("result").ok_or(invalid)?;
    let result = Option::<WorkspaceEdit>::deserialize(result).map_err(|_| invalid)?;
    workspace_edit(result.unwrap_or_default(), encoding)
}

pub(super) fn workspace_edit(
    edit: WorkspaceEdit,
    encoding: PositionEncoding,
) -> Result<LspWorkspaceEdit, String> {
    let documents = if let Some(changes) = edit.document_changes {
        let edits = match changes {
            DocumentChanges::Edits(edits) => edits,
            DocumentChanges::Operations(_) => {
                return Err("resource operations in workspace edits are unsupported".into());
            }
        };
        edits
            .into_iter()
            .map(document_edit)
            .collect::<Result<_, _>>()?
    } else {
        let mut documents: Vec<_> = edit
            .changes
            .into_iter()
            .flatten()
            .map(|(uri, edits)| LspDocumentEdits {
                uri: uri.as_str().into(),
                version: None,
                edits: edits.into_iter().map(text_edit).collect(),
            })
            .collect();
        documents.sort_unstable_by(|a, b| a.uri.cmp(&b.uri));
        documents
    };
    Ok(LspWorkspaceEdit {
        documents,
        utf16: encoding == PositionEncoding::Utf16,
    })
}

fn document_edit(edit: TextDocumentEdit) -> Result<LspDocumentEdits, String> {
    let version = edit
        .text_document
        .version
        .map(u64::try_from)
        .transpose()
        .map_err(|_| "invalid document version in workspace edit")?;
    let edits = edit
        .edits
        .into_iter()
        .map(|edit| match edit {
            OneOf::Left(edit) => Ok(text_edit(edit)),
            OneOf::Right(_) => Err("annotated edits are unsupported"),
        })
        .collect::<Result<_, _>>()?;
    Ok(LspDocumentEdits {
        uri: edit.text_document.uri.as_str().into(),
        version,
        edits,
    })
}

fn text_edit(edit: TextEdit) -> LspEncodedEdit {
    let point = |pos: Position| LspPoint {
        line: pos.line,
        character: pos.character,
    };
    LspEncodedEdit {
        range: point(edit.range.start)..point(edit.range.end),
        text: edit.new_text,
    }
}
