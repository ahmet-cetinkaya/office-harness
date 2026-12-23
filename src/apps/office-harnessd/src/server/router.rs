// SPDX-License-Identifier: AGPL-3.0-or-later

use std::net::SocketAddr;
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{ConnectInfo, Path, Request, State};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use kernel::AgentId;
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use wire::{HEALTH_PATH, MAX_FRAME_BYTES, MAX_HOOK_REPORT_BYTES, PROTOCOL_VERSION, WS_PATH};

use super::agent_call::journal_refusal;
use super::archive_guard::archived_reason;
use super::connection::serve_connection;
use super::hook_requests::{PROMPT_EVENT, is_main_prompt};
use super::server_state::ServerState;
use super::upgrade_check::check_upgrade;

/// The route of a status-hook report; the session id is the path parameter.
const HOOK_ROUTE: &str = "/v1/hook/{session}";

/// How long the answer to a prompt report waits for the name of the session,
/// so that the CLI goes on within the 2 seconds of 0024/FR-006.
const TITLE_READ_LIMIT: Duration = Duration::from_secs(1);

const BEARER_PREFIX: &str = "Bearer ";

/// The routes, behind the peer check. The router must be served with
/// `into_make_service_with_connect_info::<SocketAddr>()`.
pub(super) fn build_router(state: ServerState) -> Router {
    Router::new()
        .route(HEALTH_PATH, get(health))
        .route(WS_PATH, get(upgrade))
        .route(HOOK_ROUTE, post(hook_report))
        .layer(middleware::from_fn(require_loopback_peer))
        .with_state(state)
}

/// FR-008: a peer that is not on the loopback interface gets a bare refusal.
async fn require_loopback_peer(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    if peer.ip().is_loopback() {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

/// Reveals no office data.
async fn health() -> Json<Value> {
    Json(json!({"ok": true, "protocol": PROTOCOL_VERSION}))
}

async fn upgrade(
    State(state): State<ServerState>,
    headers: HeaderMap,
    websocket: WebSocketUpgrade,
) -> Response {
    if let Err(refusal) = check_upgrade(&headers, state.port) {
        state
            .log
            .refusal(&format!("upgrade refused: {}", refusal.reason()));
        return StatusCode::FORBIDDEN.into_response();
    }
    websocket
        .max_message_size(MAX_FRAME_BYTES)
        .max_frame_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| serve_connection(socket, state))
}

/// A status-hook report of a `claude` session (0024). The answer is an empty
/// `200` for a report taken and one empty `404` for every refusal, so the
/// CLI reads no decision from it and a caller cannot tell a wrong secret from
/// an unknown or ended session (FR-005, FR-008). Only the answer to a prompt
/// report can hold one thing, the new name of its session (0102/FR-007).
async fn hook_report(
    State(state): State<ServerState>,
    Path(session): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let Some(taken) = take_hook_report(&state, &session, &headers, body).await else {
        // The line names no session, secret, or body.
        state.log.refusal("a status hook report was refused");
        return StatusCode::NOT_FOUND.into_response();
    };
    if !taken.is_main_prompt {
        return StatusCode::OK.into_response();
    }
    match new_session_name(&state, taken.agent_id, &session).await {
        Some(name) => Json(session_title_answer(&name)).into_response(),
        None => StatusCode::OK.into_response(),
    }
}

/// A report that passed every check.
struct TakenReport {
    agent_id: AgentId,
    is_main_prompt: bool,
}

/// The name that waits for this prompt report. A database that is busy gives
/// none, and the name waits for the next one.
async fn new_session_name(state: &ServerState, agent_id: AgentId, session: &str) -> Option<String> {
    if !state.session_names.has_title_for(agent_id, session) {
        return None;
    }
    let (names, asked) = (state.session_names.clone(), session.to_owned());
    let read = spawn_blocking(move || names.title_for(agent_id, &asked));
    let name = timeout(TITLE_READ_LIMIT, read).await.ok()?.ok()??;
    state
        .session_names
        .title_answered(agent_id, session, name.clone());
    Some(name)
}

fn session_title_answer(name: &str) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": PROMPT_EVENT,
            "sessionTitle": name,
        }
    })
}

/// The checks of a report in the order of their cost: the headers, the
/// secret, the rate of the authorized session, and last the body, so that a
/// caller without the secret makes the server read nothing.
async fn take_hook_report(
    state: &ServerState,
    session: &str,
    headers: &HeaderMap,
    body: Body,
) -> Option<TakenReport> {
    check_upgrade(headers, state.port).ok()?;
    let is_json = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json"));
    if !is_json {
        return None;
    }
    let secret = headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix(BEARER_PREFIX)?;
    let agent_id = state.hooks.authorize(session, secret)?;
    // The rate comes first, so a flood from the session of an agent that is
    // being archived writes one refusal per admitted report, not one per post.
    if !state.hooks.admit(session) {
        return None;
    }
    if is_archived_agent(state, agent_id).await {
        return None;
    }
    let bytes = to_bytes(body, MAX_HOOK_REPORT_BYTES).await.ok()?;
    state.hooks.deliver(agent_id, session, &bytes);
    Some(TakenReport {
        agent_id,
        is_main_prompt: is_main_prompt(&bytes),
    })
}

/// A report in the name of an archived agent changes nothing and is recorded
/// as a refusal (0044 D10). A failed read lets the report through: the
/// session of an archived agent ends with the archive, so it reports nothing.
async fn is_archived_agent(state: &ServerState, agent_id: AgentId) -> bool {
    let state = state.clone();
    spawn_blocking(move || {
        let archived = state.archive_guard.is_archived(agent_id) == Ok(true);
        if archived {
            journal_refusal(&state, agent_id, &archived_reason(agent_id));
        }
        archived
    })
    .await
    .unwrap_or(false)
}
