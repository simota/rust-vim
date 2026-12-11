use super::{Action, Client, Ready, cancel_request, rpc_request, workspace};
use lsp_types::{
    ApplyWorkspaceEditParams, CodeAction, CodeActionCapabilityResolveSupport,
    CodeActionClientCapabilities, CodeActionContext, CodeActionKindLiteralSupport,
    CodeActionLiteralSupport, CodeActionOrCommand, CodeActionParams, CodeActionProviderCapability,
    CodeActionResponse, CodeActionTriggerKind, Command, Diagnostic, ExecuteCommandParams, Range,
    ServerCapabilities, TextDocumentIdentifier,
};
use rv_core::{LspCodeAction, LspDocument, LspEditFollowup, LspMessage, Pos, Snapshot};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct State {
    supported: bool,
    resolve: bool,
    commands: HashSet<String>,
    pub(super) diagnostics: HashMap<String, (u64, Vec<Diagnostic>)>,
    query: Option<Query>,
    listed: Option<(Query, CodeActionResponse)>,
    selected: Option<Selected>,
    applying: Option<(u64, Value)>,
}

struct Query {
    id: u64,
    ticket: u64,
    uri: String,
    snapshot: Snapshot,
}

enum Selected {
    Resolve { id: u64, ticket: u64 },
    Command { ticket: u64, command: Command },
    Running { id: u64, ticket: u64 },
}

impl Selected {
    fn ticket(&self) -> u64 {
        match self {
            Self::Resolve { ticket, .. }
            | Self::Command { ticket, .. }
            | Self::Running { ticket, .. } => *ticket,
        }
    }
}

pub(super) fn capabilities() -> CodeActionClientCapabilities {
    CodeActionClientCapabilities {
        code_action_literal_support: Some(CodeActionLiteralSupport {
            code_action_kind: CodeActionKindLiteralSupport {
                value_set: ["", "quickfix", "refactor", "source"]
                    .map(String::from)
                    .into(),
            },
        }),
        is_preferred_support: Some(true),
        disabled_support: Some(true),
        data_support: Some(true),
        resolve_support: Some(CodeActionCapabilityResolveSupport {
            properties: ["edit".into(), "command".into()].into(),
        }),
        ..Default::default()
    }
}

impl State {
    pub(super) fn configure(&mut self, capabilities: &ServerCapabilities) {
        match &capabilities.code_action_provider {
            Some(CodeActionProviderCapability::Simple(supported)) => self.supported = *supported,
            Some(CodeActionProviderCapability::Options(options)) => {
                self.supported = true;
                self.resolve = options.resolve_provider == Some(true);
            }
            None => {}
        }
        self.commands = capabilities
            .execute_command_provider
            .iter()
            .flat_map(|provider| provider.commands.iter().cloned())
            .collect();
    }
}

impl Client {
    pub(super) fn request_code_actions(
        &mut self,
        ready: Ready,
        document: LspDocument,
        request: u64,
        range: std::ops::Range<Pos>,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        self.code_actions.listed = None;
        if let Some(query) = self.code_actions.query.take() {
            actions.push(cancel_request(query.id));
        }
        if !self.code_actions.supported {
            actions.push(list_result(
                request,
                Err("server does not support code actions".into()),
            ));
            return actions;
        }
        let (Ok(uri), Some(start), Some(end)) = (
            document.uri.parse(),
            ready.encoding.encode(&document.snapshot, range.start),
            ready.encoding.encode(&document.snapshot, range.end),
        ) else {
            actions.push(list_result(
                request,
                Err("invalid code action range".into()),
            ));
            return actions;
        };
        actions.extend(self.track(document.clone()));
        if self.documents.get(&document.uri).is_none_or(|current| {
            current.snapshot.version() != document.snapshot.version()
                || !current.snapshot.shares_text(&document.snapshot)
        }) {
            actions.push(list_result(
                request,
                Err("code action document changed".into()),
            ));
            return actions;
        }
        let diagnostics = self
            .code_actions
            .diagnostics
            .get(&document.uri)
            .filter(|(version, _)| *version == document.snapshot.version())
            .into_iter()
            .flat_map(|(_, diagnostics)| diagnostics)
            .filter(|diagnostic| diagnostic.range.start <= end && diagnostic.range.end >= start)
            .cloned()
            .collect();
        let id = self.next_id();
        self.code_actions.query = Some(Query {
            id,
            ticket: request,
            uri: document.uri,
            snapshot: document.snapshot,
        });
        actions.push(Action::Send(rpc_request(
            id,
            "textDocument/codeAction",
            CodeActionParams {
                text_document: TextDocumentIdentifier { uri },
                range: Range { start, end },
                context: CodeActionContext {
                    diagnostics,
                    only: None,
                    trigger_kind: Some(CodeActionTriggerKind::INVOKED),
                },
                work_done_progress_params: Default::default(),
                partial_result_params: Default::default(),
            },
        )));
        actions
    }

    pub(super) fn select_code_action(
        &mut self,
        request: u64,
        list: u64,
        index: usize,
    ) -> Vec<Action> {
        let super::Phase::Ready(ready) = self.phase else {
            return vec![finished(request, Some("LSP is not initialized".into()))];
        };
        let Some((query, choices)) = &self.code_actions.listed else {
            return vec![finished(
                request,
                Some("list code actions before selecting one".into()),
            )];
        };
        if query.ticket != list
            || self.documents.get(&query.uri).is_none_or(|current| {
                current.snapshot.version() != query.snapshot.version()
                    || !current.snapshot.shares_text(&query.snapshot)
            })
        {
            return vec![finished(request, Some("code action list is stale".into()))];
        }
        let Some(choice) = choices.get(index).cloned() else {
            return vec![finished(request, Some("invalid code action number".into()))];
        };
        let mut actions = Vec::new();
        if let Some(Selected::Resolve { id, .. } | Selected::Running { id, .. }) =
            self.code_actions.selected.take()
        {
            actions.push(cancel_request(id));
        }
        match choice {
            CodeActionOrCommand::Command(command) => {
                actions.push(self.prepare_code_action(ready, request, None, Some(command)));
            }
            CodeActionOrCommand::CodeAction(action) if action.disabled.is_some() => {
                actions.push(finished(
                    request,
                    action.disabled.map(|disabled| disabled.reason),
                ));
            }
            CodeActionOrCommand::CodeAction(action)
                if self.code_actions.resolve && needs_resolution(&action) =>
            {
                let id = self.next_id();
                self.code_actions.selected = Some(Selected::Resolve {
                    id,
                    ticket: request,
                });
                actions.push(Action::Send(rpc_request(id, "codeAction/resolve", action)));
            }
            CodeActionOrCommand::CodeAction(action) => {
                actions.push(self.prepare_code_action(ready, request, action.edit, action.command));
            }
        }
        actions
    }

    pub(super) fn receive_code_actions(
        &mut self,
        ready: Ready,
        id: u64,
        message: &Value,
    ) -> Option<Vec<Action>> {
        if let Some(query) = self.code_actions.query.take_if(|query| query.id == id) {
            let ticket = query.ticket;
            let result =
                response::<CodeActionResponse>(message, "code action request failed").map(|list| {
                    let actions = list.unwrap_or_default();
                    let summaries = actions.iter().map(summary).collect();
                    self.code_actions.listed = Some((query, actions));
                    summaries
                });
            return Some(vec![list_result(ticket, result)]);
        }
        let selected = self.code_actions.selected.take_if(|selected| matches!(
            selected, Selected::Resolve { id: expected, .. } | Selected::Running { id: expected, .. }
                if *expected == id
        ))?;
        Some(vec![match selected {
            Selected::Resolve { ticket, .. } => {
                match response::<CodeAction>(message, "code action resolve failed") {
                    Ok(Some(action)) if action.disabled.is_some() => {
                        finished(ticket, action.disabled.map(|disabled| disabled.reason))
                    }
                    Ok(Some(action)) => {
                        self.prepare_code_action(ready, ticket, action.edit, action.command)
                    }
                    Ok(None) => finished(
                        ticket,
                        Some("code action resolve returned no action".into()),
                    ),
                    Err(error) => finished(ticket, Some(error)),
                }
            }
            Selected::Running { ticket, .. } => finished(
                ticket,
                response::<Value>(message, "code action command failed").err(),
            ),
            Selected::Command { .. } => unreachable!("selected command was not sent"),
        }])
    }

    fn prepare_code_action(
        &mut self,
        ready: Ready,
        request: u64,
        edit: Option<lsp_types::WorkspaceEdit>,
        command: Option<Command>,
    ) -> Action {
        if edit.is_none() && command.is_none() {
            return finished(
                request,
                Some("code action returned no edit or command".into()),
            );
        }
        if command
            .as_ref()
            .is_some_and(|command| !self.code_actions.commands.contains(&command.command))
        {
            return finished(
                request,
                Some("server has not registered this code action command".into()),
            );
        }
        let result = workspace::workspace_edit(edit.unwrap_or_default(), ready.encoding);
        let mut followup = LspEditFollowup::None;
        if let Some(command) = command
            && result.is_ok()
        {
            self.code_actions.selected = Some(Selected::Command {
                ticket: request,
                command,
            });
            followup = LspEditFollowup::ExecuteCodeAction;
        }
        Action::Event(LspMessage::WorkspaceEdit {
            request,
            result,
            followup,
        })
    }

    pub(super) fn execute_code_action(&mut self, request: u64) -> Vec<Action> {
        let Some(Selected::Command { command, .. }) = self.code_actions.selected.take_if(
            |selected| matches!(selected, Selected::Command { ticket, .. } if *ticket == request),
        ) else {
            return vec![finished(
                request,
                Some("code action command is unavailable".into()),
            )];
        };
        let id = self.next_id();
        self.code_actions.selected = Some(Selected::Running {
            id,
            ticket: request,
        });
        vec![Action::Send(rpc_request(
            id,
            "workspace/executeCommand",
            ExecuteCommandParams {
                command: command.command,
                arguments: command.arguments.unwrap_or_default(),
                work_done_progress_params: Default::default(),
            },
        ))]
    }

    pub(super) fn cancel_code_action(&mut self, request: u64) -> Vec<Action> {
        if let Some(Selected::Resolve { id, .. } | Selected::Running { id, .. }) = self
            .code_actions
            .selected
            .take_if(|selected| selected.ticket() == request)
        {
            vec![cancel_request(id)]
        } else {
            Vec::new()
        }
    }

    pub(super) fn request_workspace_apply(&mut self, message: &Value) -> Vec<Action> {
        let id = message["id"].clone();
        let (
            super::Phase::Ready(ready),
            Some(Selected::Running {
                ticket: request, ..
            }),
        ) = (&self.phase, &self.code_actions.selected)
        else {
            return vec![apply_result(
                id,
                Some("no code action command is running".into()),
            )];
        };
        if self.code_actions.applying.is_some() {
            return vec![apply_result(
                id,
                Some("a workspace edit is already being applied".into()),
            )];
        }
        let request = *request;
        let result = ApplyWorkspaceEditParams::deserialize(&message["params"])
            .map_err(|_| "invalid LSP workspace edit request".into())
            .and_then(|params| workspace::workspace_edit(params.edit, ready.encoding));
        if let Err(error) = result {
            return vec![apply_result(id, Some(error))];
        }
        let ticket = self.next_id();
        self.code_actions.applying = Some((ticket, id));
        vec![Action::Event(LspMessage::WorkspaceEdit {
            request,
            result,
            followup: LspEditFollowup::Answer { ticket },
        })]
    }

    pub(super) fn answer_workspace_edit(
        &mut self,
        ticket: u64,
        error: Option<String>,
    ) -> Vec<Action> {
        self.code_actions
            .applying
            .take_if(|(current, _)| *current == ticket)
            .map(|(_, id)| apply_result(id, error))
            .into_iter()
            .collect()
    }
}

fn needs_resolution(action: &CodeAction) -> bool {
    match (&action.edit, &action.command) {
        (None, None) => true,
        (Some(_), Some(_)) => false,
        // Resolve the missing property of a partial action identified by server data.
        _ => action.data.is_some(),
    }
}

fn response<'a, T: Deserialize<'a>>(
    message: &'a Value,
    fallback: &str,
) -> Result<Option<T>, String> {
    if let Some(error) = message.get("error") {
        return Err(error["message"].as_str().unwrap_or(fallback).into());
    }
    let invalid = "invalid LSP code action response";
    Option::<T>::deserialize(message.get("result").ok_or(invalid)?).map_err(|_| invalid.into())
}

fn summary(action: &CodeActionOrCommand) -> LspCodeAction {
    match action {
        CodeActionOrCommand::Command(command) => LspCodeAction {
            title: command.title.clone(),
            kind: None,
            preferred: false,
            disabled: None,
        },
        CodeActionOrCommand::CodeAction(action) => LspCodeAction {
            title: action.title.clone(),
            kind: action.kind.as_ref().map(|kind| kind.as_str().into()),
            preferred: action.is_preferred == Some(true),
            disabled: action
                .disabled
                .as_ref()
                .map(|disabled| disabled.reason.clone()),
        },
    }
}

fn list_result(request: u64, result: Result<Vec<LspCodeAction>, String>) -> Action {
    Action::Event(LspMessage::CodeActions { request, result })
}

fn finished(request: u64, error: Option<String>) -> Action {
    Action::Event(LspMessage::CodeActionFinished { request, error })
}

fn apply_result(id: Value, error: Option<String>) -> Action {
    let mut result = json!({"applied": error.is_none()});
    if let Some(error) = error {
        result["failureReason"] = error.into();
    }
    Action::Send(json!({"jsonrpc":"2.0", "id":id, "result":result}))
}
