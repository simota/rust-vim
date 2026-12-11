use super::*;
use rv_core::Buffer;

#[test]
fn completion_decodes_arrays_and_lists_and_preserves_plain_text_insertions() {
    use serde_json::json;

    let snapshot = Buffer::new("😀it".into()).snapshot();
    let items = json!([
        {"label": "displayed label", "insertText": "iteration", "sortText": "02"},
        {"label": "item", "sortText": "01", "textEdit": {
            "range": {"start": {"line": 0, "character": 2}, "end": {"line": 0, "character": 4}},
            "newText": "item()"
        }},
        {"label": "invalid start", "textEdit": {
            "range": {"start": {"line": 0, "character": 1}, "end": {"line": 0, "character": 4}},
            "newText": "corrupt"
        }}
    ]);
    for value in [
        items.clone(),
        json!({"items": items, "isIncomplete": false}),
    ] {
        let decoded = completion::decode(
            PositionEncoding::Utf16,
            &snapshot,
            &json!({"result": value}),
        )
        .unwrap();
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[0].label, "item");
        assert_eq!(decoded[0].text, "item()");
        assert_eq!(
            decoded[0].range,
            Some(Pos { line: 0, byte: 4 }..Pos { line: 0, byte: 6 })
        );
        assert_eq!(decoded[1].text, "iteration");
        assert_eq!(decoded[1].range, None);
    }
}

#[test]
fn completion_reports_unsupported_servers_with_the_matching_ticket() {
    use rv_core::{LspDocument, LspMessage, LspRequest};
    use serde_json::json;

    let mut client = Client::default();
    let boot = client.start(None).unwrap();
    client.receive(json!({"id": boot["id"], "result": {"capabilities": {}}}));
    let document = LspDocument {
        uri: "file:///work/main.rs".into(),
        language: "rust".into(),
        snapshot: Buffer::new("item".into()).snapshot(),
    };
    let actions = client.request(LspRequest::Completion {
        document: document.clone(),
        request: 24,
        position: Pos::default(),
    });
    assert!(matches!(
        actions.as_slice(),
        [Action::Event(LspMessage::Completion { request: 24, uri, result: Err(_), .. })]
            if uri == &document.uri
    ));
}

#[test]
fn references_encode_the_cursor_and_keep_the_targets_in_server_units() {
    use rv_core::{LspDocument, LspLocation, LspMessage, LspRequest};
    use serde_json::json;

    for (encoding, character) in [("utf-8", 4), ("utf-16", 2)] {
        let mut client = Client::default();
        let boot = client.start(None).unwrap();
        client.receive(json!({"id": boot["id"], "result": {"capabilities": {
            "positionEncoding": encoding, "referencesProvider": {}
        }}}));
        let document = LspDocument {
            uri: "file:///work/main.rs".into(),
            language: "rust".into(),
            snapshot: Buffer::new("😀item".into()).snapshot(),
        };
        let actions = client.request(LspRequest::References {
            document: document.clone(),
            request: 24,
            position: Pos { line: 0, byte: 4 },
            include_declaration: true,
        });
        let [Action::Send(message)] = actions.as_slice() else {
            panic!("{actions:?}");
        };
        assert_eq!(message["method"], "textDocument/references");
        assert_eq!(message["params"]["context"]["includeDeclaration"], true);
        assert_eq!(
            message["params"]["position"],
            json!({"line": 0, "character": character})
        );
        let reply = client.receive(json!({"id": message["id"], "result": [{
            "uri": "file:///work/other.rs", "range": {
                "start": {"line": 3, "character": 6}, "end": {"line": 3, "character": 10}
            }
        }]}));
        let [
            Action::Event(LspMessage::References {
                request: 24,
                uri,
                version,
                result: Ok(locations),
            }),
        ] = reply.as_slice()
        else {
            panic!("{reply:?}");
        };
        assert_eq!(uri, &document.uri);
        assert_eq!(*version, document.snapshot.version());
        assert_eq!(
            locations,
            &[LspLocation {
                uri: "file:///work/other.rs".into(),
                line: 3,
                character: 6,
                utf16: encoding == "utf-16",
            }]
        );
    }
}

#[test]
fn references_distinguish_unsupported_empty_and_malformed_replies() {
    use rv_core::{LspDocument, LspMessage, LspRequest};
    use serde_json::json;

    let document = LspDocument {
        uri: "file:///work/main.rs".into(),
        language: "rust".into(),
        snapshot: Buffer::new("item".into()).snapshot(),
    };
    for supported in [false, true] {
        let mut client = Client::default();
        let boot = client.start(None).unwrap();
        client.receive(json!({"id": boot["id"], "result": {"capabilities": {
            "referencesProvider": supported
        }}}));
        let request = || LspRequest::References {
            document: document.clone(),
            request: 24,
            position: Pos::default(),
            include_declaration: false,
        };
        if supported {
            for (result, expected) in [
                (json!(null), Ok(Vec::new())),
                (
                    json!({"locations": []}),
                    Err("invalid LSP references response".to_owned()),
                ),
            ] {
                let actions = client.request(request());
                let [Action::Send(message)] = actions.as_slice() else {
                    panic!("{actions:?}");
                };
                assert_eq!(message["params"]["context"]["includeDeclaration"], false);
                let reply = client.receive(json!({"id": message["id"], "result": result}));
                assert!(matches!(reply.as_slice(),
                    [Action::Event(LspMessage::References { request: 24, result, .. })]
                    if result == &expected));
            }
        } else {
            assert!(matches!(client.request(request()).as_slice(),
                [Action::Event(LspMessage::References { request: 24, result: Err(error), .. })]
                if error == "server does not support references"));
        }
    }
}

#[test]
fn formatting_uses_the_requested_scope_and_decodes_all_edits_in_the_negotiated_encoding() {
    use rv_core::{LspDocument, LspMessage, LspRequest, LspTextEdit};
    use serde_json::json;

    let start = Pos { line: 0, byte: 4 };
    let end = Pos { line: 0, byte: 7 };
    let document = LspDocument {
        uri: "file:///work/format.rs".into(),
        language: "rust".into(),
        snapshot: Buffer::new("😀foo\nbar".into()).snapshot(),
    };
    for (encoding, first, last) in [("utf-8", 4, 7), ("utf-16", 2, 5)] {
        let mut client = Client::default();
        let boot = client.start(None).unwrap();
        client.receive(json!({"id": boot["id"], "result": {"capabilities": {
            "positionEncoding": encoding, "documentFormattingProvider": true,
            "documentRangeFormattingProvider": {},
        }}}));
        for range in [None, Some(start..end)] {
            let actions = client.request(LspRequest::Format {
                document: document.clone(),
                request: 42,
                range: range.clone(),
                tab_size: 3,
                insert_spaces: true,
            });
            let [Action::Send(message)] = actions.as_slice() else {
                panic!("{actions:?}");
            };
            let start_json = json!({"line":0,"character":first});
            let end_json = json!({"line":0,"character":last});
            if range.is_some() {
                assert_eq!(message["method"], "textDocument/rangeFormatting");
                assert_eq!(
                    message["params"]["range"],
                    json!({"start":start_json,"end":end_json})
                );
            } else {
                assert_eq!(message["method"], "textDocument/formatting");
                assert!(message["params"].get("range").is_none());
            }
            assert_eq!(
                message["params"]["options"],
                json!({"tabSize":3,"insertSpaces":true})
            );
            let reply = client.receive(json!({"id":message["id"],"result":[{
                "range":{"start":start_json,"end":end_json},"newText":"x"
            }]}));
            assert!(
                matches!(reply.as_slice(), [Action::Event(LspMessage::Format {
                request: 42, result: Ok(edits), ..
            })] if edits == &[LspTextEdit { range: start..end, text: "x".into() }])
            );
        }
    }
}

#[test]
fn the_document_outline_uses_nested_selection_ranges_and_ignores_foreign_flat_entries() {
    use rv_core::{LspDocument, LspMessage, LspRequest, LspSymbolQuery};
    use serde_json::json;
    let mut client = Client::default();
    let init = client.start(None).unwrap();
    assert_eq!(
        init["params"]["capabilities"]["textDocument"]["documentSymbol"]["hierarchicalDocumentSymbolSupport"],
        true
    );
    client.receive(
        json!({"id": init["id"], "result": {"capabilities": {"documentSymbolProvider": true}}}),
    );
    let uri = "file:///work/outline.rs";
    let query = LspSymbolQuery::Document(LspDocument {
        uri: uri.into(),
        language: "rust".into(),
        snapshot: Buffer::new("mod N {\nfn 猫() {}\n}".into()).snapshot(),
    });
    let actions = client.request(LspRequest::Symbols { request: 43, query });
    let [Action::Send(request)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(request["method"], "textDocument/documentSymbol");
    assert_eq!(request["params"]["textDocument"]["uri"], uri);
    let range = |line, start, end| {
        json!({
            "start":{"line":line,"character":start},"end":{"line":line,"character":end}
        })
    };
    let response = client.receive(json!({"id": request["id"], "result": [{
        "name": "N", "kind": 2,
        "range":{"start":{"line":0,"character":0},"end":{"line":2,"character":1}},
        "selectionRange":range(0,4,5),
        "children":[{"name":"猫","kind":12,"range":range(1,0,9),"selectionRange":range(1,3,4)}]
    }]}));
    let [
        Action::Event(LspMessage::Symbols {
            request: 43,
            result: Ok(symbols),
        }),
    ] = response.as_slice()
    else {
        panic!("{response:?}");
    };
    assert_eq!(symbols.len(), 2);
    let child = &symbols[1];
    assert_eq!(
        (child.name.as_str(), child.container.as_deref(), child.kind),
        ("猫", Some("N"), "function")
    );
    assert_eq!(
        (
            child.location.line,
            child.location.character,
            child.location.utf16
        ),
        (1, 3, true)
    );
    let flat = crate::symbols::document(&json!({"result":[
        {"name":"global","kind":14,"location":{"uri":uri,"range":range(1,2,4)}},
        {"name":"wrong file","kind":12,"location":{"uri":"file:///work/elsewhere.rs","range":range(0,0,1)}}
    ]}), uri, PositionEncoding::Utf8).unwrap();
    assert_eq!(flat.len(), 1);
    assert_eq!(flat[0].name, "global");
    assert!(!flat[0].location.utf16);
}

#[test]
fn workspace_symbol_queries_cancel_older_requests_and_accept_only_located_results() {
    use rv_core::{LspMessage, LspRequest, LspSymbolQuery};
    use serde_json::json;
    let mut client = Client::default();
    let init = client.start(None).unwrap();
    assert_eq!(
        init["params"]["capabilities"]["workspace"]["symbol"]["resolveSupport"]["properties"],
        json!(["location.range"])
    );
    client.receive(json!({"id":init["id"],"result":{"capabilities":{
        "workspaceSymbolProvider":{},"positionEncoding":"utf-8"
    }}}));
    let search = |request, query: &str| LspRequest::Symbols {
        request,
        query: LspSymbolQuery::Workspace(query.into()),
    };
    let actions = client.request(search(41, "old"));
    let [Action::Send(first)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    let actions = client.request(search(42, "new query"));
    let [Action::Send(cancel), Action::Send(request)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(cancel["method"], "$/cancelRequest");
    assert_eq!(cancel["params"]["id"], first["id"]);
    assert_eq!(request["method"], "workspace/symbol");
    assert_eq!(request["params"]["query"], "new query");
    assert!(
        client
            .receive(json!({"id":first["id"],"result":null}))
            .is_empty()
    );
    let response = client.receive(json!({"id":request["id"],"result":[
        {"name":"new","kind":23, "containerName":"module","data":{"id":2},"location":{
            "uri":"file:///work/new.rs","range":{"start":{"line":2,"character":4},"end":{"line":2,"character":7}}
        }},
        {"name":"unlocated","kind":12,"location":{"uri":"file:///work/unknown.rs"}}
    ]}));
    let [
        Action::Event(LspMessage::Symbols {
            request: 42,
            result: Ok(symbols),
        }),
    ] = response.as_slice()
    else {
        panic!("{response:?}");
    };
    assert_eq!(symbols.len(), 1);
    assert_eq!(
        (
            symbols[0].name.as_str(),
            symbols[0].kind,
            symbols[0].location.line
        ),
        ("new", "struct", 2)
    );
    assert!(!symbols[0].location.utf16);
}

#[test]
fn workspace_resolve_preserves_server_order_and_keeps_other_matches_on_error() {
    use rv_core::{LspMessage, LspRequest, LspSymbolQuery};
    use serde_json::json;
    let mut client = Client::default();
    let init = client.start(None).unwrap();
    client.receive(json!({"id":init["id"],"result":{"capabilities":{
        "workspaceSymbolProvider":{"resolveProvider":true}
    }}}));
    let actions = client.request(LspRequest::Symbols {
        request: 44,
        query: LspSymbolQuery::Workspace("target".into()),
    });
    let [Action::Send(search)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    let uri = "file:///work/symbols.rs";
    let range = json!({"start":{"line":3,"character":9},"end":{"line":3,"character":15}});
    let missing = json!({"name":"missing","kind":12,"location":{"uri":uri},"data":{"key":7}});
    let first = json!({"name":"first","kind":12,"location":{"uri":uri},"data":{"key":8}});
    let second = json!({"name":"second","kind":12,"location":{"uri":uri,"range":range}});
    let actions = client.receive(json!({"id":search["id"],"result":[missing,first,second]}));
    let [Action::Send(resolve_missing), Action::Send(resolve_first)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(resolve_missing["params"], missing);
    assert_eq!(resolve_first["method"], "workspaceSymbol/resolve");
    assert_eq!(resolve_first["params"], first);
    let mut resolved = first;
    resolved["location"]["range"] = range;
    assert!(
        client
            .receive(json!({"id":resolve_first["id"],"result":resolved}))
            .is_empty()
    );
    let actions = client.receive(json!({
        "id":resolve_missing["id"],"error":{"code":-32603,"message":"cannot locate"}
    }));
    let [
        Action::Event(LspMessage::Symbols {
            request: 44,
            result: Ok(symbols),
        }),
    ] = actions.as_slice()
    else {
        panic!("{actions:?}");
    };
    assert_eq!(
        symbols
            .iter()
            .map(|hit| hit.name.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert_eq!(symbols[0].location.character, 9);
    assert!(symbols[0].location.utf16);
}

#[test]
fn cancelling_workspace_resolve_stops_sending_queued_requests_and_drops_late_replies() {
    use rv_core::{LspRequest, LspSymbolQuery};
    use serde_json::json;
    let mut client = Client::default();
    let init = client.start(None).unwrap();
    client.receive(json!({"id":init["id"],"result":{"capabilities":{
        "workspaceSymbolProvider":{"resolveProvider":true}
    }}}));
    let actions = client.request(LspRequest::Symbols {
        request: 45,
        query: LspSymbolQuery::Workspace("target".into()),
    });
    let [Action::Send(search)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    let candidates = (0..17)
        .map(|key| {
            json!({
                "name":format!("symbol{key}"), "kind":12, "data":key,
                "location":{"uri":"file:///work/matches.rs"}
            })
        })
        .collect::<Vec<_>>();
    let actions = client.receive(json!({"id":search["id"],"result":candidates}));
    assert_eq!(actions.len(), 16);
    let cancelled = client.request(LspRequest::CancelSymbols { request: 45 });
    assert_eq!(cancelled.len(), actions.len());
    for (sent, cancelled) in actions.iter().zip(cancelled) {
        let (Action::Send(resolve), Action::Send(cancel)) = (sent, cancelled) else {
            panic!("expected requests");
        };
        assert_eq!(cancel["method"], "$/cancelRequest");
        assert_eq!(cancel["params"]["id"], resolve["id"]);
        assert!(
            client
                .receive(json!({"id":resolve["id"],"result":null}))
                .is_empty()
        );
    }
}

#[test]
fn rename_transmits_utf16_and_preserves_versions_for_every_target() {
    use rv_core::{LspDocument, LspMessage, LspRequest};
    use serde_json::json;
    let mut client = Client::default();
    let init = client.start(None).unwrap();
    client.receive(json!({"id":init["id"],"result":{"capabilities":{"renameProvider":true}}}));
    let current = "file:///work/current.rs";
    let other = "file:///work/other.rs";
    let actions = client.request(LspRequest::Rename {
        document: LspDocument {
            uri: current.into(),
            language: "rust".into(),
            snapshot: Buffer::new("😀old".into()).snapshot(),
        },
        request: 64,
        position: Pos { line: 0, byte: 4 },
        new_name: "updated".into(),
    });
    let [Action::Send(rename)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(rename["method"], "textDocument/rename");
    assert_eq!(
        rename["params"],
        json!({
            "textDocument":{"uri":current}, "position":{"line":0,"character":2}, "newName":"updated"
        })
    );
    let range = json!({"start":{"line":0,"character":2},"end":{"line":0,"character":5}});
    let actions = client.receive(json!({"id":rename["id"],"result":{"documentChanges":[
        {"textDocument":{"uri":current,"version":4},"edits":[{"range":range,"newText":"updated"}]},
        {"textDocument":{"uri":other,"version":null},"edits":[{"range":range,"newText":"updated"}]}
    ]}}));
    let [
        Action::Event(LspMessage::WorkspaceEdit {
            request: 64,
            result: Ok(edit),
            ..
        }),
    ] = actions.as_slice()
    else {
        panic!("{actions:?}");
    };
    assert!(edit.utf16);
    assert_eq!(edit.documents[0].version, Some(4));
    assert_eq!(edit.documents[0].edits[0].range.start.character, 2);
    assert_eq!(edit.documents[1].uri, other);
    assert_eq!(edit.documents[1].version, None);
}

#[test]
fn only_an_explicit_code_action_can_run_a_registered_command_and_request_an_edit() {
    use rv_core::{LspDocument, LspEditFollowup, LspMessage, LspRequest};
    use serde_json::json;
    let mut client = Client::default();
    let init = client.start(None).unwrap();
    client.receive(json!({"id":init["id"],"result":{"capabilities":{
        "codeActionProvider":{"resolveProvider":true}, "executeCommandProvider":{"commands":["fix"]}
    }}}));
    let push = json!({"id":"edit","method":"workspace/applyEdit","params":{"edit":{}}});
    let actions = client.receive(push.clone());
    let [Action::Send(rejected)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(rejected["result"]["applied"], false);
    let actions = client.request(LspRequest::CodeActions {
        document: LspDocument {
            uri: "file:///work/file.rs".into(),
            language: "rust".into(),
            snapshot: Buffer::new("old".into()).snapshot(),
        },
        request: 70,
        range: Pos::default()..Pos { line: 0, byte: 3 },
    });
    let [Action::Send(query)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    let action = json!({"title":"Repair","kind":"quickfix","data":{"key":1}});
    let actions = client.receive(json!({"id":query["id"],"result":[action]}));
    assert!(matches!(actions.as_slice(),
        [Action::Event(LspMessage::CodeActions { request: 70, result: Ok(choices) })]
        if choices.len() == 1 && choices[0].title == "Repair"
    ));
    let actions = client.request(LspRequest::SelectCodeAction {
        request: 71,
        list: 70,
        index: 0,
    });
    let [Action::Send(resolve)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(resolve["method"], "codeAction/resolve");
    assert_eq!(resolve["params"], action);
    let mut resolved = action;
    resolved["command"] = json!({"title":"Repair","command":"fix","arguments":[3]});
    let actions = client.receive(json!({"id":resolve["id"],"result":resolved}));
    assert!(matches!(
        actions.as_slice(),
        [Action::Event(LspMessage::WorkspaceEdit {
            request: 71,
            result: Ok(_),
            followup: LspEditFollowup::ExecuteCodeAction
        })]
    ));
    let actions = client.request(LspRequest::ExecuteCodeAction { request: 71 });
    let [Action::Send(command)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(command["method"], "workspace/executeCommand");
    assert_eq!(command["params"]["arguments"], json!([3]));
    let actions = client.receive(push);
    let [
        Action::Event(LspMessage::WorkspaceEdit {
            request: 71,
            result: Ok(_),
            followup: LspEditFollowup::Answer { ticket },
        }),
    ] = actions.as_slice()
    else {
        panic!("{actions:?}");
    };
    let actions = client.request(LspRequest::AnswerWorkspaceEdit {
        ticket: *ticket,
        error: None,
    });
    let [Action::Send(reply)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(reply["id"], "edit");
    assert_eq!(reply["result"]["applied"], true);
    let actions = client.receive(json!({"id":command["id"],"result":null}));
    assert!(matches!(
        actions.as_slice(),
        [Action::Event(LspMessage::CodeActionFinished {
            request: 71,
            error: None
        })]
    ));
}

#[test]
fn code_actions_resolve_a_deferred_edit_before_running_the_supplied_command() {
    use rv_core::{LspDocument, LspEditFollowup, LspMessage, LspRequest};
    use serde_json::json;

    let mut client = Client::default();
    let boot = client.start(None).unwrap();
    client.receive(json!({"id":boot["id"],"result":{"capabilities":{
        "codeActionProvider":{"resolveProvider":true}, "executeCommandProvider":{"commands":["check"]}
    }}}));
    let uri = "file:///work/file.rs";
    let actions = client.request(LspRequest::CodeActions {
        document: LspDocument {
            uri: uri.into(),
            language: "rust".into(),
            snapshot: Buffer::new("old".into()).snapshot(),
        },
        request: 70,
        range: Pos::default()..Pos { line: 0, byte: 3 },
    });
    let [Action::Send(query)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    let mut action = json!({
        "title":"Repair and check", "data":{"key":1},
        "command":{"title":"Check", "command":"check"}
    });
    client.receive(json!({"id":query["id"],"result":[action]}));
    let actions = client.request(LspRequest::SelectCodeAction {
        request: 71,
        list: 70,
        index: 0,
    });
    let [Action::Send(resolve)] = actions.as_slice() else {
        panic!("{actions:?}");
    };
    assert_eq!(resolve["method"], "codeAction/resolve");
    assert_eq!(resolve["params"], action);
    assert_eq!(query["params"]["context"]["triggerKind"], 1);
    action["edit"] = json!({"changes":{(uri):[{
        "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":3}},
        "newText":"fixed"
    }]}});
    let reply = client.receive(json!({"id":resolve["id"],"result":action}));
    assert!(
        matches!(reply.as_slice(), [Action::Event(LspMessage::WorkspaceEdit {
        request: 71, result: Ok(edit), followup: LspEditFollowup::ExecuteCodeAction,
    })] if edit.documents[0].edits[0].text == "fixed")
    );
    let actions = client.request(LspRequest::ExecuteCodeAction { request: 71 });
    assert!(matches!(actions.as_slice(), [Action::Send(command)]
        if command["method"] == "workspace/executeCommand"
            && command["params"]["command"] == "check"));
}

#[test]
fn invalid_format_coordinates_and_an_unsupported_range_report_errors() {
    use rv_core::{LspDocument, LspMessage, LspRequest};
    use serde_json::json;

    let mut client = Client::default();
    let boot = client.start(None).unwrap();
    client.receive(json!({"id": boot["id"], "result": {"capabilities": {
        "documentFormattingProvider": true, "documentRangeFormattingProvider": false
    }}}));
    let document = LspDocument {
        uri: "file:///work/format.rs".into(),
        language: "rust".into(),
        snapshot: Buffer::new("😀".into()).snapshot(),
    };
    let request = |range| LspRequest::Format {
        document: document.clone(),
        request: 42,
        range,
        tab_size: 4,
        insert_spaces: false,
    };
    assert!(
        matches!(client.request(request(Some(Pos::default()..Pos {line:0, byte:4}))).as_slice(),
        [Action::Event(LspMessage::Format { result: Err(error), .. })]
        if error == "server does not support range formatting")
    );
    for offset in [1, 3] {
        let outgoing = client.request(request(None));
        let [Action::Send(message)] = outgoing.as_slice() else {
            panic!("{outgoing:?}");
        };
        let reply = client.receive(json!({"id":message["id"],"result":[{
            "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":offset}},
            "newText":"xyz"
        }]}));
        assert!(matches!(
            reply.as_slice(),
            [Action::Event(LspMessage::Format {
                request: 42,
                result: Err(_),
                ..
            })]
        ));
    }
}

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

mod feedback {
    use super::*;
    use rv_core::{
        DiagnosticSeverity, Edit, LspDocument, LspLocation, LspMessage, LspRequest, MarkPolicy,
        Transaction, UndoSave,
    };
    use serde_json::{Value, json};

    const URI: &str = "file:///work/main.rs";

    fn ready_client(encoding: &str, save: bool) -> Client {
        let mut client = Client::default();
        let boot = client.start(None).unwrap();
        let capabilities = boot["params"]["capabilities"]["textDocument"].clone();
        assert_eq!(capabilities["publishDiagnostics"]["versionSupport"], true);
        assert_eq!(capabilities["definition"]["linkSupport"], true);
        let mut sync = json!({"openClose": true, "change": 1});
        if save {
            sync["save"] = json!({});
        }
        client.receive(json!({
            "jsonrpc": "2.0", "id": boot["id"],
            "result": {"capabilities": {"positionEncoding": encoding, "textDocumentSync": sync}}
        }));
        client
    }

    fn document(buffer: &Buffer) -> LspDocument {
        LspDocument {
            uri: URI.into(),
            language: "rust".into(),
            snapshot: buffer.snapshot(),
        }
    }

    fn insert(buffer: &mut Buffer, at: usize, text: &str) {
        buffer.apply(Transaction {
            edits: vec![Edit {
                range: at..at,
                text: text.into(),
            }],
            mark_policy: MarkPolicy::Text,
            undo_save: UndoSave::Save,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
    }

    fn publish(version: Option<u64>, diagnostics: Value) -> Value {
        let mut params = json!({"uri": URI, "diagnostics": diagnostics});
        if let Some(version) = version {
            params["version"] = json!(version);
        }
        json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": params})
    }

    fn raw(line: u32, start: u32, end: u32, message: &str) -> Value {
        json!({
            "range": {"start": {"line": line, "character": start},
                      "end": {"line": line, "character": end}},
            "severity": 1, "source": "rustc", "message": message
        })
    }

    fn diagnostics(actions: Vec<Action>) -> (Option<u64>, Vec<rv_core::LspDiagnostic>) {
        let [
            Action::Event(LspMessage::Diagnostics {
                version,
                diagnostics,
                ..
            }),
        ] = actions.as_slice()
        else {
            panic!("{actions:?}")
        };
        (*version, diagnostics.clone())
    }

    fn at(line: usize, byte: usize) -> Pos {
        Pos { line, byte }
    }

    #[test]
    fn utf16_diagnostics_decode_japanese_columns_and_clamp_to_the_text() {
        let mut client = ready_client("utf-16", false);
        let buffer = Buffer::new("let 日本 = x;\nend\n".into());
        client.request(LspRequest::Track(document(&buffer)));
        let (version, items) = diagnostics(client.receive(publish(
            Some(0),
            json!([
                raw(0, 4, 6, "names"),
                {"range": {"start": {"line": 1, "character": 1}, "end": {"line": 9, "character": 0}},
                 "severity": 2, "message": "past the end"},
            ]),
        )));
        assert_eq!(version, Some(0));
        assert_eq!(items[0].range, at(0, 4)..at(0, 10));
        assert_eq!(items[0].severity, DiagnosticSeverity::Error);
        assert_eq!(items[0].source.as_deref(), Some("rustc"));
        assert_eq!(items[1].range, at(1, 1)..at(2, 0));
        assert_eq!(items[1].severity, DiagnosticSeverity::Warning);
        assert!(items.iter().all(|item| item.earlier.is_none()));
    }

    #[test]
    fn a_publication_uses_the_text_of_its_version_or_is_dropped() {
        let mut client = ready_client("utf-8", false);
        let mut buffer = Buffer::new("aaaa\nbbbb\n".into());
        client.request(LspRequest::Track(document(&buffer)));
        let opened = buffer.version();
        insert(&mut buffer, 0, "日本\n");
        client.request(LspRequest::Track(document(&buffer)));
        // Line 0 of the opened text is `aaaa`; its column 2 is a byte offset.
        let (version, items) =
            diagnostics(client.receive(publish(Some(opened), json!([raw(0, 2, 3, "a")]))));
        assert_eq!(version, Some(opened));
        assert_eq!(items[0].range, at(0, 2)..at(0, 3));
        // Without a version the latest text is used.
        let (version, _) = diagnostics(client.receive(publish(None, json!([raw(0, 3, 6, "b")]))));
        assert_eq!(version, Some(buffer.version()));
        // A version the client never sent cannot be positioned.
        assert!(
            client
                .receive(publish(Some(99), json!([raw(0, 0, 1, "c")])))
                .is_empty()
        );
    }

    #[test]
    fn untracked_documents_keep_raw_diagnostics_until_opened() {
        let mut client = ready_client("utf-8", false);
        assert!(
            client
                .receive(publish(None, json!([raw(1, 0, 2, "later")])))
                .is_empty()
        );
        let buffer = Buffer::new("x\nyy\n".into());
        let actions = client.request(LspRequest::Track(document(&buffer)));
        let [
            Action::Send(open),
            Action::Event(LspMessage::Diagnostics {
                version,
                diagnostics,
                ..
            }),
        ] = actions.as_slice()
        else {
            panic!("{actions:?}")
        };
        assert_eq!(open["method"], "textDocument/didOpen");
        assert_eq!(*version, Some(buffer.version()));
        assert_eq!(diagnostics[0].range, at(1, 0)..at(1, 2));
        client.request(LspRequest::Close { uri: URI.into() });
        let (version, items) = diagnostics_of(client.receive(publish(None, json!([]))));
        assert_eq!((version, items.len()), (None, 0));
    }

    fn diagnostics_of(actions: Vec<Action>) -> (Option<u64>, Vec<rv_core::LspDiagnostic>) {
        diagnostics(actions)
    }

    #[test]
    fn re_sent_diagnostics_point_back_to_their_first_version_until_saved() {
        let mut client = ready_client("utf-8", true);
        let mut buffer = Buffer::new("fn main() {\n    let x: u32 = \"s\";\n}\n".into());
        client.request(LspRequest::Track(document(&buffer)));
        let first = buffer.version();
        let error = raw(1, 17, 20, "mismatched types");
        let (_, items) = diagnostics(client.receive(publish(Some(first), json!([error]))));
        assert!(items[0].earlier.is_none());
        insert(&mut buffer, 0, "// one\n// two\n");
        client.request(LspRequest::Track(document(&buffer)));
        // The server re-sends the old result under the new version.
        let (version, items) =
            diagnostics(client.receive(publish(Some(buffer.version()), json!([error.clone()]))));
        assert_eq!(version, Some(buffer.version()));
        assert_eq!(items[0].range, at(1, 6)..at(1, 6));
        assert_eq!(items[0].earlier, Some((first, at(1, 17)..at(1, 20))));

        let saved = client.request(LspRequest::Saved {
            uri: URI.into(),
            written: buffer.snapshot(),
        });
        let [Action::Send(notification)] = saved.as_slice() else {
            panic!("{saved:?}")
        };
        assert_eq!(notification["method"], "textDocument/didSave");
        assert_eq!(notification["params"]["textDocument"]["uri"], URI);
        assert!(
            notification["params"].get("text").is_none(),
            "includeText not requested"
        );
        let (_, items) = diagnostics(client.receive(publish(
            Some(buffer.version()),
            json!([raw(3, 17, 20, "mismatched types")]),
        )));
        assert!(items[0].earlier.is_none());
    }

    #[test]
    fn results_that_only_fit_the_saved_text_point_back_to_it() {
        let mut client = ready_client("utf-8", false);
        let mut buffer =
            Buffer::new("mod util;\n\nfn main() {\n    let x: u32 = \"s\";\n}\n".into());
        client.request(LspRequest::Track(document(&buffer)));
        let opened = buffer.version();
        insert(&mut buffer, 0, "// one\n// two\n");
        client.request(LspRequest::Track(document(&buffer)));
        // `cargo check` ran on the file: line 3 column 17 is the string there,
        // but line 3 of the edited text is empty.
        let (_, items) = diagnostics(client.receive(publish(
            Some(buffer.version()),
            json!([
                raw(3, 17, 20, "mismatched types"),
                raw(0, 0, 2, "fits both")
            ]),
        )));
        assert_eq!(items[0].range, at(0, 0)..at(0, 2));
        assert!(
            items[0].earlier.is_none(),
            "a position valid in both texts is trusted"
        );
        assert_eq!(items[1].range, at(3, 0)..at(3, 0));
        assert_eq!(items[1].earlier, Some((opened, at(3, 17)..at(3, 20))));
        // Without the save capability no notification is sent.
        assert!(
            client
                .request(LspRequest::Saved {
                    uri: URI.into(),
                    written: buffer.snapshot(),
                })
                .is_empty()
        );
    }

    #[test]
    fn a_save_records_the_written_text_and_sends_it_when_asked() {
        let mut client = Client::default();
        let boot = client.start(None).unwrap();
        client.receive(json!({
            "jsonrpc": "2.0", "id": boot["id"],
            "result": {"capabilities": {"positionEncoding": "utf-8",
                "textDocumentSync": {"openClose": true, "change": 1, "save": {"includeText": true}}}}
        }));
        let mut buffer = Buffer::new("a\n".into());
        client.request(LspRequest::Track(document(&buffer)));
        insert(&mut buffer, 0, "fn main() {\n    let x: u32 = \"s\";\n");
        client.request(LspRequest::Track(document(&buffer)));
        let written = buffer.snapshot();
        // A continuation such as `:write | 1delete` edits the buffer, and the
        // edit is sent before the save is reported.
        insert(&mut buffer, 0, "// one\n// two\n");
        client.request(LspRequest::Track(document(&buffer)));
        let saved = client.request(LspRequest::Saved {
            uri: URI.into(),
            written: written.clone(),
        });
        let [Action::Send(notification)] = saved.as_slice() else {
            panic!("{saved:?}")
        };
        assert_eq!(notification["params"]["text"], written.text());
        let (_, items) = diagnostics(client.receive(publish(
            Some(buffer.version()),
            json!([raw(1, 17, 20, "from the written text")]),
        )));
        // Line 1 of the current text is `// two`, too short for column 17;
        // the written text is the source.
        assert_eq!(
            items[0].earlier,
            Some((written.version(), at(1, 17)..at(1, 20)))
        );
    }

    #[test]
    fn definitions_accept_every_response_shape_and_drop_stale_replies() {
        let mut client = ready_client("utf-16", false);
        let mut buffer = Buffer::new("helper();\n".into());
        let request = |client: &mut Client, buffer: &Buffer, ticket| {
            let actions = client.request(LspRequest::Definition {
                document: document(buffer),
                request: ticket,
                position: at(0, 2),
            });
            let message = actions
                .iter()
                .find_map(|action| match action {
                    Action::Send(message) if message["method"] == "textDocument/definition" => {
                        Some(message.clone())
                    }
                    _ => None,
                })
                .expect("definition request");
            assert_eq!(
                message["params"]["position"],
                json!({"line":0,"character":2})
            );
            message["id"].clone()
        };
        let target = |line, character| {
            json!({"uri": "file:///work/util.rs",
                   "range": {"start": {"line": line, "character": character},
                             "end": {"line": line, "character": character + 1}}})
        };
        let location = |line, character| LspLocation {
            uri: "file:///work/util.rs".into(),
            line,
            character,
            utf16: true,
        };
        for (ticket, result, expected) in [
            (1, target(3, 7), vec![location(3, 7)]),
            (
                2,
                json!([target(1, 0), target(2, 4)]),
                vec![location(1, 0), location(2, 4)],
            ),
            (
                3,
                json!([{"targetUri": "file:///work/util.rs",
                        "targetRange": {"start": {"line": 0, "character": 0}, "end": {"line": 5, "character": 1}},
                        "targetSelectionRange": {"start": {"line": 1, "character": 7}, "end": {"line": 1, "character": 13}}}]),
                vec![location(1, 7)],
            ),
            (4, Value::Null, vec![]),
        ] {
            let id = request(&mut client, &buffer, ticket);
            let reply = client.receive(json!({"jsonrpc": "2.0", "id": id, "result": result}));
            let [
                Action::Event(LspMessage::Definition {
                    request,
                    uri,
                    version,
                    locations,
                }),
            ] = reply.as_slice()
            else {
                panic!("{reply:?}")
            };
            assert_eq!(
                (*request, uri.as_str(), *version),
                (ticket, URI, buffer.version())
            );
            assert_eq!(*locations, expected);
        }
        let id = request(&mut client, &buffer, 5);
        insert(&mut buffer, 0, "x");
        client.request(LspRequest::Track(document(&buffer)));
        assert!(
            client
                .receive(json!({"jsonrpc": "2.0", "id": id, "result": target(0, 0)}))
                .is_empty()
        );
        let id = request(&mut client, &buffer, 6);
        let failed = client.receive(json!({"jsonrpc": "2.0", "id": id,
            "error": {"code": -32603, "message": "no index"}}));
        let [Action::Event(LspMessage::Error { message })] = failed.as_slice() else {
            panic!("{failed:?}")
        };
        assert_eq!(message, "no index");
    }
}
