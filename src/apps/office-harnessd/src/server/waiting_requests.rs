// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::AgentStore;
use hierarchy_application::commands::send_directive::{
    DisplaySender, EntryRefusal, ListedEntry, ListedReason, SendDirectiveHandler, WaitingList,
};
use hierarchy_application::common::ports::{WaitCause, WakeStage};
use hierarchy_domain::{EntryId, ReportKind};
use kernel::{Actor, AgentId, Timestamp};
use serde_json::{Map, Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_call::recorded_and_published;
use super::event_hub::EventHub;

const WAITING_LIST: &str = "directive.waiting.list";
const WAITING_WITHDRAW: &str = "directive.waiting.withdraw";
const WAITING_EDIT: &str = "directive.waiting.edit";
const WAITING_REQUESTS: [&str; 3] = [WAITING_LIST, WAITING_WITHDRAW, WAITING_EDIT];

const AGENT_ID_FIELD: &str = "agent_id";
const ENTRY_ID_FIELD: &str = "entry_id";
const VERSION_FIELD: &str = "version";
const TEXT_FIELD: &str = "text";

/// A request that fails before it changes anything: the code and the text.
type Failure = (ErrorCode, String);

/// The fields that the withdraw and the edit name an entry by.
struct EntryRef {
    agent: AgentId,
    entry_id: EntryId,
    version: u32,
}

/// Runs the person's `directive.waiting.*` requests (0058/D10). The kinds are
/// not in the agent allowlist, so an agent that asks is refused and recorded
/// by the agent-call path. The use cases block, so each call runs on a
/// blocking thread; every change of the queue reaches the windows through the
/// `directive.waiting.changed` event of the list watch (0058/D9).
#[derive(Clone)]
pub struct WaitingGateway {
    handler: Arc<SendDirectiveHandler>,
    agents: Arc<dyn AgentStore>,
    events: EventHub,
}

impl WaitingGateway {
    #[must_use]
    pub fn new(
        handler: Arc<SendDirectiveHandler>,
        agents: Arc<dyn AgentStore>,
        events: EventHub,
    ) -> Self {
        Self {
            handler,
            agents,
            events,
        }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        WAITING_REQUESTS.contains(&kind)
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.run(&request))
            .await
            .unwrap_or_else(|error| {
                Response::failure(
                    id,
                    ErrorCode::Internal,
                    format!("the request task failed: {error}"),
                )
            })
    }

    fn run(&self, request: &Request) -> Response {
        let _actor = ActorScope::enter(Actor::User);
        let answered = match request.kind.as_str() {
            WAITING_LIST => self.list(request),
            WAITING_WITHDRAW => self.withdraw(request),
            _ => self.edit(request),
        };
        answered.unwrap_or_else(|(code, message)| Response::failure(request.id, code, message))
    }

    fn list(&self, request: &Request) -> Result<Response, Failure> {
        let agent = agent_of(request)?;
        self.ensure_agent_exists(agent)?;
        let list = self.read_list(agent).map_err(|cause| unreadable(&cause))?;
        Ok(Response::success(
            request.id,
            waiting_list_json(agent, &list),
        ))
    }

    fn withdraw(&self, request: &Request) -> Result<Response, Failure> {
        let entry = entry_of(request)?;
        self.ensure_agent_exists(entry.agent)?;
        let withdrawn = recorded_and_published(&self.events, || {
            self.handler
                .withdraw_by_person(entry.agent, entry.entry_id, entry.version)
        });
        let list = self.fresh_list(entry.agent);
        let answer = match withdrawn {
            Ok(()) => json!({ "withdrawn": true, "list": list }),
            Err(refusal) => json!({
                "withdrawn": false,
                "refusal": refusal.code(),
                "list": list,
            }),
        };
        Ok(Response::success(request.id, answer))
    }

    fn edit(&self, request: &Request) -> Result<Response, Failure> {
        let entry = entry_of(request)?;
        let text = text_field(request, TEXT_FIELD)?;
        self.ensure_agent_exists(entry.agent)?;
        let edited = recorded_and_published(&self.events, || {
            self.handler
                .edit_by_person(entry.agent, entry.entry_id, entry.version, text)
        });
        let list = self.fresh_list(entry.agent);
        let answer = match edited {
            Ok(version) => json!({ "edited": true, "version": version, "list": list }),
            Err(refusal) => json!({
                "edited": false,
                "refusal": refusal.code(),
                "rule": rule_of(&refusal),
                "list": list,
            }),
        };
        Ok(Response::success(request.id, answer))
    }

    /// `not_found` for an id that names no agent; a store that cannot say is
    /// the list that cannot be read.
    fn ensure_agent_exists(&self, agent: AgentId) -> Result<(), Failure> {
        match self.agents.find(agent) {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err((ErrorCode::NotFound, "no agent has this id".to_owned())),
            Err(error) => Err(unreadable(&error.to_string())),
        }
    }

    fn read_list(&self, agent: AgentId) -> Result<WaitingList, String> {
        self.handler
            .waiting_list(agent)
            .map_err(|error| error.to_string())
    }

    /// The list after an action, or null when it cannot be read: the action
    /// happened either way, so the answer stays true to it and the desktop
    /// reads the list again.
    fn fresh_list(&self, agent: AgentId) -> Value {
        self.read_list(agent)
            .map_or(Value::Null, |list| waiting_list_json(agent, &list))
    }
}

fn unreadable(cause: &str) -> Failure {
    (
        ErrorCode::Internal,
        format!("the waiting list could not be read: {cause}"),
    )
}

fn invalid(message: &str) -> Failure {
    (ErrorCode::Invalid, message.to_owned())
}

fn text_field<'a>(request: &'a Request, field: &str) -> Result<&'a str, Failure> {
    request
        .fields
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(&format!("{field} must be text")))
}

fn agent_of(request: &Request) -> Result<AgentId, Failure> {
    AgentId::from_uuid_text(text_field(request, AGENT_ID_FIELD)?)
        .ok_or_else(|| invalid("agent_id is not an agent id"))
}

fn entry_of(request: &Request) -> Result<EntryRef, Failure> {
    let agent = agent_of(request)?;
    let entry_id = EntryId::from_uuid_text(text_field(request, ENTRY_ID_FIELD)?)
        .ok_or_else(|| invalid("entry_id is not an entry id"))?;
    let version = request
        .fields
        .get(VERSION_FIELD)
        .and_then(Value::as_u64)
        .and_then(|version| u32::try_from(version).ok())
        .ok_or_else(|| invalid("version must be a whole number that fits 32 bits"))?;
    Ok(EntryRef {
        agent,
        entry_id,
        version,
    })
}

/// The rule that an `invalid` refusal names; no other refusal has one.
fn rule_of(refusal: &EntryRefusal) -> Option<&str> {
    match refusal {
        EntryRefusal::Invalid { rule } => Some(rule),
        _ => None,
    }
}

/// The list answer of contracts section 2.
fn waiting_list_json(agent: AgentId, list: &WaitingList) -> Value {
    json!({
        "agent_id": agent.to_string(),
        "entries": list.entries.iter().map(entry_json).collect::<Vec<_>>(),
    })
}

fn entry_json(entry: &ListedEntry) -> Value {
    json!({
        "entry_id": entry.entry_id.as_uuid_text(),
        "version": entry.version,
        "place": entry.place,
        "kind": entry.kind.word(),
        "report_kind": entry.report_kind.map(ReportKind::as_str),
        "quoted_at": entry.quoted_at.map(Timestamp::as_unix_millis),
        "task_id": entry.task.as_ref().map(|task| &task.id),
        "task_name": entry.task.as_ref().map(|task| &task.name),
        "sender": sender_json(&entry.sender),
        "accepted_at": entry.accepted_at.as_unix_millis(),
        "text": entry.text,
        "being_typed": entry.is_being_typed,
        "editable": entry.is_editable,
        "reason": reason_json(&entry.reason),
    })
}

fn sender_json(sender: &DisplaySender) -> Value {
    match sender {
        DisplaySender::Agent { id, name } => {
            json!({ "kind": "agent", "id": id.to_string(), "name": name })
        }
        DisplaySender::Schedule { id, name } => {
            json!({ "kind": "schedule", "id": id.as_uuid_text(), "name": name })
        }
        DisplaySender::Person => json!({ "kind": "person", "id": null, "name": "" }),
        DisplaySender::Office => json!({ "kind": "office", "id": null, "name": "" }),
    }
}

/// The word the wire carries for how far the wake of the receiver has come.
const fn wake_stage_word(stage: WakeStage) -> &'static str {
    match stage {
        WakeStage::GoingToSleep => "going_to_sleep",
        WakeStage::Waking => "waking",
        WakeStage::Checking => "checking",
    }
}

pub(crate) fn reason_json(reason: &ListedReason) -> Value {
    let mut fields = Map::new();
    match reason {
        ListedReason::BeingTyped => {
            fields.insert("code".to_owned(), json!("being_typed"));
        }
        ListedReason::Cause(cause) => {
            fields.insert("code".to_owned(), json!(cause.code()));
            match cause {
                WaitCause::NotRunning { status_word, .. } => {
                    fields.insert("status".to_owned(), json!(status_word));
                }
                WaitCause::BeingWoken(stage) => {
                    fields.insert("stage".to_owned(), json!(wake_stage_word(*stage)));
                }
                _ => {}
            }
        }
        ListedReason::Behind { count } => {
            fields.insert("code".to_owned(), json!("behind"));
            fields.insert("count".to_owned(), json!(count));
        }
    }
    Value::Object(fields)
}
