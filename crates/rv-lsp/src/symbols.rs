use crate::PositionEncoding;
use lsp_types::{
    DocumentSymbol, DocumentSymbolResponse, OneOf, Position, SymbolInformation, SymbolKind,
    SymbolKindCapability, WorkspaceSymbolResponse,
};
use rv_core::{LspLocation, LspSymbol, file_path_from_uri};
use serde::Deserialize;
use serde_json::Value;

const KINDS: [(SymbolKind, &str); 26] = [
    (SymbolKind::FILE, "file"),
    (SymbolKind::MODULE, "module"),
    (SymbolKind::NAMESPACE, "namespace"),
    (SymbolKind::PACKAGE, "package"),
    (SymbolKind::CLASS, "class"),
    (SymbolKind::METHOD, "method"),
    (SymbolKind::PROPERTY, "property"),
    (SymbolKind::FIELD, "field"),
    (SymbolKind::CONSTRUCTOR, "constructor"),
    (SymbolKind::ENUM, "enum"),
    (SymbolKind::INTERFACE, "interface"),
    (SymbolKind::FUNCTION, "function"),
    (SymbolKind::VARIABLE, "variable"),
    (SymbolKind::CONSTANT, "constant"),
    (SymbolKind::STRING, "string"),
    (SymbolKind::NUMBER, "number"),
    (SymbolKind::BOOLEAN, "boolean"),
    (SymbolKind::ARRAY, "array"),
    (SymbolKind::OBJECT, "object"),
    (SymbolKind::KEY, "key"),
    (SymbolKind::NULL, "null"),
    (SymbolKind::ENUM_MEMBER, "enum member"),
    (SymbolKind::STRUCT, "struct"),
    (SymbolKind::EVENT, "event"),
    (SymbolKind::OPERATOR, "operator"),
    (SymbolKind::TYPE_PARAMETER, "type parameter"),
];

pub(super) fn kinds() -> SymbolKindCapability {
    SymbolKindCapability {
        value_set: Some(KINDS.iter().map(|&(kind, _)| kind).collect()),
    }
}

pub(super) fn decode(
    message: &Value,
    document: Option<&str>,
    encoding: PositionEncoding,
) -> Result<Vec<LspSymbol>, String> {
    if let Some(remote) = message.get("error") {
        return Err(remote["message"]
            .as_str()
            .unwrap_or("symbol search failed")
            .into());
    }
    let invalid = "invalid LSP symbol response";
    let value = message.get("result").ok_or(invalid)?;
    let utf16 = encoding == PositionEncoding::Utf16;
    if let Some(uri) = document {
        let response = Option::<DocumentSymbolResponse>::deserialize(value).map_err(|_| invalid)?;
        Ok(match response {
            Some(DocumentSymbolResponse::Nested(symbols)) => {
                let mut out = Vec::new();
                flatten(symbols, None, uri, utf16, &mut out);
                out
            }
            Some(DocumentSymbolResponse::Flat(symbols)) => {
                let path = file_path_from_uri(uri);
                symbols
                    .into_iter()
                    .filter(|symbol| {
                        let target = symbol.location.uri.as_str();
                        target == uri
                            || path.as_ref().is_some_and(|path| {
                                file_path_from_uri(target).as_ref() == Some(path)
                            })
                    })
                    .filter_map(|symbol| flat(symbol, utf16))
                    .collect()
            }
            None => Vec::new(),
        })
    } else {
        let response =
            Option::<WorkspaceSymbolResponse>::deserialize(value).map_err(|_| invalid)?;
        Ok(match response {
            Some(WorkspaceSymbolResponse::Flat(symbols)) => symbols
                .into_iter()
                .filter_map(|symbol| flat(symbol, utf16))
                .collect(),
            Some(WorkspaceSymbolResponse::Nested(symbols)) => symbols
                .into_iter()
                .filter_map(|symbol| {
                    let OneOf::Left(location) = symbol.location else {
                        return None;
                    };
                    hit(
                        symbol.name,
                        symbol.container_name,
                        symbol.kind,
                        location.uri.as_str(),
                        location.range.start,
                        utf16,
                    )
                })
                .collect(),
            None => Vec::new(),
        })
    }
}

fn flat(symbol: SymbolInformation, utf16: bool) -> Option<LspSymbol> {
    hit(
        symbol.name,
        symbol.container_name,
        symbol.kind,
        symbol.location.uri.as_str(),
        symbol.location.range.start,
        utf16,
    )
}

fn flatten(
    symbols: Vec<DocumentSymbol>,
    container: Option<&str>,
    uri: &str,
    utf16: bool,
    out: &mut Vec<LspSymbol>,
) {
    for symbol in symbols {
        let Some(hit) = hit(
            symbol.name,
            container.map(str::to_owned),
            symbol.kind,
            uri,
            symbol.selection_range.start,
            utf16,
        ) else {
            continue;
        };
        let qualified = symbol.children.as_ref().map(|_| match container {
            Some(container) => format!("{container} / {}", hit.name),
            None => hit.name.clone(),
        });
        out.push(hit);
        if let Some(children) = symbol.children {
            flatten(children, qualified.as_deref(), uri, utf16, out);
        }
    }
}

fn hit(
    name: String,
    container: Option<String>,
    kind: SymbolKind,
    uri: &str,
    position: Position,
    utf16: bool,
) -> Option<LspSymbol> {
    let name = one_line(&name);
    if name.is_empty() {
        return None;
    }
    Some(LspSymbol {
        location: LspLocation {
            uri: uri.into(),
            line: position.line,
            character: position.character,
            utf16,
        },
        name,
        container: container
            .map(|text| one_line(&text))
            .filter(|text| !text.is_empty()),
        kind: KINDS
            .iter()
            .find_map(|&(candidate, label)| (candidate == kind).then_some(label))
            .unwrap_or("symbol"),
    })
}

fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
