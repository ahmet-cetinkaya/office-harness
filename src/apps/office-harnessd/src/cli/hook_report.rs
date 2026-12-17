// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::panic;
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};

/// The subcommand name: `office-harnessd hook-report <Event>`.
pub const HOOK_REPORT: &str = "hook-report";

/// The events of the status options, in the order of the contract.
const EVENTS: [&str; 7] = [
    "UserPromptSubmit",
    "PermissionRequest",
    "PostToolUse",
    "PreCompact",
    "PostCompact",
    "Stop",
    "Interrupt",
];
const PERMISSION_REQUEST: &str = "PermissionRequest";

const SECRET_VARIABLE: &str = "OFFICE_HARNESS_HOOK_SECRET";
const URL_VARIABLE: &str = "OFFICE_HARNESS_HOOK_URL";
const URL_PREFIX: &str = "http://127.0.0.1:";
const URL_PATH_PREFIX: &str = "/v1/hook/";
const HELPER_MARK: &str = "helper";
const HELPER_FIELD: &str = "agent_id";

/// The CLI waits 3 seconds for a hook; the sender ends before that.
const TOTAL_BUDGET: Duration = Duration::from_secs(2);
const PAYLOAD_BUDGET: Duration = Duration::from_secs(1);
const STATUS_LINE_END: &[u8] = b"\r\n";
const STATUS_LINE_LIMIT: usize = 512;
const UUID_LENGTH: usize = 36;
const UUID_DASH_POSITIONS: [usize; 4] = [8, 13, 18, 23];

/// Reports one hook event of a `codex` session to the office over the
/// loopback listener and exits 0 in every case with nothing printed: a
/// failing hook must never disturb the session that runs it. It reads no
/// file, starts no process, and keeps nothing of the payload but whether a
/// helper sub-agent sent it.
pub fn run(arguments: &[OsString]) -> ExitCode {
    let started = Instant::now();
    // A panic must not print: the hook stays silent in every case.
    panic::set_hook(Box::new(|_| {}));
    if let Some(report) = Report::from_environment(arguments, started) {
        report.send();
    }
    ExitCode::SUCCESS
}

struct Report {
    event: &'static str,
    target: Target,
    secret: String,
    started: Instant,
}

/// The office's listener, taken from a URL that has the exact contract form,
/// so a changed value cannot send the secret anywhere else.
#[derive(Debug, PartialEq, Eq)]
struct Target {
    port: u16,
    session: String,
}

impl Report {
    fn from_environment(arguments: &[OsString], started: Instant) -> Option<Self> {
        let [argument] = arguments else {
            return None;
        };
        let event = *EVENTS.iter().find(|event| argument == *event)?;
        let secret = std::env::var(SECRET_VARIABLE).ok()?;
        // A control character in the secret could add headers to the request.
        if secret.is_empty() || secret.chars().any(char::is_control) {
            return None;
        }
        let target = Target::parse(&std::env::var(URL_VARIABLE).ok()?)?;
        Some(Self {
            event,
            target,
            secret,
            started,
        })
    }

    fn send(&self) {
        let Some(from_helper) = self.read_helper_flag() else {
            return;
        };
        let body = request_body(self.event, from_helper);
        // Nothing can act on a failed delivery, and the hook stays silent.
        let _ = self.deliver(&body);
    }

    /// Whether a helper sub-agent sent the payload, or `None` when no report
    /// should go out because the payload could not be read in time. Only a
    /// permission request is still reported then, as the main
    /// conversation's: a missed ask would let directives be typed during a
    /// question, while a helper's report taken as the main one would close
    /// an ask or end a turn with a false `finished`.
    fn read_helper_flag(&self) -> Option<bool> {
        match read_payload_within(PAYLOAD_BUDGET) {
            Some(from_helper) => Some(from_helper),
            None if self.event == PERMISSION_REQUEST => Some(false),
            None => None,
        }
    }

    fn deliver(&self, body: &str) -> io::Result<()> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, self.target.port));
        let mut stream = TcpStream::connect_timeout(&address, self.time_left()?)?;
        stream.set_write_timeout(Some(self.time_left()?))?;
        stream.write_all(self.request(body).as_bytes())?;
        self.read_status_line(&mut stream)
    }

    fn request(&self, body: &str) -> String {
        let Target { port, session } = &self.target;
        format!(
            "POST {URL_PATH_PREFIX}{session} HTTP/1.1\r\n\
             Host: 127.0.0.1:{port}\r\n\
             Content-Type: application/json\r\n\
             Authorization: Bearer {secret}\r\n\
             Content-Length: {length}\r\n\
             Connection: close\r\n\r\n{body}",
            secret = self.secret,
            length = body.len(),
        )
    }

    /// Reads up to the end of the status line, which changes nothing; the
    /// read only keeps the connection open until the office has taken the
    /// request.
    fn read_status_line(&self, stream: &mut TcpStream) -> io::Result<()> {
        let mut received = Vec::new();
        let mut chunk = [0_u8; STATUS_LINE_LIMIT];
        while received.len() < STATUS_LINE_LIMIT && !contains_line_end(&received) {
            stream.set_read_timeout(Some(self.time_left()?))?;
            let count = stream.read(&mut chunk)?;
            if count == 0 {
                break;
            }
            received.extend_from_slice(&chunk[..count]);
        }
        Ok(())
    }

    fn time_left(&self) -> io::Result<Duration> {
        TOTAL_BUDGET
            .checked_sub(self.started.elapsed())
            .filter(|left| !left.is_zero())
            .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
    }
}

impl Target {
    fn parse(url: &str) -> Option<Self> {
        let (port, session) = url.strip_prefix(URL_PREFIX)?.split_once(URL_PATH_PREFIX)?;
        Some(Self {
            port: parse_port(port)?,
            session: is_canonical_uuid(session).then(|| session.to_owned())?,
        })
    }
}

fn parse_port(text: &str) -> Option<u16> {
    let all_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    if !all_digits || text.starts_with('0') {
        return None;
    }
    text.parse().ok()
}

fn is_canonical_uuid(text: &str) -> bool {
    text.len() == UUID_LENGTH
        && text.bytes().enumerate().all(|(position, byte)| {
            if UUID_DASH_POSITIONS.contains(&position) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

fn contains_line_end(bytes: &[u8]) -> bool {
    bytes
        .windows(STATUS_LINE_END.len())
        .any(|pair| pair == STATUS_LINE_END)
}

fn request_body(event: &str, from_helper: bool) -> String {
    if from_helper {
        format!(r#"{{"hook_event_name":"{event}","{HELPER_FIELD}":"{HELPER_MARK}"}}"#)
    } else {
        format!(r#"{{"hook_event_name":"{event}"}}"#)
    }
}

/// Parses the payload on a reader thread and waits for it at most `budget`.
/// `None` is a payload that is no JSON object, is cut off, or did not finish
/// in time. The thread may stay blocked on standard input; the process
/// exits without waiting for it.
fn read_payload_within(budget: Duration) -> Option<bool> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .spawn(move || {
            // The parse stops at the end of the one object: it does not call
            // `end()`, so a CLI that keeps standard input open does not delay it.
            let mut deserializer = serde_json::Deserializer::from_reader(io::stdin().lock());
            let _ = sender.send(HookPayload::deserialize(&mut deserializer).ok());
        })
        .ok()?;
    receiver
        .recv_timeout(budget)
        .ok()
        .flatten()
        .map(|payload| payload.from_helper)
}

/// The one thing of a payload that survives the parse. Every other field,
/// a tool output of any size included, is skipped while it streams.
struct HookPayload {
    from_helper: bool,
}

impl<'de> Deserialize<'de> for HookPayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // A map only: a derived struct would also take a JSON array.
        deserializer.deserialize_map(PayloadVisitor)
    }
}

struct PayloadVisitor;

impl<'de> Visitor<'de> for PayloadVisitor {
    type Value = HookPayload;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<HookPayload, A::Error> {
        let mut from_helper = false;
        while let Some(key) = map.next_key::<String>()? {
            if key == HELPER_FIELD {
                from_helper = map.next_value::<Option<IgnoredAny>>()?.is_some();
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(HookPayload { from_helper })
    }
}

#[cfg(test)]
#[path = "hook_report.tests.rs"]
mod tests;
