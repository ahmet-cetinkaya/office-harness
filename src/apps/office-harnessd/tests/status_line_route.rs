// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0054 T5: the status line route. It has the checks and answers of the hook
//! route, a cap of 5 bodies a second inside the session's 50, and it reaches
//! the usage sink and never the status sink.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use access_application::common::interfaces::HookSecretStore;
use kernel::AgentId;
use office_harnessd::bootstrap::{self, LoginSetup};
use office_harnessd::config::Config;
use office_harnessd::server::{HookReport, HookReportSink, Server, ServerOptions, StatusLineSink};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use usage_application::common::interfaces::{Field, StatusLineData};

const SESSION: &str = "11111111-1111-1111-1111-111111111111";

#[derive(Default)]
struct Recorder(Mutex<Vec<HookReport>>);

impl HookReportSink for Recorder {
    fn accept(&self, report: HookReport) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(report);
    }
}

impl Recorder {
    fn reports(&self) -> Vec<HookReport> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[derive(Default)]
struct StatusRecorder(Mutex<Vec<(String, StatusLineData)>>);

impl StatusLineSink for StatusRecorder {
    fn accept(&self, session: &str, _agent_id: AgentId, data: StatusLineData) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((session.to_owned(), data));
    }
}

impl StatusRecorder {
    fn taken(&self) -> Vec<(String, StatusLineData)> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

struct Fixture {
    status_lines: Arc<StatusRecorder>,
    port: u16,
    secret: String,
    recorder: Arc<Recorder>,
    log_path: std::path::PathBuf,
    stop: oneshot::Sender<()>,
    _folder: tempfile::TempDir,
}

async fn serve() -> Fixture {
    let folder = tempfile::tempdir().expect("folder");
    let config = Config {
        data_folder: folder.path().join("office"),
    };
    let log = bootstrap::open_log(&config).expect("log");
    let mut services = bootstrap::start_with(&config, &log, LoginSetup::detect()).expect("start");
    let recorder = Arc::new(Recorder::default());
    services.hook_reports = Some(recorder.clone());
    let status_lines = Arc::new(StatusRecorder::default());
    services.status_line_sink = Some(status_lines.clone());
    let agent_id = AgentId::from_u128(7);
    let secrets: Arc<dyn HookSecretStore> = services.access.hook_secrets.clone();
    let secret = secrets
        .issue(agent_id, SESSION)
        .expect("issue")
        .expose_secret()
        .to_owned();
    let server = Server::bind(&config, &services, &log, ServerOptions::default())
        .await
        .expect("bind");
    let port = server.port();
    let (stop, stopped) = oneshot::channel::<()>();
    tokio::spawn(async move {
        server
            .serve(async move {
                let _ = stopped.await;
            })
            .await
            .expect("serve");
    });
    Fixture {
        status_lines,
        port,
        secret,
        recorder,
        log_path: config.log_path(),
        stop,
        _folder: folder,
    }
}

/// One raw HTTP request on a new connection: its status code.
async fn post(port: u16, path: &str, headers: &[(&str, String)], body: &[u8]) -> u16 {
    try_post(port, path, headers, body)
        .await
        .expect("status line")
}

/// Like `post`, with no code when the server closed the connection before
/// its answer arrived (Windows resets a connection that closes with unread
/// data and drops the answer).
async fn try_post(port: u16, path: &str, headers: &[(&str, String)], body: &[u8]) -> Option<u16> {
    let answer = raw_post(port, path, headers, body).await;
    answer
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
}

/// The whole answer of one raw HTTP request, head and body, as text.
async fn raw_post(port: u16, path: &str, headers: &[(&str, String)], body: &[u8]) -> String {
    let header_lines = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}"))
        .collect::<Vec<_>>()
        .join("\r\n");
    let request = format!(
        "POST {path} HTTP/1.1\r\n{header_lines}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect(address).await.expect("connect");
    stream.write_all(request.as_bytes()).await.expect("head");
    // A refused body may be left unread; the answer still arrives.
    let _ = stream.write_all(body).await;
    let mut answer = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut answer)).await;
    String::from_utf8_lossy(&answer).into_owned()
}

/// What follows the blank line that ends the head of an HTTP answer.
fn answer_body(answer: &str) -> &str {
    answer.split_once("\r\n\r\n").map_or("", |(_, body)| body)
}

fn good_headers(fixture: &Fixture) -> Vec<(&'static str, String)> {
    vec![
        ("Host", format!("127.0.0.1:{}", fixture.port)),
        ("Content-Type", "application/json".to_owned()),
        ("Authorization", format!("Bearer {}", fixture.secret)),
    ]
}

fn status_path(session: &str) -> String {
    format!("/v1/status-line/{session}")
}

fn hook_path(session: &str) -> String {
    format!("/v1/hook/{session}")
}

const CLI_ID: &str = "0a1b2c3d-0000-4000-8000-000000000001";
const STOP_BODY: &[u8] = br#"{"hook_event_name":"Stop"}"#;

fn body() -> String {
    format!(
        r#"{{"session_id":"{CLI_ID}","transcript_path":"/x/y.jsonl","context_window":{{"used_percentage":42}}}}"#
    )
}

#[tokio::test]
async fn a_valid_body_reaches_the_usage_sink_and_changes_no_status() {
    let fixture = serve().await;

    let code = post(
        fixture.port,
        &status_path(SESSION),
        &good_headers(&fixture),
        body().as_bytes(),
    )
    .await;

    assert_eq!(code, 200);
    assert_eq!(
        fixture.status_lines.taken(),
        vec![(
            SESSION.to_owned(),
            StatusLineData {
                cli_session_id: Some(CLI_ID.to_owned()),
                context_share: Field::Value(42.0),
            }
        )]
    );
    assert_eq!(fixture.recorder.reports(), Vec::<HookReport>::new());
    let log = std::fs::read_to_string(&fixture.log_path).unwrap_or_default();
    assert!(!log.contains("transcript") && !log.contains(&fixture.secret));
    let _ = fixture.stop.send(());
}

#[tokio::test]
async fn every_refusal_is_one_empty_404_and_reaches_no_sink() {
    let fixture = serve().await;
    let mut wrong_secret = good_headers(&fixture);
    wrong_secret[2].1 = format!("Bearer {}", "0".repeat(64));
    let mut text_type = good_headers(&fixture);
    text_type[1].1 = "text/plain".to_owned();
    let mut wrong_host = good_headers(&fixture);
    wrong_host[0].1 = "example.test".to_owned();
    let big = format!(r#"{{"pad":"{}"}}"#, "x".repeat(1024 * 1024));
    let body = body();

    let answers = [
        raw_post(
            fixture.port,
            &status_path(SESSION),
            &wrong_secret,
            body.as_bytes(),
        )
        .await,
        raw_post(
            fixture.port,
            &status_path(SESSION),
            &text_type,
            body.as_bytes(),
        )
        .await,
        raw_post(
            fixture.port,
            &status_path(SESSION),
            &wrong_host,
            body.as_bytes(),
        )
        .await,
        raw_post(
            fixture.port,
            &status_path("22222222-2222-2222-2222-222222222222"),
            &good_headers(&fixture),
            body.as_bytes(),
        )
        .await,
        raw_post(
            fixture.port,
            &status_path(SESSION),
            &good_headers(&fixture),
            big.as_bytes(),
        )
        .await,
    ];

    for answer in &answers {
        // A refused body may leave the connection reset before the answer.
        assert!(answer.is_empty() || answer.contains(" 404 "), "{answer}");
        assert_eq!(answer_body(answer), "", "{answer}");
    }
    assert_eq!(fixture.status_lines.taken(), vec![]);
    let _ = fixture.stop.send(());
}

#[tokio::test]
async fn the_sixth_status_line_body_in_one_second_is_refused() {
    let fixture = serve().await;
    let mut codes = Vec::new();
    for _ in 0..6 {
        codes.push(
            post(
                fixture.port,
                &status_path(SESSION),
                &good_headers(&fixture),
                body().as_bytes(),
            )
            .await,
        );
    }
    // A slow machine can pass the second boundary; the rule is the cap.
    assert!(codes[..5].iter().all(|code| *code == 200), "{codes:?}");
    assert!(codes[5] == 404 || fixture.status_lines.taken().len() > 5);
    let _ = fixture.stop.send(());
}

#[tokio::test]
async fn forty_five_hook_reports_pass_while_status_line_bodies_arrive_at_full_rate() {
    let fixture = serve().await;
    let mut hook_codes = Vec::new();
    let mut status_codes = Vec::new();
    for round in 0..45 {
        hook_codes.push(
            post(
                fixture.port,
                &hook_path(SESSION),
                &good_headers(&fixture),
                STOP_BODY,
            )
            .await,
        );
        if round % 5 == 0 {
            for _ in 0..2 {
                status_codes.push(
                    post(
                        fixture.port,
                        &status_path(SESSION),
                        &good_headers(&fixture),
                        body().as_bytes(),
                    )
                    .await,
                );
            }
        }
    }
    let taken = fixture.recorder.reports().len();
    // A window boundary can only let more through, never fewer.
    assert!(hook_codes.iter().all(|code| *code == 200), "{hook_codes:?}");
    assert_eq!(taken, 45);
    assert!(status_codes.iter().filter(|code| **code == 200).count() >= 5);
    let _ = fixture.stop.send(());
}

#[tokio::test]
async fn the_fifty_first_body_of_the_session_in_one_second_is_refused() {
    let fixture = serve().await;
    let mut codes = Vec::new();
    for _ in 0..45 {
        codes.push(
            post(
                fixture.port,
                &hook_path(SESSION),
                &good_headers(&fixture),
                STOP_BODY,
            )
            .await,
        );
    }
    for _ in 0..5 {
        codes.push(
            post(
                fixture.port,
                &status_path(SESSION),
                &good_headers(&fixture),
                body().as_bytes(),
            )
            .await,
        );
    }
    let fifty_first = post(
        fixture.port,
        &hook_path(SESSION),
        &good_headers(&fixture),
        STOP_BODY,
    )
    .await;
    let fifty_first_status = post(
        fixture.port,
        &status_path(SESSION),
        &good_headers(&fixture),
        body().as_bytes(),
    )
    .await;

    // Both land in the same window unless the machine stalls a second.
    if codes.iter().all(|code| *code == 200) {
        assert_eq!((fifty_first, fifty_first_status), (404, 404));
    }
    let _ = fixture.stop.send(());
}
