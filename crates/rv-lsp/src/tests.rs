use super::*;
use rv_core::Buffer;

#[test]
fn default_position_encoding_is_utf16_and_utf8_is_preferred() {
    let encodings = PositionEncoding::supported();
    assert_eq!(
        encodings,
        [PositionEncodingKind::UTF8, PositionEncodingKind::UTF16]
    );
    assert_eq!(
        PositionEncoding::from_server(None),
        Some(PositionEncoding::Utf16)
    );
    assert_eq!(
        PositionEncoding::from_server(Some(&PositionEncodingKind::UTF8)),
        Some(PositionEncoding::Utf8)
    );
    assert_eq!(
        PositionEncoding::from_server(Some(&PositionEncodingKind::UTF32)),
        None
    );
}

#[test]
fn positions_roundtrip_non_bmp_cjk_combining_text_and_skip_lf() {
    let snapshot = Buffer::new("head\nα😀日e\u{301}\n".into()).snapshot();
    for (byte, units) in [(0, 0), (2, 1), (6, 3), (9, 4), (10, 5), (12, 6)] {
        let core = Pos { line: 1, byte };
        let utf8 = Position::new(1, byte as u32);
        let utf16 = Position::new(1, units);
        assert_eq!(PositionEncoding::Utf8.encode(&snapshot, core), Some(utf8));
        assert_eq!(PositionEncoding::Utf16.encode(&snapshot, core), Some(utf16));
        assert_eq!(PositionEncoding::Utf8.decode(&snapshot, utf8), Some(core));
        assert_eq!(PositionEncoding::Utf16.decode(&snapshot, utf16), Some(core));
    }
    assert_eq!(
        PositionEncoding::Utf8.decode(&snapshot, Position::new(1, 3)),
        None
    );
    assert_eq!(
        PositionEncoding::Utf16.decode(&snapshot, Position::new(1, 2)),
        None
    );
    assert_eq!(
        PositionEncoding::Utf16.decode(&snapshot, Position::new(1, 999)),
        Some(Pos { line: 1, byte: 12 })
    );
    assert_eq!(
        PositionEncoding::Utf16.decode(&snapshot, Position::new(2, 0)),
        Some(Pos { line: 2, byte: 0 })
    );
}

#[test]
fn lifecycle_synchronizes_documents_and_drops_a_late_hover() {
    use rv_core::{Edit, LspDocument, LspMessage, LspRequest, MarkPolicy, Transaction, UndoSave};
    use serde_json::json;

    let mut client = Client::default();
    let boot = client.start(None).unwrap();
    assert_eq!(boot["method"], "initialize");
    assert_eq!(
        boot["params"]["capabilities"]["general"]["positionEncodings"],
        json!(["utf-8", "utf-16"])
    );
    let mut buffer = Buffer::new("😀text".into());
    let document = |buffer: &Buffer| LspDocument {
        uri: "file:///work/main.rs".into(),
        language: "rust".into(),
        snapshot: buffer.snapshot(),
    };
    assert!(
        client
            .request(LspRequest::Track(document(&buffer)))
            .is_empty()
    );
    let ready = client.receive(json!({
        "id": boot["id"], "jsonrpc": "2.0",
        "result": {"capabilities": {
            "textDocumentSync": {"openClose": true, "change": 2},
            "hoverProvider": true
        }}
    }));
    let [Action::Send(initialized), Action::Send(opened)] = ready.as_slice() else {
        panic!("{ready:?}")
    };
    assert_eq!(initialized["method"], "initialized");
    assert_eq!(opened["method"], "textDocument/didOpen");

    let hover = |client: &mut Client, buffer: &Buffer, request| {
        let output = client.request(LspRequest::Hover {
            document: document(buffer),
            request,
            position: Pos { line: 0, byte: 4 },
        });
        let [Action::Send(message)] = output.as_slice() else {
            panic!("{output:?}")
        };
        assert_eq!(
            message["params"]["position"],
            json!({"line":0,"character":2})
        );
        message["id"].clone()
    };
    let stale = hover(&mut client, &buffer, 9);
    buffer.apply(Transaction {
        edits: vec![Edit {
            range: 8..8,
            text: "!".into(),
        }],
        mark_policy: MarkPolicy::Text,
        undo_save: UndoSave::Save,
        cursor_before: Pos::default(),
        cursor_after: Pos::default(),
    });
    let changes = client.request(LspRequest::Track(document(&buffer)));
    let [Action::Send(change)] = changes.as_slice() else {
        panic!("{changes:?}")
    };
    assert_eq!(change["method"], "textDocument/didChange");
    assert_eq!(
        change["params"]["contentChanges"][0]["range"]["end"],
        json!({"line":0,"character":6})
    );
    assert!(
        client
            .receive(json!({"jsonrpc":"2.0","id":stale,"result":null}))
            .is_empty()
    );

    let current = hover(&mut client, &buffer, 10);
    let result = client.receive(json!({
        "jsonrpc":"2.0","id":current,"result": {
            "contents": {"kind":"plaintext", "value":"a hover"},
            "range":{"start":{"line":0,"character":2},"end":{"line":0,"character":3}}
        }
    }));
    let [
        Action::Event(LspMessage::Hover {
            request,
            version,
            text,
            range,
            ..
        }),
    ] = result.as_slice()
    else {
        panic!("{result:?}")
    };
    assert_eq!((*request, *version), (10, 1));
    assert_eq!(text.as_deref(), Some("a hover"));
    assert_eq!(
        *range,
        Some(Pos { line: 0, byte: 4 }..Pos { line: 0, byte: 5 })
    );

    let shutdown = client.request(LspRequest::Shutdown);
    let [Action::Send(close), Action::Send(shutdown)] = shutdown.as_slice() else {
        panic!("{shutdown:?}")
    };
    assert_eq!(close["method"], "textDocument/didClose");
    assert_eq!(shutdown["method"], "shutdown");
    let exit = client.receive(json!({"jsonrpc":"2.0", "id":shutdown["id"], "result":null}));
    let [Action::Send(message), Action::Exit] = exit.as_slice() else {
        panic!("{exit:?}")
    };
    assert_eq!(message["method"], "exit");
}

#[test]
fn an_explicit_utf8_server_receives_byte_columns() {
    use rv_core::{LspDocument, LspRequest};
    use serde_json::json;
    let mut client = Client::default();
    let boot = client.start(Some("file:///work")).unwrap();
    assert_eq!(boot["params"]["workspaceFolders"][0]["uri"], "file:///work");
    assert!(client.start(None).is_none());
    assert_eq!(
        client
            .receive(json!({
                "jsonrpc": "2.0", "id": boot["id"],
                "result": {"capabilities": {"positionEncoding": "utf-8"}}
            }))
            .len(),
        1
    );
    let result = client.request(LspRequest::Hover {
        document: LspDocument {
            uri: "file:///work/main.rs".into(),
            language: "rust".into(),
            snapshot: Buffer::new("😀function".into()).snapshot(),
        },
        request: 2,
        position: Pos { line: 0, byte: 4 },
    });
    let [Action::Send(hover)] = result.as_slice() else {
        panic!("{result:?}");
    };
    assert_eq!(hover["params"]["position"], json!({"line":0,"character":4}));
}
