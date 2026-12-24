// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Posts status-hook reports to a running test server the way the CLI's hooks
//! do (0024): one request, the session secret in the `Authorization` header.

use std::net::SocketAddr;
use std::str::FromStr;
use std::time::Duration;

use access_application::common::interfaces::HookSecretStore;
use kernel::AgentId;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::office_client::Office;

/// Generous, because the server closes the connection after its answer and that
/// ends the wait.
const ANSWER_LIMIT: Duration = Duration::from_secs(60);

/// The session id that a test gives its agent's hook secret.
pub const HOOK_SESSION: &str = "00000000-0000-0000-0000-00000000aaaa";

/// A session that can post reports for one agent of a test office.
pub struct HookPoster {
    port: u16,
    secret: String,
    session: String,
}

impl HookPoster {
    /// Issues a secret for `agent_id`'s running session, as the launch of a
    /// `claude` session does. A session that the office launched with hooks
    /// keeps its own id, since the office drops reports of any other.
    pub fn for_agent(office: &Office, agent_id: &str) -> Self {
        Self::for_agent_in_session(office, agent_id, HOOK_SESSION)
    }

    /// As `for_agent`, for a test with several agents: the office keeps one
    /// secret per session id, so each agent needs its own.
    pub fn for_agent_in_session(office: &Office, agent_id: &str, session: &str) -> Self {
        let services = &office.serving.office.services;
        let agent = AgentId::from_str(agent_id).expect("agent id");
        let session = services
            .hook_launch
            .session_of(agent)
            .unwrap_or_else(|| session.to_owned());
        let secret = services
            .access
            .hook_secrets
            .issue(agent, &session)
            .expect("issue");
        Self {
            port: office.serving.office.port,
            secret: secret.expose_secret().to_owned(),
            session,
        }
    }

    /// A poster for a session that the office itself launched: the secret
    /// from its environment and the session from its settings file.
    pub fn for_launched_session(office: &Office, session: &str, secret: &str) -> Self {
        Self {
            port: office.serving.office.port,
            secret: secret.to_owned(),
            session: session.to_owned(),
        }
    }

    /// Posts one report with the CLI's event name and extra JSON fields (a
    /// string such as `"agent_id":"helper"`, or empty). Returns the status
    /// code.
    pub async fn report(&self, cli_event: &str, extra_fields: &str) -> u16 {
        self.answer_to(cli_event, extra_fields).await.0
    }

    /// The same session with another secret.
    pub fn with_secret(&self, secret: &str) -> Self {
        Self {
            port: self.port,
            secret: secret.to_owned(),
            session: self.session.clone(),
        }
    }

    /// As `report`, and returns the status code with the body of the answer.
    pub async fn answer_to(&self, cli_event: &str, extra_fields: &str) -> (u16, String) {
        let extra = if extra_fields.is_empty() {
            String::new()
        } else {
            format!(",{extra_fields}")
        };
        let body = format!(r#"{{"hook_event_name":"{cli_event}"{extra}}}"#);
        let request = format!(
            "POST /v1/hook/{session} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Content-Type: application/json\r\nAuthorization: Bearer {secret}\r\n\
             Content-Length: {length}\r\nConnection: close\r\n\r\n{body}",
            port = self.port,
            session = self.session,
            secret = self.secret,
            length = body.len(),
        );
        let address = SocketAddr::from(([127, 0, 0, 1], self.port));
        let mut stream = TcpStream::connect(address).await.expect("connect");
        stream.write_all(request.as_bytes()).await.expect("request");
        let mut answer = Vec::new();
        let _ = tokio::time::timeout(ANSWER_LIMIT, stream.read_to_end(&mut answer)).await;
        let answer = String::from_utf8_lossy(&answer);
        let status = answer
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .expect("status line");
        let body = answer.split_once("\r\n\r\n").expect("body").1;
        (status, body.to_owned())
    }
}
