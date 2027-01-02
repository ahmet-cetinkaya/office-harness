// SPDX-License-Identifier: AGPL-3.0-or-later

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentGrant;
use agent_application::common::actor_scope::ActorScope;
use agent_domain::entities::FinishedReport;
use agent_presentation::CEO_GUIDE_PREFIX;
use axum::extract::ws::{Message, WebSocket};
use hierarchy_application::commands::send_directive::{
    DirectiveOutcome, SendDirectiveHandler, TaskRequest,
};
use hierarchy_application::commands::send_report::{Report, ReportDelivery};
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::{
    AgentAction, HierarchyError, Hold, ReportKind, ReportReceiver, Role, TeamId, TreeRow,
    check_descendant, is_descendant_of, lead_in_team, report_receiver,
};
use kernel::{Actor, AgentId, ProjectId, TextRedactor, Timestamp, visible_text};
use notification_domain::DocumentFormat;
use serde_json::{Value, json};
use tokio::sync::watch;
use tokio::task::spawn_blocking;
use wire::{CLOSE_UNAUTHORIZED, ErrorCode, Request, Response};

use super::agent_board::{answer_board_request, refuse};
use super::agent_confirmations::CONFIRMED_REQUESTS;
use super::agent_definitions::{
    answer_definition_request, answer_persona_request, refuse_persona_while_switch_off,
};
use super::agent_memory::{MEMORY_PREFIX, answer_memory_request};
use super::agent_schedules::{answer_schedule_request, is_agent_schedule_request};
use super::agent_sleep_wake::{answer_sleep_wake_request, is_sleep_wake_request};
use super::agent_structure::{SWITCH_OFF_REFUSAL, answer_structure_request, is_structure_request};
use super::agent_structure_changes::{LeadArrival, teams_without_lead};
use super::archive_guard::{ArchiveGuard, archived_reason, archived_refusal};
use super::connection::{CLOSE_GOING_AWAY, close_with, send_text};
use super::event_hub::EventHub;
use super::server_state::ServerState;
use crate::bridges::{
    EndOrder, EndReason, NOT_ONE_FILE, may_open_agent_folders, take_recorded_events,
};

/// The only request types an agent connection answers (0002, plan D3). Any
/// other type is refused, so no agent reaches `terminal.*`, `agent.delete`,
/// `team.*`, `hierarchy.*`, `server.*`, `settings.*`, `project.*`,
/// `template.*`, or the additions of an agent.
const ALLOWED_REQUESTS: [&str; 10] = [
    "agent.whoami",
    "agent.subtree",
    "agent.create",
    "agent.start",
    "agent.new_task",
    "agent.stop",
    "directive.send",
    REPORT_SEND,
    SECRET_AVAILABLE,
    SECRET_GET,
];

const SECRET_AVAILABLE: &str = "secret.available";
const SECRET_GET: &str = "secret.get";

/// The requests of this family that an agent may send go to the agent schedule
/// path (0035). Run now and any other type stay the person's: an agent that
/// sends one is told why, and the refusal is recorded (0025/FR-014, D15).
const SCHEDULE_PREFIX: &str = "schedule.";

/// The definition change goes to its own gateway path: the role, the
/// subtree, the switch, the secret-holder rule, the hold, and the limit decide
/// there (0037). It is not in `ALLOWED_REQUESTS`.
pub(super) const DEFINITION_UPDATE: &str = "agent.update";

/// The persona change takes the same gateway path as the definition change,
/// with its own answer (0068 D6). It is not in `ALLOWED_REQUESTS` either.
const PERSONA_SET: &str = "agent.persona.set";
/// The request that sets the keep-awake switch, and the key that carries it
/// in a definition or persona change (0088/FR-001).
const KEEP_AWAKE_SET: &str = "agent.keep_awake.set";
pub(super) const KEEP_AWAKE_FIELD: &str = "keep_awake";
pub(super) const KEEP_AWAKE_PERSON_ONLY: &str = "only the person changes the keep-awake switch";

/// The request that names a file by its path, and the field that holds it.
const ATTACHMENT_ADD: &str = "board.attachment.add";
const ATTACHMENT_PATH_FIELD: &str = "path";

/// The refusal of a folder that the office must not open for an agent. It is
/// fixed text and never holds the folder.
const FOLDER_NOT_LOCAL: &str = "an agent may name only a folder on a drive of this computer";

/// The board requests go to their own gateway path: the role, the hold, and
/// the limit of board changes decide there (0030).
const BOARD_PREFIX: &str = "board.";
const PERSON_ONLY_SCHEDULE_REQUEST: &str = "this schedule request is for the person only; an agent may read, save, switch, and delete schedules";

/// The reason of a request that only the person makes (0074/FR-008).
pub(super) const PERSON_ONLY: &str = "only the person does this";

/// The requests that FR-008 keeps to the person: settings, holds, the answer
/// to a confirmation item, every write of a secret, the CEO guide (0073), and
/// the system prompt and Expert mode of any agent (0079/FR-008).
const PERSON_ONLY_PREFIXES: [&str; 7] = [
    "settings.",
    "hold.",
    "needs_you.",
    "secret.",
    CEO_GUIDE_PREFIX,
    "agent.system_prompt.",
    "agent.expert_mode.",
];

/// What the connection of an agent says about a request it will not run.
pub(super) const NOT_ALLOWED: &str = "an agent may only create, start, stop, give new tasks to, send directives to, and read the state of its own descendants, send reports to its parent or the person, and read the secrets that the person granted to it";

/// The longest client text a refusal reason keeps: the type and a field key
/// travel into the log and the record, so the limit keeps one hostile frame
/// from flooding either.
pub(super) const MAX_REFUSAL_TEXT_CHARS: usize = 64;

/// A field a request must never carry: the server fixes the actor from the
/// authenticated credential, so a client naming an actor is smuggling an
/// identity past the proof (0002 contract, agent caller).
const FORBIDDEN_FIELDS: [&str; 2] = ["actor", "caller"];

/// The fields `directive.send` takes, and no others. A directive with a task
/// name or a task id is a task directive (0052/FR-001).
const DIRECTIVE_FIELDS: [&str; 4] = ["target_agent_id", "text", "task_name", "task_id"];

/// A parsed `directive.send`: a plain directive when it names no task.
#[derive(Debug, PartialEq, Eq)]
struct DirectiveRequest {
    target: AgentId,
    text: String,
    task: Option<TaskRequest>,
}

/// The fields `report.send` takes, and no others: none of them names an
/// agent, so a report can reach only the sender's parent or the person
/// (0015/FR-002).
const REPORT_SEND: &str = "report.send";
const REPORT_FIELDS: [&str; 5] = ["kind", "text", "for_person", CHOICES_FIELD, DOCUMENT_FIELD];
pub(super) const CHOICES_FIELD: &str = "choices";

/// The field that names the document of a request by its path (0107).
pub(super) const DOCUMENT_FIELD: &str = "document";

/// Why the gateway refused a frame, as the action record keeps it.
enum Refusal {
    /// The type is not one an agent may ask for.
    NotAllowed,
    /// The type is allowed but not served yet.
    NotYet,
    /// A type that only the person sends (0074/FR-008).
    PersonOnly,
    /// A schedule request that stays the person's: Run now, or a type the
    /// agent route does not answer (0025/FR-014 as modified by 0035).
    ScheduleRequest,
    /// The frame names an actor or caller, which the credential already is.
    SmuggledField(String),
    /// The keep-awake switch, which stays the person's for every role.
    KeepAwakePersonOnly,
}

/// Serves one authenticated agent connection: requests and answers, nothing
/// else. It has no events and no terminals. The connection ends when the
/// agent's session ends, so a revoked credential stops the connection and not
/// only new ones.
pub async fn serve_agent_connection(mut socket: WebSocket, state: ServerState, grant: AgentGrant) {
    let mut stopping = state.shutdown.clone();
    loop {
        tokio::select! {
            biased;
            () = server_stopping(&mut stopping) => return close_with(&mut socket, CLOSE_GOING_AWAY).await,
            incoming = socket.recv() => {
                let Some(Ok(Message::Text(text))) = incoming else {
                    return;
                };
                if !state.agent_authentication.is_live(&grant) {
                    return close_with(&mut socket, CLOSE_UNAUTHORIZED).await;
                }
                let answer = answer_request(&state, &grant, text.as_str()).await;
                if send_text(&mut socket, &answer.encode()).await.is_err() {
                    return;
                }
            }
        }
    }
}

async fn answer_request(state: &ServerState, grant: &AgentGrant, frame: &str) -> Response {
    let Some(request) = Request::decode(frame).map(|request| redacted(state, request)) else {
        return Response::failure(
            0,
            ErrorCode::Invalid,
            "the frame is not a request with an id and a type",
        );
    };
    if let Some(response) = refuse_archived_caller(state, grant, &request).await {
        return response;
    }
    if !may_open_agent_folders(&request.fields) {
        return refuse(state, grant.agent_id, &request, FOLDER_NOT_LOCAL.to_owned());
    }
    let refusal = if request.kind == KEEP_AWAKE_SET {
        Refusal::KeepAwakePersonOnly
    } else if ALLOWED_REQUESTS.contains(&request.kind.as_str()) {
        if let Some(field) = smuggled_field(&request.fields) {
            Refusal::SmuggledField(field)
        } else {
            match request.kind.as_str() {
                "agent.whoami" => return answer_whoami(state, grant, &request).await,
                "agent.subtree" => return answer_subtree(state, grant, &request).await,
                "directive.send" => return answer_directive(state, grant, &request).await,
                REPORT_SEND => return answer_report(state, grant, &request).await,
                SECRET_AVAILABLE => {
                    return state.secrets.agent_available(grant.agent_id, request).await;
                }
                SECRET_GET => return state.secrets.agent_get(grant.agent_id, request).await,
                "agent.create" | "agent.start" | "agent.new_task" | "agent.stop" => {
                    if let Some(refused) =
                        refuse_persona_while_switch_off(state, grant.agent_id, &request)
                    {
                        return refused;
                    }
                    return answer_office_request(state, grant, &request).await;
                }
                _ => Refusal::NotYet,
            }
        }
    } else if request.kind == DEFINITION_UPDATE {
        return answer_definition_request(state, grant, request).await;
    } else if is_sleep_wake_request(&request.kind) {
        return answer_sleep_wake_request(state, grant, request).await;
    } else if is_structure_request(&request.kind) {
        return answer_structure_request(state, grant, request).await;
    } else if request.kind == PERSONA_SET {
        return answer_persona_request(state, grant, request).await;
    } else if request.kind.starts_with(BOARD_PREFIX) {
        return answer_board_request(state, grant, request).await;
    } else if request.kind.starts_with(MEMORY_PREFIX) {
        return answer_memory_request(state, grant, request).await;
    } else if is_agent_schedule_request(&request.kind) {
        return answer_schedule_request(state, grant, request).await;
    } else if request.kind.starts_with(SCHEDULE_PREFIX) {
        Refusal::ScheduleRequest
    } else if PERSON_ONLY_PREFIXES
        .iter()
        .any(|prefix| request.kind.starts_with(prefix))
    {
        Refusal::PersonOnly
    } else {
        // `{:?}` quotes and escapes, so an embedded newline cannot fake a log
        // line of its own.
        state.log.refusal(&format!(
            "agent {} asked for {:?}, which an agent may not",
            grant.agent_id,
            truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
        ));
        Refusal::NotAllowed
    };
    // Every refusal reaches the action record too (FR-008, FR-009), with the
    // caller as the actor.
    let reason = refusal_reason(&refusal, &request.kind);
    if request.kind == REPORT_SEND {
        journal_report_refusal(state, grant.agent_id, &request.fields, &reason).await;
    } else {
        journal_refusal(state, grant.agent_id, &reason);
    }
    Response::failure(request.id, ErrorCode::Refused, reason)
}

/// Asks the archive guard on a blocking thread. A failed read is the text of
/// the failure, so the caller refuses and does not guess.
async fn ask_archive_guard(
    state: &ServerState,
    ask: impl FnOnce(&ArchiveGuard) -> Result<bool, String> + Send + 'static,
) -> Result<bool, String> {
    let guard = state.archive_guard.clone();
    spawn_blocking(move || ask(&guard))
        .await
        .map_err(|error| format!("the request task failed: {error}"))?
}

/// A request in the name of an archived agent, or of an agent that an archive
/// is stopping, is refused and recorded; a secret read answers as a secret
/// that was never granted (0044/FR-004, 0026/FR-007). The credential of an
/// archived agent ends with its session, so this guards the moment between
/// the confirm and the stop.
async fn refuse_archived_caller(
    state: &ServerState,
    grant: &AgentGrant,
    request: &Request,
) -> Option<Response> {
    let caller = grant.agent_id;
    match ask_archive_guard(state, move |guard| guard.is_archived(caller)).await {
        Ok(false) => None,
        Ok(true) => Some(answer_archived_caller(state, caller, request).await),
        Err(message) => {
            let message = truncated(&message, MAX_REFUSAL_TEXT_CHARS);
            journal_refusal(state, caller, &message);
            Some(Response::failure(request.id, ErrorCode::Internal, message))
        }
    }
}

async fn answer_archived_caller(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Response {
    state.log.refusal(&format!(
        "agent {caller} asked for {:?} while archived",
        truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
    ));
    if request.kind == SECRET_GET {
        return state
            .secrets
            .agent_get_archived(caller, request.clone())
            .await;
    }
    let reason = archived_reason(caller);
    if request.kind == REPORT_SEND {
        journal_report_refusal(state, caller, &request.fields, &reason).await;
    } else {
        journal_refusal(state, caller, &reason);
    }
    archived_refusal(request.id, caller)
}

/// Refuses an action on an archived agent that the caller could have taken at
/// its last place, with the reason that the agent is archived (0044/FR-004).
/// A target outside the caller's subtree gets the answer of 0002/FR-009 from
/// the rules that follow.
pub(super) async fn refuse_archived_target(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    target: AgentId,
) -> Option<Response> {
    match ask_archive_guard(state, move |guard| {
        guard.is_archived_in_subtree(caller, target)
    })
    .await
    {
        Ok(false) => None,
        Ok(true) => {
            journal_refusal(state, caller, &archived_reason(target));
            Some(archived_refusal(request.id, target))
        }
        Err(message) => {
            let message = truncated(&message, MAX_REFUSAL_TEXT_CHARS);
            journal_refusal(state, caller, &message);
            Some(Response::failure(request.id, ErrorCode::Internal, message))
        }
    }
}

/// Replaces a secret value in every text of the request before anything
/// stores it or passes it on: a directive, a report, a task, a startup
/// prompt, the name or objective of a new agent or temp (0026/FR-012). The
/// agent keeps what it knows; the office keeps the placeholder.
fn redacted(state: &ServerState, mut request: Request) -> Request {
    let raw_fields = raw_fields_of(&request.kind);
    for (field, value) in &mut request.fields {
        if raw_fields.contains(&field.as_str()) {
            continue;
        }
        redact_value(&*state.redactor, value);
    }
    request
}

/// The fields that keep their text here, because a later step replaces the
/// values. A path names a file on disk, which a placeholder in it would make
/// unreadable: the board path (0090/D13) and the document step (0107) clean
/// the name that they take from it. The limits of a choice hold for the text
/// as the agent wrote it, and the document step cleans what it keeps.
fn raw_fields_of(kind: &str) -> &'static [&'static str] {
    match kind {
        ATTACHMENT_ADD => &[ATTACHMENT_PATH_FIELD],
        REPORT_SEND => &[DOCUMENT_FIELD, CHOICES_FIELD],
        DEFINITION_UPDATE => &[DOCUMENT_FIELD],
        kind if CONFIRMED_REQUESTS.contains(&kind) => &[DOCUMENT_FIELD],
        _ => &[],
    }
}

fn redact_value(redactor: &dyn TextRedactor, value: &mut Value) {
    match value {
        Value::String(text) => *text = redactor.redact_text(text),
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| redact_value(redactor, item)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|field| redact_value(redactor, field)),
        _ => {}
    }
}

/// Journals a refusal and publishes the entry it wrote.
pub(super) fn journal_refusal(state: &ServerState, caller: AgentId, reason: &str) {
    recorded_and_published(&state.events, || {
        state.directive_journal.refused(caller, reason);
    });
}

/// Journals a refusal of `report.send` that the gateway made before the use
/// case saw the report: in the caller's record and, unless the report asked
/// for the person, in the parent's (0015/FR-009). A tree that cannot be read
/// leaves only the caller's entry, which is never lost.
async fn journal_report_refusal(
    state: &ServerState,
    caller: AgentId,
    fields: &serde_json::Map<String, Value>,
    reason: &str,
) {
    let is_for_person = fields.get("for_person") == Some(&Value::Bool(true));
    let tree = Arc::clone(&state.hierarchy_tree);
    let parent = spawn_blocking(move || tree.store_snapshot())
        .await
        .ok()
        .and_then(Result::ok)
        .and_then(|rows| match report_receiver(&rows, caller, is_for_person) {
            ReportReceiver::Parent(parent) => Some(parent),
            ReportReceiver::Person => None,
        });
    recorded_and_published(&state.events, || {
        state
            .directive_journal
            .refused_report(caller, parent, reason);
    });
}

/// Runs `work`, then publishes the `action.recorded` events it caused to
/// every client. The recorder keeps them per thread, so the publish must run
/// on the thread that recorded; the entries an earlier request on this
/// thread left behind are dropped first, and only the entries of `work` go
/// out, also those before a panic of it. A request forwarded to the
/// `AgentGateway` publishes its own, so it needs no wrap.
pub fn recorded_and_published<T>(events: &EventHub, work: impl FnOnce() -> T) -> T {
    drop(take_recorded_events());
    let outcome = panic::catch_unwind(AssertUnwindSafe(work));
    for event in take_recorded_events() {
        events.publish(&event);
    }
    outcome.unwrap_or_else(|fault| panic::resume_unwind(fault))
}

/// The reason that names a smuggled field, which the server does not take.
pub(super) fn smuggled_reason(field: &str) -> String {
    format!(
        "the request carries the field {:?}, which the server does not take",
        truncated(field, MAX_REFUSAL_TEXT_CHARS)
    )
}

/// The name of the first field the frame carries that the server fixes
/// itself, on any allowed type: the actor comes from the credential, never
/// from the client.
pub(super) fn smuggled_field(fields: &serde_json::Map<String, Value>) -> Option<String> {
    FORBIDDEN_FIELDS
        .iter()
        .find(|field| fields.contains_key(**field))
        .map(|field| (*field).to_owned())
}

/// The refusal's text: what the record keeps and the caller sees. A client
/// text in the reason (the type, a field key) is cut at the same 64
/// characters as the log line, so neither the log nor the record floods.
fn refusal_reason(refusal: &Refusal, kind: &str) -> String {
    match refusal {
        Refusal::NotAllowed => NOT_ALLOWED.to_owned(),
        Refusal::PersonOnly => PERSON_ONLY.to_owned(),
        Refusal::ScheduleRequest => PERSON_ONLY_SCHEDULE_REQUEST.to_owned(),
        Refusal::KeepAwakePersonOnly => KEEP_AWAKE_PERSON_ONLY.to_owned(),
        Refusal::NotYet => format!(
            "{} is not available to agents yet",
            truncated(kind, MAX_REFUSAL_TEXT_CHARS)
        ),
        Refusal::SmuggledField(field) => smuggled_reason(field),
    }
}

/// Answers `agent.subtree` (0014): the state of the caller's descendants.
/// The read takes no field, so it can point nowhere but at the caller's own
/// subtree (FR-002); a field is `invalid` and recorded (FR-005). It passes no
/// hold and no rate limit (FR-004), and an answered read writes no record
/// entry and publishes no event (FR-005).
async fn answer_subtree(state: &ServerState, grant: &AgentGrant, request: &Request) -> Response {
    let caller = grant.agent_id;
    if let Some(key) = request.fields.keys().next() {
        let message = format!(
            "agent.subtree does not take the field {:?}",
            truncated(key, MAX_REFUSAL_TEXT_CHARS)
        );
        journal_refusal(state, caller, &message);
        return Response::failure(request.id, ErrorCode::Invalid, message);
    }
    let gateway = state.agents.clone();
    let holds = Arc::clone(&state.hold_service);
    let read = spawn_blocking(move || {
        let view = holds.list();
        let holds: Vec<Hold> = view.office.into_iter().chain(view.agents).collect();
        gateway.subtree_status(caller, &holds)
    })
    .await;
    let message = match read {
        Ok(Ok(entries)) => return Response::success(request.id, entries),
        Ok(Err(message)) => truncated(&message, MAX_REFUSAL_TEXT_CHARS),
        Err(error) => format!("the request task failed: {error}"),
    };
    journal_refusal(state, caller, &message);
    Response::failure(request.id, ErrorCode::Internal, message)
}

/// Runs `directive.send` from the caller's actor: the parse failures answer
/// `invalid` and journal the refusal; the use case's own refusals answer as
/// the hierarchy mapped them and it journals the attempt itself.
async fn answer_directive(state: &ServerState, grant: &AgentGrant, request: &Request) -> Response {
    let directive = match parse_directive(&request.fields) {
        Ok(parsed) => parsed,
        Err(message) => {
            journal_refusal(state, grant.agent_id, &message);
            return Response::failure(request.id, ErrorCode::Invalid, message);
        }
    };
    let sender = grant.agent_id;
    if let Some(response) = refuse_archived_target(state, sender, request, directive.target).await {
        return response;
    }
    let handler = Arc::clone(&state.send_directive);
    let events = state.events.clone();
    let sent = spawn_blocking(move || {
        // Everything downstream, the journal included, reads the actor from
        // this scope, so the record names the calling agent (FR-011).
        let _actor = ActorScope::enter(Actor::Agent(sender));
        recorded_and_published(&events, || {
            send_directive(&handler, sender, &directive)
                .map_err(|error| (error.to_string(), wire_code(&error)))
        })
    })
    .await;
    match sent {
        Ok(outcome) => match outcome {
            Ok(answer) => Response::success(request.id, answer),
            Err((message, code)) => Response::failure(request.id, code, message),
        },
        // The blocking task died before the use case could journal; the
        // gateway journals what it knows.
        Err(error) => {
            let message = format!("the request task failed: {error}");
            journal_refusal(state, sender, &message);
            Response::failure(request.id, ErrorCode::Internal, message)
        }
    }
}

/// Sends a plain directive or a task directive and answers its delivery
/// (0012/FR-004); a task directive's answer adds the task id (0052/FR-001).
fn send_directive(
    handler: &SendDirectiveHandler,
    sender: AgentId,
    directive: &DirectiveRequest,
) -> Result<Value, HierarchyApplicationError> {
    let Some(task) = &directive.task else {
        return handler
            .handle(sender, directive.target, &directive.text)
            .map(delivery_json);
    };
    let answer = handler.handle_task(sender, directive.target, &directive.text, task)?;
    let mut answer_json = delivery_json(answer.outcome);
    answer_json["task_id"] = Value::String(answer.task_id);
    Ok(answer_json)
}

/// The `wake` field of the answer for an entry that waits for the wake of an
/// asleep receiver (0059/FR-001).
const WAKE_ANSWER: &str = "asleep_being_woken";

/// The answer of an accepted directive (0012/FR-004): `submitted`, `waiting`
/// with the place in the target's queue counted from 1, or `unsubmitted`.
fn delivery_json(outcome: DirectiveOutcome) -> Value {
    match outcome {
        DirectiveOutcome::Submitted => json!({"delivery": "submitted"}),
        DirectiveOutcome::Waiting { position } => {
            json!({"delivery": "waiting", "position": position})
        }
        DirectiveOutcome::Unsubmitted | DirectiveOutcome::Interrupted => {
            json!({"delivery": "unsubmitted"})
        }
        DirectiveOutcome::WaitingForWake { position } => {
            json!({"delivery": "waiting", "position": position, "wake": WAKE_ANSWER})
        }
    }
}

/// The answer to a `done` report of an agent that kept nothing in the memory
/// (0119/FR-005).
const MEMORY_REMINDER: &str = "You kept nothing in the memory since your last done report. \
     Add what you learned with memory.add, if it helps the next agent.";

/// Runs `report.send` from the caller's actor (0015): the parse failures
/// answer `invalid` and journal the refusal; the use case journals its own
/// refusals and every accepted report.
async fn answer_report(state: &ServerState, grant: &AgentGrant, request: &Request) -> Response {
    let sender = grant.agent_id;
    let report = match parse_report(sender, &request.fields) {
        Ok(report) => report,
        Err(message) => {
            journal_report_refusal(state, sender, &request.fields, &message).await;
            return Response::failure(request.id, ErrorCode::Invalid, message);
        }
    };
    let handler = Arc::clone(&state.send_report);
    let events = state.events.clone();
    let accepted = (report.sender, report.kind, report.text.clone());
    let running = state.clone();
    let sent = spawn_blocking(move || {
        // The record holds this report too once it is accepted.
        let is_reminded =
            report.kind == ReportKind::Done && is_memory_reminder_due(&running, sender);
        let _actor = ActorScope::enter(Actor::Agent(sender));
        recorded_and_published(&events, || {
            handler
                .handle(&report)
                .map_err(|error| (error.to_string(), wire_code(&error)))
        })
        .map(|delivery| (delivery, is_reminded))
    })
    .await;
    match sent {
        Ok(Ok((delivery, is_reminded))) => {
            end_review_after_done(state, &accepted).await;
            end_temp_after_done(state, &accepted);
            let mut answer = report_answer(delivery);
            if is_reminded {
                answer["message"] = json!(MEMORY_REMINDER);
            }
            Response::success(request.id, answer)
        }
        Ok(Err((message, code))) => Response::failure(request.id, code, message),
        Err(error) => {
            let message = format!("the request task failed: {error}");
            journal_refusal(state, sender, &message);
            Response::failure(request.id, ErrorCode::Internal, message)
        }
    }
}

/// A failure costs only the reminder, never the report.
fn is_memory_reminder_due(state: &ServerState, sender: AgentId) -> bool {
    state
        .memory
        .reminder
        .is_due(sender)
        .unwrap_or_else(|error| {
            state.log.error(&format!(
                "the memory reminder cannot be worked out: {error}"
            ));
            false
        })
}

/// An accepted `done` report ends the review of its sender (0101/FR-009),
/// before the answer, so that the next write of the agent is active at once.
async fn end_review_after_done(
    state: &ServerState,
    (sender, kind, _): &(AgentId, ReportKind, String),
) {
    if *kind != ReportKind::Done {
        return;
    }
    let reviews = Arc::clone(&state.memory.reviews);
    let sender = *sender;
    if let Err(error) = spawn_blocking(move || reviews.reported(sender)).await {
        state
            .log
            .error(&format!("the end of a memory review failed: {error}"));
    }
}

/// D9: an accepted `done` report ends its sender when it is a temp. The end
/// runs on its own task, so the answer to the report does not wait for the
/// stop of the CLI that is waiting for it.
fn end_temp_after_done(state: &ServerState, accepted: &(AgentId, ReportKind, String)) {
    let (sender, kind, text) = accepted;
    if *kind != ReportKind::Done {
        return;
    }
    let ender = state.temps.ender().clone();
    let order = EndOrder {
        agent_id: *sender,
        reason: EndReason::Done {
            report: FinishedReport {
                kind: kind.as_str().to_owned(),
                text: visible_text(text),
            },
        },
        actor: Actor::Office,
        seen: None,
    };
    // A sender that is not a temp is never claimed, so the end is a no-op.
    drop(spawn_blocking(move || ender.end(&order)));
}

/// The answer of an accepted report (0015 contract, `report.send` result):
/// the receiver, and for a report to a parent the 0012 outcome and whether it
/// replaced a waiting `info` report (0015/FR-010).
fn report_answer(delivery: ReportDelivery) -> Value {
    match delivery {
        ReportDelivery::NeedsYou(document) => {
            let mut answer = json!({"receiver": "person", "delivery": "needs_you"});
            if let Some(document) = document {
                answer["document"] = told_document(&document.name, document.copied_at);
            }
            answer
        }
        ReportDelivery::Parent(sent) => {
            let mut answer = delivery_json(sent.outcome);
            answer["receiver"] = json!("parent");
            if sent.has_replaced {
                answer["replaced"] = json!(true);
            }
            answer
        }
    }
}

/// What the agent hears of the copy that the office kept of its document.
pub(super) fn told_document(name: &str, copied_at: Timestamp) -> Value {
    json!({"name": name, "copied_at": copied_at.as_unix_millis()})
}

/// Reads `{kind, text, for_person?, choices?, document?}` and nothing else: a field the type does
/// not take, such as one that names an agent, or a field of the wrong shape,
/// is `invalid` (0015/FR-002, the closed allowlist of the contract).
fn parse_report(
    sender: AgentId,
    fields: &serde_json::Map<String, Value>,
) -> Result<Report, String> {
    for key in fields.keys() {
        if !REPORT_FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "report.send does not take the field {:?}",
                truncated(key, MAX_REFUSAL_TEXT_CHARS)
            ));
        }
    }
    let kind = fields
        .get("kind")
        .and_then(Value::as_str)
        .ok_or("kind is not one of done, question, blocked, info")?;
    let kind = ReportKind::from_wire(kind).map_err(|error| error.to_string())?;
    let text = fields
        .get("text")
        .and_then(Value::as_str)
        .ok_or("text is not a text")?
        .to_owned();
    let for_person = match fields.get("for_person") {
        None => false,
        Some(Value::Bool(for_person)) => *for_person,
        Some(_) => return Err("for_person is not true or false".to_owned()),
    };
    Ok(Report {
        sender,
        kind,
        text,
        for_person,
        choices: read_choices(fields)?,
        document: read_document_path(fields)?,
    })
}

/// The choices of a report; their rules are the use case's (0107/FR-007). No
/// reason holds the text of one, which may hold a secret value.
fn read_choices(fields: &serde_json::Map<String, Value>) -> Result<Vec<String>, String> {
    let Some(value) = fields.get(CHOICES_FIELD) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|choices| {
            choices
                .iter()
                .map(|choice| choice.as_str().map(str::to_owned))
                .collect()
        })
        .ok_or_else(|| HierarchyError::ReportChoices.to_string())
}

/// The path of the one document that a request names, checked by its ending
/// alone (0107/FR-001). The reason holds no part of the path.
///
/// # Errors
/// `NOT_ONE_FILE` for any other value.
pub(super) fn read_document_path(
    fields: &serde_json::Map<String, Value>,
) -> Result<Option<String>, String> {
    let Some(value) = fields.get(DOCUMENT_FIELD) else {
        return Ok(None);
    };
    value
        .as_str()
        .filter(|path| DocumentFormat::of_file_name(path).is_some())
        .map(|path| Some(path.to_owned()))
        .ok_or_else(|| NOT_ONE_FILE.to_owned())
}

/// Reads `{target_agent_id, text, task_name?, task_id?}` and nothing else: a
/// field the type does not take, or a field of the wrong shape, is `invalid`
/// (the closed allowlist of the 0002 contract). The task fields' own rules
/// are the use case's (0052/FR-001).
fn parse_directive(fields: &serde_json::Map<String, Value>) -> Result<DirectiveRequest, String> {
    for key in fields.keys() {
        if !DIRECTIVE_FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "directive.send does not take the field {:?}",
                truncated(key, MAX_REFUSAL_TEXT_CHARS)
            ));
        }
    }
    let target = fields
        .get("target_agent_id")
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
        .ok_or("target_agent_id is not an agent id")?;
    let text = fields
        .get("text")
        .and_then(Value::as_str)
        .ok_or("text is not a text")?
        .to_owned();
    let name = optional_text(fields, "task_name")?;
    let task_id = optional_text(fields, "task_id")?;
    let task = (name.is_some() || task_id.is_some()).then_some(TaskRequest { name, task_id });
    Ok(DirectiveRequest { target, text, task })
}

/// A field that may be missing, and is a text when present.
fn optional_text(
    fields: &serde_json::Map<String, Value>,
    key: &str,
) -> Result<Option<String>, String> {
    match fields.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{key} is not a text")),
    }
}

/// Answers "who am I" for the caller (0068/FR-008): the request takes no
/// target, so it can only ever answer about the connection's own agent.
async fn answer_whoami(state: &ServerState, grant: &AgentGrant, request: &Request) -> Response {
    let briefing = state.briefing.clone();
    let caller = grant.agent_id;
    let answered = spawn_blocking(move || briefing.who_am_i(caller)).await;
    match answered {
        Ok(Ok(who)) => Response::success(request.id, json!(who)),
        Ok(Err(error)) => {
            let message = truncated(&error.to_string(), MAX_REFUSAL_TEXT_CHARS);
            journal_refusal(state, caller, &message);
            Response::failure(request.id, ErrorCode::Internal, message)
        }
        Err(error) => {
            let message = format!("the request task failed: {error}");
            journal_refusal(state, caller, &message);
            Response::failure(request.id, ErrorCode::Internal, message)
        }
    }
}

/// Whether the target sits in the caller's subtree, the fields that the
/// request keeps or why it is refused, and the tree that both were read from.
type GatedFields = (
    bool,
    Result<serde_json::Map<String, Value>, (ErrorCode, String)>,
    Vec<TreeRow>,
);

/// Reads the tree once and judges the target and the fields of an office
/// request against it.
///
/// # Errors
/// The failure, journaled, of a tree that could not be read.
async fn gated_fields(
    state: &ServerState,
    request: &Request,
    caller: AgentId,
    target: AgentId,
) -> Result<GatedFields, Response> {
    // The gates run on a fresh snapshot, on the blocking pool, before the
    // gateway sees the request: an agent that names a stranger (as a target
    // or as the parent of its create) reaches no use case at all (FR-008,
    // FR-009), and a create's role must be one the caller's own place allows
    // (A4). The caller itself is always inside its own subtree, placed or
    // not — a member may create before it is placed, and the role rules then
    // refuse what its place cannot pass. Past the self refusal above, a
    // target equal to the caller is a create parent.
    let tree_query = Arc::clone(&state.hierarchy_tree);
    let kind = request.kind.clone();
    let fields_in = request.fields.clone();
    let inside = spawn_blocking(move || {
        tree_query.store_snapshot().map(|rows| {
            let target_ok = target == caller || check_descendant(&rows, caller, target).is_ok();
            let fields = allowed_fields_of(&kind, &fields_in, caller, &rows);
            (target_ok, fields, rows)
        })
    })
    .await;
    match inside {
        Ok(Ok((target_ok, fields, rows))) => Ok((
            target_ok,
            fields.map_err(|(code, message)| (code, truncated(&message, MAX_REFUSAL_TEXT_CHARS))),
            rows,
        )),
        Ok(Err(error)) => {
            let message = truncated(&error.to_string(), MAX_REFUSAL_TEXT_CHARS);
            journal_refusal(state, caller, &message);
            Err(Response::failure(request.id, wire_code(&error), message))
        }
        Err(error) => {
            let message = format!("the request task failed: {error}");
            journal_refusal(state, caller, &message);
            Err(Response::failure(request.id, ErrorCode::Internal, message))
        }
    }
}

/// Runs an office request (`agent.create`, `agent.start`, `agent.new_task`,
/// `agent.stop`) from the caller's actor (0002, FR-008). Before anything
/// runs, the request's own target must sit in the caller's subtree, checked
/// on a fresh tree snapshot; the answer is the `AgentGateway`'s own, so the
/// request behaves like the user had sent it (PB-1), under the caller's
/// actor. `agent.delete` never reaches here: it is outside the allowlist.
async fn answer_office_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: &Request,
) -> Response {
    let caller = grant.agent_id;
    // The field allowlist runs before anything else: a frame the type does
    // not take is refused as `invalid` before any rule reads its fields
    // (the same shape as `parse_directive`).
    if let Err(message) = refuse_extra_fields(&request.kind, &request.fields) {
        let message = truncated(&message, MAX_REFUSAL_TEXT_CHARS);
        journal_refusal(state, caller, &message);
        return Response::failure(request.id, ErrorCode::Invalid, message);
    }
    let target = match target_of(request, caller) {
        Ok(target) => target,
        Err(message) => {
            let message = truncated(&message, MAX_REFUSAL_TEXT_CHARS);
            journal_refusal(state, caller, &message);
            return Response::failure(request.id, ErrorCode::Invalid, message);
        }
    };
    // An agent does not start, task, or stop itself over agent-call: the
    // contract keeps start, new_task, and stop to descendants only (FR-008).
    // Only `agent.create` may name the caller — as the default parent of the
    // child — so the self case cannot reach the tree check below.
    if request.kind != "agent.create" && target == caller {
        let reason = "an agent does not act on itself".to_owned();
        state.log.refusal(&format!(
            "agent {caller} asked for {:?} on itself",
            truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
        ));
        journal_refusal(state, caller, &reason);
        return Response::failure(request.id, ErrorCode::Refused, reason);
    }
    if let Some(response) = refuse_archived_target(state, caller, request, target).await {
        return response;
    }
    let (descendant_ok, fields, rows) = match gated_fields(state, request, caller, target).await {
        Ok(gated) => gated,
        Err(response) => return response,
    };
    if !descendant_ok {
        return refuse_outside_subtree(state, caller, request);
    }
    let fields = match fields {
        Ok(fields) => fields,
        Err((code, message)) => {
            journal_refusal(state, caller, &message);
            return Response::failure(request.id, code, message);
        }
    };
    if names_a_team(&fields) && !state.structure_agent_settings.agents_change_structure() {
        return refuse(state, caller, request, SWITCH_OFF_REFUSAL.to_owned());
    }
    // The hold check reads the parent that the create really takes.
    let target = parent_in_role(&fields).unwrap_or(target);
    let fields = match with_temp_choice(state, caller, request, fields).await {
        Ok(fields) => fields,
        Err(response) => return response,
    };
    let arrival = match reserve_lead_arrival(state, caller, request, &fields, &rows).await {
        Ok(arrival) => arrival,
        Err(response) => return response,
    };
    // The hold and the rate limits come last, after every 0002 rule, on the
    // same snapshot the rules read (spec A10).
    if let Err(response) = guard_office_request(state, caller, request, target, rows.clone()).await
    {
        if let Some(arrival) = arrival {
            arrival.cancel(state);
        }
        return response;
    }
    let response = forward_office_request(state, caller, request, fields).await;
    if let Some(arrival) = arrival {
        arrival.settle(state, caller, &rows, &response);
    }
    response
}

/// The slot of the structure limit that a create takes when its lead takes
/// over members; `None` for every other request.
///
/// # Errors
/// The answer to give: refused, or the teams could not be read.
async fn reserve_lead_arrival(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    fields: &serde_json::Map<String, Value>,
    rows: &[TreeRow],
) -> Result<Option<LeadArrival>, Response> {
    let Some(team) = team_of_new_lead(fields).filter(|team| {
        rows.iter()
            .any(|row| row.team_id == Some(*team) && row.role == Some(Role::Member))
    }) else {
        return Ok(None);
    };
    let team_name = match teams_without_lead(state).await {
        Ok(mut teams) => teams.remove(&team),
        Err(error) => {
            journal_refusal(state, caller, &error);
            return Err(Response::failure(request.id, ErrorCode::Internal, error));
        }
    };
    match team_name {
        Some(name) => LeadArrival::reserve(state, caller, request, name, rows)
            .await
            .map(Some),
        None => Ok(None),
    }
}

/// The team that the checked `role` of a create makes a lead for.
fn team_of_new_lead(fields: &serde_json::Map<String, Value>) -> Option<TeamId> {
    let role = fields.get("role")?;
    if role.get("kind")?.as_str()? != Role::Lead.as_str() {
        return None;
    }
    TeamId::from_uuid_text(role.get("team_id")?.as_str()?)
}

/// Runs the checked request through the agent gateway as the caller.
async fn forward_office_request(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    fields: serde_json::Map<String, Value>,
) -> Response {
    let forwarded = Request {
        id: request.id,
        kind: request.kind.clone(),
        fields,
    };
    let gateway = state.agents.clone();
    let actor = caller;
    let answered = spawn_blocking(move || {
        // The gateway's handlers journal and record under the actor this
        // scope names, so the record keeps the calling agent (FR-011).
        let _scope = ActorScope::enter(Actor::Agent(actor));
        gateway.run(&forwarded)
    })
    .await;
    match answered {
        Ok(response) => {
            // A refused create is a refusal like a refused directive, so it
            // reaches the record with the caller as the actor (FR-009). The
            // other office types record their own failures (a Stop or
            // NewTask entry carries the failure text); the create use case
            // keeps the record for its successes only, so the gateway
            // writes the refused ones.
            if request.kind == "agent.create"
                && let Response::Failure { message, .. } = &response
            {
                journal_refusal(state, caller, message);
            }
            response
        }
        Err(error) => {
            let message = format!("the request task failed: {error}");
            journal_refusal(state, caller, &message);
            Response::failure(request.id, ErrorCode::Internal, message)
        }
    }
}

/// The temp choice of an agent-made create (0020 D4): a caller that is a temp
/// always creates a temp, `own_worktree` belongs to a temp only, and a temp
/// gets its own worktree unless the caller says no or its folder lies in no
/// repository. Other requests pass unchanged.
///
/// # Errors
/// The refusal, journaled, of an `own_worktree` that is not a temp's.
async fn with_temp_choice(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    fields: serde_json::Map<String, Value>,
) -> Result<serde_json::Map<String, Value>, Response> {
    if request.kind != "agent.create" {
        return Ok(fields);
    }
    let temps = state.temps.clone();
    let gateway = state.agents.clone();
    let tree = Arc::clone(&state.hierarchy_tree);
    let chosen = spawn_blocking(move || {
        let caller_is_temp = temps.is_temp(caller);
        choose_temp(&gateway, &tree, caller_is_temp, fields)
    })
    .await
    .map_err(|error| format!("the request task failed: {error}"))
    .and_then(|chosen| chosen);
    chosen.map_err(|message| {
        let message = truncated(&message, MAX_REFUSAL_TEXT_CHARS);
        journal_refusal(state, caller, &message);
        Response::failure(request.id, ErrorCode::Invalid, message)
    })
}

fn choose_temp(
    gateway: &crate::server::AgentGateway,
    tree: &TreeQuery,
    caller_is_temp: bool,
    mut fields: serde_json::Map<String, Value>,
) -> Result<serde_json::Map<String, Value>, String> {
    let asks_temp = fields.get("temp") == Some(&Value::Bool(true));
    if !caller_is_temp && !asks_temp {
        if fields.contains_key("own_worktree") {
            return Err(OWN_WORKTREE_ONLY_FOR_TEMP.to_owned());
        }
        return Ok(fields);
    }
    fields.insert("temp".to_owned(), Value::Bool(true));
    let own_worktree = match fields.remove("own_worktree") {
        None => true,
        Some(Value::Bool(choice)) => choice,
        Some(_) => return Err("own_worktree is not true or false".to_owned()),
    };
    if own_worktree && let Some(info) = worktree_info(gateway, tree, &fields) {
        fields.insert("own_worktree".to_owned(), Value::Bool(true));
        fields.insert("base".to_owned(), info.base);
        fields.insert("branch_name".to_owned(), info.branch_name);
    }
    Ok(fields)
}

/// What `agent.worktree_info` answers for the folder of a create that lies
/// in a repository.
struct RepositoryInfo {
    base: Value,
    branch_name: Value,
}

/// Asks the worktree service for the folder of the create. `None` when the
/// folder lies in no repository or the service cannot say: the create then
/// makes no worktree, and any error of its own fields shows in its answer.
fn worktree_info(
    gateway: &crate::server::AgentGateway,
    tree: &TreeQuery,
    create: &serde_json::Map<String, Value>,
) -> Option<RepositoryInfo> {
    let mut fields = serde_json::Map::new();
    for (from, to) in [
        ("working_folder", "folder"),
        ("project_id", "project_id"),
        ("name", "name"),
    ] {
        if let Some(value) = create.get(from) {
            fields.insert(to.to_owned(), value.clone());
        }
    }
    if fields.get("project_id").is_none_or(Value::is_null)
        && let Some(project_id) = project_of_new_member(tree, create)
    {
        fields.insert(
            "project_id".to_owned(),
            Value::String(project_id.to_string()),
        );
    }
    let answer = gateway.run(&Request {
        id: 0,
        kind: "agent.worktree_info".to_owned(),
        fields,
    });
    let Response::Success { result, .. } = answer else {
        return None;
    };
    (result.get("in_repository") == Some(&Value::Bool(true))).then(|| RepositoryInfo {
        base: result.get("base").cloned().unwrap_or(Value::Null),
        branch_name: result.get("branch_name").cloned().unwrap_or(Value::Null),
    })
}

/// The project that the create gives a member of a lead's team, whose folder
/// a create without a folder means (0001 A6). The guide of a lead names
/// neither of them for a temp.
fn project_of_new_member(
    tree: &TreeQuery,
    create: &serde_json::Map<String, Value>,
) -> Option<ProjectId> {
    let lead = parent_in_role(create)?;
    tree.fetch()
        .ok()?
        .teams
        .iter()
        .find(|branch| {
            branch
                .lead
                .as_ref()
                .is_some_and(|agent| agent.agent_id == lead)
        })?
        .team
        .project_id()
}

/// Answers, logs, and journals a request whose target lies outside the
/// caller's subtree (FR-008).
pub(super) fn refuse_outside_subtree(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Response {
    let reason = format!(
        "the agent is not a descendant of {}",
        truncated(&caller.to_string(), MAX_REFUSAL_TEXT_CHARS)
    );
    state.log.refusal(&format!(
        "agent {caller} asked for {:?} outside its subtree",
        truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
    ));
    journal_refusal(state, caller, &reason);
    Response::failure(request.id, ErrorCode::Refused, reason)
}

/// Asks the hold service whether an office request may run: a create counts
/// toward the create limit with its parent as the hold target, the other
/// kinds toward the lifecycle limit with the named agent as the target. The
/// refusal is journaled with the caller as actor, the kind, and the target
/// (FR-010); the answer carries the reason alone.
pub(super) async fn guard_office_request(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    target: AgentId,
    rows: Vec<TreeRow>,
) -> Result<(), Response> {
    let action = if request.kind == "agent.create" {
        AgentAction::Create
    } else {
        AgentAction::Lifecycle
    };
    let holds = Arc::clone(&state.hold_service);
    let guarded = spawn_blocking(move || holds.guard(caller, action, Some(target), &rows)).await;
    let refusal = match guarded {
        Ok(Ok(())) => return Ok(()),
        Ok(Err(refusal)) => refusal,
        Err(error) => {
            let message = format!("the request task failed: {error}");
            journal_refusal(state, caller, &message);
            return Err(Response::failure(request.id, ErrorCode::Internal, message));
        }
    };
    journal_refusal(
        state,
        caller,
        &format!(
            "{} on {target}: {}",
            truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS),
            refusal.reason
        ),
    );
    Err(Response::failure(
        request.id,
        ErrorCode::Refused,
        refusal.reason,
    ))
}

/// The agent the request acts on: the named `agent_id`, or, for a create,
/// the parent the new agent would sit under — the requested one, else the
/// caller. That parent must sit in the caller's subtree, the same rule the
/// other types apply to their target (FR-008); a create with no parent and
/// no parent-naming role passes the caller itself, so an unplaced lead's
/// create still reaches the role rules with the caller's own place.
pub(super) fn target_of(request: &Request, caller: AgentId) -> Result<AgentId, String> {
    if request.kind == "agent.create" {
        let requested = request
            .fields
            .get("role")
            .and_then(|role| role.get("parent_agent_id"))
            .and_then(Value::as_str);
        return Ok(match requested {
            Some(text) => {
                AgentId::from_uuid_text(text).ok_or("role.parent_agent_id is not an agent id")?
            }
            None => caller,
        });
    }
    let text = request
        .fields
        .get("agent_id")
        .and_then(Value::as_str)
        .ok_or("agent_id is required")?;
    AgentId::from_uuid_text(text).ok_or_else(|| "agent_id is not an agent id".to_owned())
}

/// The fields each office type takes, and no others: a field the type does
/// not take is refused, not dropped — the same closed allowlist as
/// `directive.send` (a silently trimmed `include_descendants`
/// answered success while stopping the target alone). A create also takes
/// the `role` object, which `allowed_fields_of` validates and replaces, so
/// the allowlist is `CREATE_FIELDS` plus that one key.
///
/// # Errors
/// The name of the first field the type does not take.
fn refuse_extra_fields(kind: &str, fields: &serde_json::Map<String, Value>) -> Result<(), String> {
    for key in fields.keys() {
        let taken = if kind == "agent.create" {
            CREATE_FIELDS.contains(&key.as_str()) || key == "role"
        } else {
            key == "agent_id"
        };
        if !taken {
            return Err(format!(
                "{kind} does not take the field {:?}",
                truncated(key, MAX_REFUSAL_TEXT_CHARS)
            ));
        }
    }
    Ok(())
}

/// The fields an office request keeps for the gateway: a create keeps the
/// fields the agent protocol takes, with the client's own `role` after the
/// caller's place has allowed it against the tree rows (A4, FR-009); the
/// other types keep only `agent_id`. The frame's keys are already the type's
/// own (`refuse_extra_fields` ran first), so nothing is dropped here.
///
/// # Errors
/// The create refused its role: the code is `invalid` for a role the wire
/// cannot read, `refused` for one the caller's place does not allow.
fn allowed_fields_of(
    kind: &str,
    fields_in: &serde_json::Map<String, Value>,
    caller: AgentId,
    rows: &[TreeRow],
) -> Result<serde_json::Map<String, Value>, (ErrorCode, String)> {
    let mut fields = serde_json::Map::new();
    if kind == "agent.create" {
        for key in CREATE_FIELDS {
            if let Some(value) = fields_in.get(key) {
                fields.insert((*key).to_owned(), value.clone());
            }
        }
        // The client's role crosses, but only a role the caller's place
        // allows (A4): a CEO raises a lead, whose team the caller names,
        // a lead raises members under itself or under its own descendant
        // leads, a member and an unplaced agent raise nothing, and no agent
        // creates a CEO. A create without a role keeps the plain create's
        // meaning on this connection: a member under the caller itself.
        let (role_kind, parent, team) = match fields_in.get("role") {
            None | Some(Value::Null) => (Role::Member.as_str(), Some(caller), None),
            Some(role) => role_of(role).map_err(|message| (ErrorCode::Invalid, message))?,
        };
        let (parent, team) = validated_place(role_kind, parent, team, caller, rows)?;
        let mut role = serde_json::Map::new();
        role.insert("kind".to_owned(), Value::String(role_kind.to_owned()));
        if let Some(parent) = parent {
            role.insert(
                "parent_agent_id".to_owned(),
                Value::String(parent.to_string()),
            );
        }
        if let Some(team) = team {
            role.insert("team_id".to_owned(), Value::String(team.as_uuid_text()));
        }
        fields.insert("role".to_owned(), Value::Object(role));
    } else if let Some(agent_id) = fields_in.get("agent_id") {
        fields.insert("agent_id".to_owned(), agent_id.clone());
    }
    Ok(fields)
}

/// Whether the checked `role` of a create places the agent by a team: a lead,
/// or a member of a team without one. Each changes the structure of the office
/// (0098), unlike a member under a lead.
fn names_a_team(fields: &serde_json::Map<String, Value>) -> bool {
    fields
        .get("role")
        .is_some_and(|role| role.get("team_id").is_some())
}

/// The parent that the checked `role` of a create names.
fn parent_in_role(fields: &serde_json::Map<String, Value>) -> Option<AgentId> {
    fields
        .get("role")
        .and_then(|role| role.get("parent_agent_id"))
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
}

/// The fields the `role` object takes, and no others: a key outside this
/// list is `invalid` before any place rule reads the role (the same closed
/// allowlist the frame itself passes).
const ROLE_FIELDS: [&str; 3] = ["kind", "parent_agent_id", "team_id"];

/// Reads the client's `role` object as the triple the place rules decide on:
/// the kind in its wire form, the parent it names, and the team it names, if
/// any. A role that is not an object, a kind that is not one of the three
/// roles, or a field the role does not take, names the field at fault.
fn role_of(role: &Value) -> Result<(&str, Option<AgentId>, Option<TeamId>), String> {
    let Value::Object(role) = role else {
        return Err("role must be an object".to_owned());
    };
    for key in role.keys() {
        if !ROLE_FIELDS.contains(&key.as_str()) {
            return Err(format!(
                "role does not take the field {:?}",
                truncated(key, MAX_REFUSAL_TEXT_CHARS)
            ));
        }
    }
    let kind = role
        .get("kind")
        .and_then(Value::as_str)
        .ok_or("role.kind is required")?;
    let kind = Role::from_wire(kind)
        .map(Role::as_str)
        .ok_or_else(|| format!("role.kind is not a role of the company: {kind}"))?;
    let parent = role
        .get("parent_agent_id")
        .and_then(Value::as_str)
        .map(|text| AgentId::from_uuid_text(text).ok_or("role.parent_agent_id is not an agent id"))
        .transpose()?;
    let team = role
        .get("team_id")
        .and_then(Value::as_str)
        .map(|text| TeamId::from_uuid_text(text).ok_or("role.team_id is not a team id"))
        .transpose()?;
    Ok((kind, parent, team))
}

/// The child roles an agent caller may ask for, from its own place in the
/// tree (A4): a CEO raises a lead, whose team the caller names (the team is
/// the lead's place; the parent comes from the tree), and a lead raises a
/// member under itself. A member may also land under one of the caller's
/// descendant leads, so a CEO can fill a team it can see; the tree rules
/// still check the place the child takes. A member or an unplaced agent
/// raises nothing, and no agent creates a CEO.
///
/// # Errors
/// `refused` with the roles the caller's place allows, so the agent knows
/// what it may ask for instead (FR-009); `invalid` for a place a lead child
/// cannot take.
fn validated_place(
    kind: &str,
    parent: Option<AgentId>,
    team: Option<TeamId>,
    caller: AgentId,
    rows: &[TreeRow],
) -> Result<(Option<AgentId>, Option<TeamId>), (ErrorCode, String)> {
    if kind == Role::Ceo.as_str() {
        return Err((ErrorCode::Refused, CEO_REFUSAL.to_owned()));
    }
    let caller_role = rows
        .iter()
        .find(|row| row.agent_id == caller)
        .and_then(|row| row.role);
    let Some(allowed) = caller_role.map(Role::allowed_child_roles) else {
        return Err((ErrorCode::Refused, UNPLACED_REFUSAL.to_owned()));
    };
    if kind == Role::Lead.as_str() {
        child_role_allowed(kind, allowed)?;
        if parent.is_some() {
            return Err((
                ErrorCode::Invalid,
                "role.parent_agent_id must stay unset for a lead".to_owned(),
            ));
        }
        // The team is the lead's place (0002 contract: a lead REQUIRES a
        // team_id). Without one the lead would be placed outside every
        // team, hidden from the tree, so the gateway refuses instead of
        // answering success for a lead the office cannot show.
        let team = team.ok_or((
            ErrorCode::Invalid,
            "role.team_id is required for a lead; the team is the lead's place".to_owned(),
        ))?;
        return Ok((None, Some(team)));
    }
    // A CEO may name the team in place of the parent (0098). The lead of the
    // team is then the parent, so its holds apply; a team without a lead is
    // the CEO's own to fill.
    if let Some(team) = team
        && parent.is_none()
        && caller_role == Some(Role::Ceo)
    {
        let Some(lead) = lead_in_team(rows, team) else {
            return Ok((None, Some(team)));
        };
        if !is_descendant_of(rows, lead, caller) {
            return Err((ErrorCode::Refused, PARENT_OUTSIDE_REFUSAL.to_owned()));
        }
        return Ok((Some(lead), None));
    }
    // A member's team is its lead's team (A6), so the caller names no team
    // for it; a named team would read as a place the lead does not give.
    if team.is_some() {
        return Err((
            ErrorCode::Invalid,
            "role.team_id must stay unset for a member; the member takes its lead's team"
                .to_owned(),
        ));
    }
    // The member lands under the caller, or under a lead of the caller's
    // own subtree when one is named (FR-008): under anything else the tree
    // rules would refuse, so the gateway refuses first with its reason.
    let parent = parent.unwrap_or(caller);
    if parent == caller {
        child_role_allowed(kind, allowed)?;
        return Ok((Some(parent), None));
    }
    let parent_is_lead = rows
        .iter()
        .any(|row| row.agent_id == parent && row.role == Some(Role::Lead));
    if !is_descendant_of(rows, parent, caller) {
        return Err((ErrorCode::Refused, PARENT_OUTSIDE_REFUSAL.to_owned()));
    }
    if !parent_is_lead {
        return Err((ErrorCode::Refused, PARENT_NOT_LEAD_REFUSAL.to_owned()));
    }
    Ok((Some(parent), None))
}

/// Why an own worktree of a create that makes no temp is refused (0010 A7,
/// 0020 D4).
const OWN_WORKTREE_ONLY_FOR_TEMP: &str = "own_worktree is only for a temp";

/// Why an agent's create without a role of its own is refused: an unplaced
/// agent (a role of `None`) can pass no place to a child (A4).
const UNPLACED_REFUSAL: &str =
    "an agent without a place in the company may not create agents; ask the user for a place first";

/// Why a CEO role is never an agent's to give: the office has one CEO, and
/// only the user creates it (A4, A5).
const CEO_REFUSAL: &str = "no agent may create a ceo; only the user creates the company's ceo";

/// Why a member's create is refused whatever it asks for: a member has no
/// child agents in the office (A4, A3).
const MEMBER_REFUSAL: &str = "a member may not create agents; its place allows no child roles";

/// Why a member parent outside the caller's subtree is refused: an agent
/// raises children only within its own descendants (FR-008).
const PARENT_OUTSIDE_REFUSAL: &str =
    "the parent of the new agent is not a descendant of the caller";

/// Why a named parent that is not a lead is refused: a member sits only
/// under a lead (A6), and under the caller the role rules say it anyway.
const PARENT_NOT_LEAD_REFUSAL: &str =
    "the parent of the new member is not a lead; a member sits under a lead";

/// Whether the caller's place allows the child role at all: a place with no
/// child roles (a member) refuses with its own reason, one with child roles
/// that do not include the kind refuses with the list (A4, FR-009).
///
/// # Errors
/// Always `refused`, with the reason the caller's place gives.
fn child_role_allowed(kind: &str, allowed: &[Role]) -> Result<(), (ErrorCode, String)> {
    if allowed.iter().any(|role| role.as_str() == kind) {
        return Ok(());
    }
    Err((
        ErrorCode::Refused,
        if allowed.is_empty() {
            MEMBER_REFUSAL.to_owned()
        } else {
            allowed_roles_refusal(allowed)
        },
    ))
}

/// The roles an agent's place allows, as the refusal names them (the same
/// form the tree rules refuse with, FR-003).
fn allowed_roles_refusal(allowed: &[Role]) -> String {
    let allowed = allowed
        .iter()
        .map(|role| role.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!("the caller's place allows only these child roles: {allowed}")
}

/// The fields of `agent.create` an agent caller may set. `role` joins the
/// frame beside them and is validated against the caller's place (A4);
/// `additions` is refused outright, named by the gate like any other field
/// the type does not take.
const CREATE_FIELDS: [&str; 8] = [
    "name",
    "command",
    "working_folder",
    "project_id",
    "temp",
    "objective",
    "own_worktree",
    "persona",
];

/// The wire code of a directive failure: a rule between the agents is a
/// refusal (the contract names not-a-descendant and not-running `refused`),
/// a rule about the text is `invalid`, and the writer's own failure is the
/// conflict it carries.
fn wire_code(error: &HierarchyApplicationError) -> ErrorCode {
    match error {
        // A hold or a rate limit refused the action (0007).
        HierarchyApplicationError::Invalid(
            HierarchyError::NotADescendant { .. }
            | HierarchyError::NotRunning { .. }
            | HierarchyError::Asleep { .. }
            | HierarchyError::AsleepCannotContinue { .. },
        )
        | HierarchyApplicationError::Refused(_)
        | HierarchyApplicationError::NotArchived(_) => ErrorCode::Refused,
        // The id is taken by a task with another name (0052/FR-001).
        HierarchyApplicationError::Invalid(HierarchyError::TaskIdNamesAnotherTask { .. })
        | HierarchyApplicationError::ConflictInput(_)
        | HierarchyApplicationError::Conflict(_) => ErrorCode::Conflict,
        HierarchyApplicationError::Invalid(_) | HierarchyApplicationError::InvalidInput(_) => {
            ErrorCode::Invalid
        }
        // The `*Input` variants carry an agent-module message, so they keep
        // the code of their kind — only the prefix is bare.
        HierarchyApplicationError::NotFoundInput(_) | HierarchyApplicationError::NotFound(_) => {
            ErrorCode::NotFound
        }
        HierarchyApplicationError::Storage(_) => ErrorCode::Internal,
    }
}

/// Cuts `text` at `max` characters and adds one ellipsis when cut. The count
/// is characters, so a cut never splits a character in half.
pub(super) fn truncated(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(max).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
#[path = "agent_call.tests.rs"]
mod tests;

async fn server_stopping(shutdown: &mut watch::Receiver<bool>) {
    // A dropped sender also means the server is going away.
    let _ = shutdown.wait_for(|stopping| *stopping).await;
}
