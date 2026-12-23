// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use secret_application::{
    GrantSummary, SecretService, SecretServiceError, SecretSummary, StoreState,
};
use secret_domain::{Custody, SecretName, SecretValue};
use serde_json::{Map, Value, json};
use wire::{ErrorCode, Request, Response};

use crate::agent_requests::not_a_field;
use crate::errors::code_of;
use crate::outcome::{ChangeEvent, Handled, JournalEntry};

pub const USER_REQUESTS: [&str; 6] = [
    "secret.list",
    "secret.set",
    "secret.delete",
    "secret.grant",
    "secret.revoke",
    "secret.reset",
];

/// Texts for the agents changed while the secret did not (0096/FR-002), so
/// the clients read again.
const TEXTS_CHANGED_CAUSE: &str = "store";

/// Why a request fails, and whether it changed texts before that.
struct Failure {
    code: ErrorCode,
    message: String,
    has_changed_texts: bool,
}

impl Failure {
    /// The refusal goes into the record and to the clients only when texts
    /// changed: any other failed request changed nothing. `attempt` names the
    /// request and its secret in the record.
    fn into_handled(self, id: u32, attempt: &str) -> Handled {
        let response = Response::failure(id, self.code, self.message.clone());
        if !self.has_changed_texts {
            return Handled::answer(response);
        }
        Handled {
            response,
            entry: Some(JournalEntry::Change {
                target: None,
                text: format!("{attempt} failed: {}", self.message),
                failed: true,
            }),
            event: Some(ChangeEvent {
                cause: TEXTS_CHANGED_CAUSE,
                name: None,
                agent_id: None,
            }),
        }
    }
}

impl From<(ErrorCode, String)> for Failure {
    fn from((code, message): (ErrorCode, String)) -> Self {
        Self {
            code,
            message,
            has_changed_texts: false,
        }
    }
}

/// Answers one user request. It reads the fields it takes and refuses any
/// other (`<field> is not a field of <request>`); the value is moved out of
/// the request so that the request holds no second copy.
pub fn answer_user_request(service: &SecretService, mut request: Request) -> Handled {
    if let Some(message) = not_a_field(&request, fields_of(&request.kind)) {
        return Handled::answer(Response::failure(request.id, ErrorCode::Invalid, message));
    }
    let id = request.id;
    let attempt = attempt_of(&request);
    match run(service, &mut request) {
        Ok(handled) => handled,
        Err(failure) => failure.into_handled(id, &attempt),
    }
}

/// The request and its secret in the words of the record, such as
/// `delete API_KEY`.
fn attempt_of(request: &Request) -> String {
    let action = match request.kind.as_str() {
        "secret.set" => "save",
        "secret.delete" => "delete",
        "secret.reset" => "reset",
        other => other,
    };
    match name_field(&request.fields) {
        Ok(name) => format!("{action} {name}"),
        Err(_) => action.to_owned(),
    }
}

fn fields_of(kind: &str) -> &'static [&'static str] {
    match kind {
        "secret.set" => &["name", "value"],
        "secret.delete" => &["name"],
        "secret.grant" | "secret.revoke" => &["name", "agent_id"],
        "secret.reset" => &["confirm_count"],
        _ => &[],
    }
}

fn run(service: &SecretService, request: &mut Request) -> Result<Handled, Failure> {
    let id = request.id;
    match request.kind.as_str() {
        "secret.list" => list(service, id),
        "secret.set" => set(service, request),
        "secret.delete" => delete(service, request),
        "secret.grant" => grant(service, request),
        "secret.revoke" => revoke(service, request),
        _ => reset(service, request),
    }
}

fn failure(error: &SecretServiceError) -> Failure {
    Failure {
        code: code_of(error),
        message: error.to_string(),
        has_changed_texts: matches!(error, SecretServiceError::OnlyTextsChanged { .. }),
    }
}

fn list(service: &SecretService, id: u32) -> Result<Handled, Failure> {
    let (state, secrets) = service.list().map_err(|error| failure(&error))?;
    let result = json!({
        "store": store_json(state),
        "secrets": secrets.iter().map(secret_json).collect::<Vec<_>>(),
    });
    Ok(Handled::answer(Response::success(id, result)))
}

fn set(service: &SecretService, request: &mut Request) -> Result<Handled, Failure> {
    let name = name_field(&request.fields)?;
    let value = match request.fields.remove("value") {
        Some(Value::String(text)) => {
            SecretValue::parse(text).map_err(|error| (ErrorCode::Invalid, error.to_string()))?
        }
        _ => return Err((ErrorCode::Invalid, "value is not a text".to_owned()).into()),
    };
    let saved = service
        .save(name.clone(), &value)
        .map_err(|error| failure(&error))?;
    let summary = saved.outcome;
    let (cause, text) = if summary.version.number() == 1 {
        ("saved", format!("saved {name} v1"))
    } else {
        (
            "replaced",
            format!("replaced {name} v{}", summary.version.number()),
        )
    };
    Ok(changed(
        request.id,
        json!({"secret": secret_json(&summary)}),
        ChangeEvent {
            cause,
            name: Some(name.to_string()),
            agent_id: None,
        },
        None,
        with_texts(&text, saved.changed_texts),
    ))
}

/// The text of a record entry with the number of texts for the agents that
/// the change rewrote (0096/FR-002).
fn with_texts(text: &str, changed_texts: usize) -> String {
    format!("{text}, {changed_texts} texts changed")
}

fn delete(service: &SecretService, request: &Request) -> Result<Handled, Failure> {
    let name = name_field(&request.fields)?;
    let deleted = service.delete(&name).map_err(|error| failure(&error))?;
    Ok(changed(
        request.id,
        json!({}),
        ChangeEvent {
            cause: "deleted",
            name: Some(name.to_string()),
            agent_id: None,
        },
        None,
        with_texts(&format!("deleted {name}"), deleted.changed_texts),
    ))
}

fn grant(service: &SecretService, request: &Request) -> Result<Handled, Failure> {
    let (name, agent) = name_and_agent(&request.fields)?;
    let summary = service
        .grant(&name, &agent)
        .map_err(|error| failure(&error))?;
    Ok(changed(
        request.id,
        json!({"secret": secret_json(&summary)}),
        grant_event("granted", &name, agent),
        Some(agent),
        format!("granted {name}"),
    ))
}

fn revoke(service: &SecretService, request: &Request) -> Result<Handled, Failure> {
    let (name, agent) = name_and_agent(&request.fields)?;
    let summary = service
        .revoke(&name, &agent)
        .map_err(|error| failure(&error))?;
    Ok(changed(
        request.id,
        json!({"secret": secret_json(&summary)}),
        grant_event("revoked", &name, agent),
        Some(agent),
        format!("revoked {name}"),
    ))
}

fn reset(service: &SecretService, request: &Request) -> Result<Handled, Failure> {
    let confirmed = request
        .fields
        .get("confirm_count")
        .and_then(Value::as_u64)
        .and_then(|count| usize::try_from(count).ok())
        .ok_or((
            ErrorCode::Invalid,
            "confirm_count is not a whole number".to_owned(),
        ))?;
    let reset = match service.reset(confirmed) {
        Ok(reset) => reset,
        Err(SecretServiceError::ConfirmCountDiffers { current }) => {
            return Err((
                ErrorCode::Conflict,
                format!("the store holds {current} secrets, not {confirmed}"),
            )
                .into());
        }
        Err(error) => return Err(failure(&error)),
    };
    let outcome = reset.outcome;
    let removed = outcome.removed;
    let event = ChangeEvent {
        cause: "reset",
        name: None,
        agent_id: None,
    };
    let Some(key_left) = outcome.key_left else {
        // The reset counts. A note, when the custody mark stayed, is in the
        // answer and in the record.
        let (result, text) = match outcome.note {
            Some(note) => (
                json!({"removed": removed, "note": note}),
                format!("reset {removed} secrets; {note}"),
            ),
            None => (
                json!({"removed": removed}),
                format!("reset {removed} secrets"),
            ),
        };
        let text = with_texts(&text, reset.changed_texts);
        return Ok(changed(request.id, result, event, None, text));
    };
    // The secrets are gone, so the clients refresh and the record keeps the
    // reset; the answer is a failure because the reset is not clean.
    let message = key_left_message(removed, &key_left);
    Ok(Handled {
        response: Response::failure(request.id, ErrorCode::Internal, message.clone()),
        entry: Some(JournalEntry::Change {
            target: None,
            text: with_texts(&message, reset.changed_texts),
            failed: false,
        }),
        event: Some(event),
    })
}

/// The answer to a reset that removed the secrets but not the store key.
fn key_left_message(removed: usize, key_left: &str) -> String {
    format!("reset {removed} secrets, but the store key could not be removed: {key_left}")
}

fn changed(
    id: u32,
    result: Value,
    event: ChangeEvent,
    target: Option<AgentId>,
    text: String,
) -> Handled {
    Handled {
        response: Response::success(id, result),
        entry: Some(JournalEntry::Change {
            target,
            text,
            failed: false,
        }),
        event: Some(event),
    }
}

fn grant_event(cause: &'static str, name: &SecretName, agent: AgentId) -> ChangeEvent {
    ChangeEvent {
        cause,
        name: Some(name.to_string()),
        agent_id: Some(agent),
    }
}

fn name_field(fields: &Map<String, Value>) -> Result<SecretName, Failure> {
    let text = fields
        .get("name")
        .and_then(Value::as_str)
        .ok_or((ErrorCode::Invalid, "name is not a text".to_owned()))?;
    SecretName::parse(text).map_err(|error| (ErrorCode::Invalid, error.to_string()).into())
}

fn name_and_agent(fields: &Map<String, Value>) -> Result<(SecretName, AgentId), Failure> {
    let name = name_field(fields)?;
    let agent = fields
        .get("agent_id")
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
        .ok_or((ErrorCode::Invalid, "agent_id is not an agent id".to_owned()))?;
    Ok((name, agent))
}

fn store_json(state: StoreState) -> Value {
    match state {
        StoreState::Empty => json!({"state": "empty"}),
        StoreState::Ready(custody) => json!({"state": "ready", "custody": custody_text(custody)}),
        StoreState::Locked(custody, reason) => json!({
            "state": "locked",
            "custody": custody_text(custody),
            "locked_reason": reason.to_string(),
        }),
    }
}

fn custody_text(custody: Custody) -> &'static str {
    custody.as_str()
}

fn secret_json(secret: &SecretSummary) -> Value {
    json!({
        "name": secret.name.as_str(),
        "version": secret.version.number(),
        "created_at": secret.created_at.as_unix_millis(),
        "updated_at": secret.updated_at.as_unix_millis(),
        "unreadable": secret.unreadable,
        "grants": secret.grants.iter().map(grant_json).collect::<Vec<_>>(),
    })
}

fn grant_json(grant: &GrantSummary) -> Value {
    json!({
        "agent_id": grant.agent_id.to_string(),
        "last_read_version": grant.last_read_version.map(secret_domain::SecretVersion::number),
        "last_read_at": grant.last_read_at.map(kernel::Timestamp::as_unix_millis),
    })
}
