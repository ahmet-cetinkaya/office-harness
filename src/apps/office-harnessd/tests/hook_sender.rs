// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

//! 0057 T4: `office-harnessd hook-report <Event>` runs as a child against a
//! local listener, the way the CLI runs it from a hook.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const SENDER: &str = env!("CARGO_BIN_EXE_office-harnessd");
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
const SESSION: &str = "0123abcd-4567-89ab-cdef-0123456789ab";
const SECRET: &str = "s3cret-value-for-the-test";
const ONE_MIB: usize = 1024 * 1024;
const POLL: Duration = Duration::from_millis(5);
/// The plan's bound for a whole run: 2 seconds plus a margin for a slow CI.
const RUN_BOUND: Duration = Duration::from_millis(2200);
const AT_ONCE: Duration = Duration::from_millis(900);
const STUCK_RUN: Duration = Duration::from_secs(10);
/// How long the fake listener waits for a request to arrive in full.
const REQUEST_READ_LIMIT: Duration = Duration::from_secs(5);
/// How long the process watch looks at a sender that waits for an answer.
#[cfg(target_os = "linux")]
const PROCESS_WATCH: Duration = Duration::from_secs(5);
/// The sender's wait for the end of one payload object.
const AFTER_INPUT_BOUND: Duration = Duration::from_secs(1);

/// The sender with an empty environment. Windows still needs its own folder
/// variables: without `SystemRoot` a process cannot start its sockets or its
/// random source.
fn sender_command() -> Command {
    let mut command = Command::new(SENDER);
    command.env_clear();
    #[cfg(windows)]
    for name in ["SystemRoot", "windir"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command
}

fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let began = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("wait") {
            return status;
        }
        if began.elapsed() > STUCK_RUN {
            child.kill().expect("kill");
            panic!("the sender did not end");
        }
        thread::sleep(POLL);
    }
}

struct Request {
    first_line: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Clone, Copy)]
enum Listener {
    Answers(u16),
    NeverAnswers,
    Closed,
}

struct Input {
    bytes: Vec<u8>,
    keep_open: bool,
}

impl Input {
    fn closed_after(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            bytes: bytes.into(),
            keep_open: false,
        }
    }

    fn open_after(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            bytes: bytes.into(),
            keep_open: true,
        }
    }
}

struct Case {
    event: &'static str,
    input: Input,
    listener: Listener,
    url: Option<Box<dyn Fn(u16) -> String + Send>>,
    secret: Option<&'static str>,
}

impl Case {
    fn new(event: &'static str, input: Input) -> Self {
        Self {
            event,
            input,
            listener: Listener::Answers(200),
            url: Some(Box::new(contract_url)),
            secret: Some(SECRET),
        }
    }

    fn listener(mut self, listener: Listener) -> Self {
        self.listener = listener;
        self
    }

    fn url(mut self, url: impl Fn(u16) -> String + Send + 'static) -> Self {
        self.url = Some(Box::new(url));
        self
    }

    fn without_url(mut self) -> Self {
        self.url = None;
        self
    }

    fn secret(mut self, secret: Option<&'static str>) -> Self {
        self.secret = secret;
        self
    }
}

struct Outcome {
    success: bool,
    output_is_empty: bool,
    elapsed: Duration,
    after_input: Duration,
    request: Option<Request>,
    port: u16,
}

impl Outcome {
    fn assert_silent_success_within(&self, bound: Duration) {
        assert!(self.success, "the exit code is not 0");
        assert!(self.output_is_empty, "something was printed");
        assert!(self.elapsed < bound, "took {:?}", self.elapsed);
    }

    fn body(&self) -> &str {
        &self.request.as_ref().expect("a request arrived").body
    }
}

fn contract_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/v1/hook/{SESSION}")
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    stream.set_read_timeout(Some(REQUEST_READ_LIMIT)).ok()?;
    let mut received = Vec::new();
    let mut chunk = [0_u8; 4096];
    let header_end = loop {
        if let Some(position) = received.windows(4).position(|w| w == b"\r\n\r\n") {
            break position;
        }
        let count = stream.read(&mut chunk).ok().filter(|count| *count > 0)?;
        received.extend_from_slice(&chunk[..count]);
    };
    let head = String::from_utf8(received[..header_end].to_vec()).ok()?;
    let mut lines = head.split("\r\n");
    let first_line = lines.next()?.to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    let length: usize = headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.parse().ok())?;
    let mut body = received[header_end + 4..].to_vec();
    while body.len() < length {
        let count = stream.read(&mut chunk).ok().filter(|count| *count > 0)?;
        body.extend_from_slice(&chunk[..count]);
    }
    Some(Request {
        first_line,
        headers,
        body: String::from_utf8(body).ok()?,
    })
}

/// Takes the one connection of a run, if any comes, and answers it as the
/// listener mode says. It ends when `finished` is set.
fn serve(
    listener: TcpListener,
    mode: Listener,
    finished: Arc<AtomicBool>,
) -> JoinHandle<Option<Request>> {
    listener.set_nonblocking(true).expect("nonblocking");
    thread::spawn(move || {
        loop {
            let is_finished = finished.load(Ordering::SeqCst);
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream.set_nonblocking(false).expect("blocking");
                    let request = read_request(&mut stream);
                    match mode {
                        Listener::Answers(status) => {
                            let _ = write!(
                                stream,
                                "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            );
                        }
                        _ => {
                            while !finished.load(Ordering::SeqCst) {
                                thread::sleep(POLL);
                            }
                        }
                    }
                    return request;
                }
                Err(_) if is_finished => return None,
                Err(_) => thread::sleep(POLL),
            }
        }
    })
}

fn run_case(case: Case) -> Outcome {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let live_port = listener.local_addr().expect("address").port();
    let finished = Arc::new(AtomicBool::new(false));
    let (port, server) = match case.listener {
        // The port stays reserved by no one, and no other case binds it
        // here: ports come from this one bind.
        Listener::Closed => {
            drop(listener);
            (live_port, None)
        }
        mode => (
            live_port,
            Some(serve(listener, mode, Arc::clone(&finished))),
        ),
    };
    let mut command = sender_command();
    command
        .args(["hook-report", case.event])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(url) = &case.url {
        command.env("OFFICE_HARNESS_HOOK_URL", url(port));
    }
    if let Some(secret) = case.secret {
        command.env("OFFICE_HARNESS_HOOK_SECRET", secret);
    }
    let mut child = command.spawn().expect("spawn");
    let started = Instant::now();
    let mut stdin = child.stdin.take().expect("stdin");
    let Input { bytes, keep_open } = case.input;
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(&bytes);
        (keep_open.then_some(stdin), Instant::now())
    });
    let status = wait_for_exit(&mut child);
    let ended = Instant::now();
    let elapsed = ended.duration_since(started);
    finished.store(true, Ordering::SeqCst);
    let (open_stdin, input_ended) = writer.join().expect("writer");
    drop(open_stdin);
    let mut output = Vec::new();
    child
        .stdout
        .take()
        .expect("stdout")
        .read_to_end(&mut output)
        .expect("read");
    child
        .stderr
        .take()
        .expect("stderr")
        .read_to_end(&mut output)
        .expect("read");
    Outcome {
        success: status.success(),
        output_is_empty: output.is_empty(),
        elapsed,
        after_input: ended.saturating_duration_since(input_ended),
        request: server.and_then(|handle| handle.join().expect("server")),
        port,
    }
}

/// Runs `check` for each event on its own thread, so a table of slow cases
/// costs one case's time.
fn for_each_event(check: impl Fn(&'static str) + Sync) {
    thread::scope(|scope| {
        for event in EVENTS {
            let check = &check;
            scope.spawn(move || check(event));
        }
    });
}

fn big_payload(extra_fields: &str) -> Vec<u8> {
    let big = "x".repeat(ONE_MIB);
    format!(
        r#"{{{extra_fields}"prompt":"secret prompt text","tool_response":{{"output":"tool output"}},"blob":"{big}"}}"#
    )
    .into_bytes()
}

fn helper_first_payload() -> Vec<u8> {
    big_payload(r#""agent_id":"sub-1","#)
}

fn helper_last_payload() -> Vec<u8> {
    let mut payload = big_payload("");
    payload.pop();
    payload.extend_from_slice(br#","agent_id":"sub-1"}"#);
    payload
}

fn plain_body(event: &str) -> String {
    format!(r#"{{"hook_event_name":"{event}"}}"#)
}

fn helper_body(event: &str) -> String {
    format!(r#"{{"hook_event_name":"{event}","agent_id":"helper"}}"#)
}

#[test]
fn every_event_reports_with_the_right_request_and_nothing_of_the_payload() {
    for_each_event(|event| {
        let outcome = run_case(Case::new(event, Input::closed_after(big_payload(""))));
        outcome.assert_silent_success_within(RUN_BOUND);
        let request = outcome.request.as_ref().expect("a request arrived");
        assert_eq!(
            request.first_line,
            format!("POST /v1/hook/{SESSION} HTTP/1.1")
        );
        assert_eq!(request.body, plain_body(event));
        assert_eq!(request.header("content-type"), Some("application/json"));
        assert_eq!(
            request.header("authorization"),
            Some(format!("Bearer {SECRET}").as_str())
        );
        assert_eq!(
            request.header("content-length"),
            Some(request.body.len().to_string().as_str())
        );
        assert_eq!(request.header("connection"), Some("close"));
        assert_eq!(request.header("origin"), None);
        let host = request.header("host").expect("a host");
        assert_eq!(host, format!("127.0.0.1:{}", outcome.port));
    });
}

#[test]
fn a_set_agent_id_marks_a_helper_and_a_null_one_does_not() {
    let helper = run_case(Case::new(
        "PermissionRequest",
        Input::closed_after(r#"{"agent_id":"x"}"#),
    ));
    assert_eq!(helper.body(), helper_body("PermissionRequest"));
    let null = run_case(Case::new(
        "PermissionRequest",
        Input::closed_after(r#"{"agent_id":null}"#),
    ));
    assert_eq!(null.body(), plain_body("PermissionRequest"));
}

#[test]
fn the_helper_mark_survives_a_megabyte_before_or_after_it() {
    for_each_event(|event| {
        for payload in [helper_first_payload(), helper_last_payload()] {
            let outcome = run_case(Case::new(event, Input::closed_after(payload)));
            outcome.assert_silent_success_within(RUN_BOUND);
            assert!(
                outcome.after_input < AFTER_INPUT_BOUND,
                "the report took {:?} after the input ended",
                outcome.after_input
            );
            assert_eq!(outcome.body(), helper_body(event));
        }
    });
}

#[test]
fn a_payload_that_is_no_complete_object_reports_only_a_permission_request() {
    let broken: [&[u8]; 3] = [
        br#"{"agent_id":"x","prompt":"cut"#,
        b"[1,2,3]",
        b"not json at all",
    ];
    for_each_event(|event| {
        for payload in broken {
            let outcome = run_case(Case::new(event, Input::closed_after(payload)));
            outcome.assert_silent_success_within(RUN_BOUND);
            if event == PERMISSION_REQUEST {
                assert_eq!(outcome.body(), plain_body(event));
            } else {
                assert!(outcome.request.is_none(), "{event} sent a request");
            }
        }
    });
}

#[test]
fn a_payload_still_being_written_after_one_second_counts_as_cut_off() {
    for_each_event(|event| {
        let outcome = run_case(Case::new(
            event,
            Input::open_after(br#"{"agent_id":"x","a":""#),
        ));
        outcome.assert_silent_success_within(RUN_BOUND);
        if event == PERMISSION_REQUEST {
            assert_eq!(outcome.body(), plain_body(event));
        } else {
            assert!(outcome.request.is_none());
        }
    });
}

#[test]
fn a_complete_payload_is_reported_at_once_while_standard_input_stays_open() {
    for_each_event(|event| {
        let outcome = run_case(Case::new(event, Input::open_after(r#"{"agent_id":"x"}"#)));
        outcome.assert_silent_success_within(AT_ONCE);
        assert_eq!(outcome.body(), helper_body(event));
    });
}

#[test]
fn a_failure_ends_with_exit_zero_and_no_output_within_the_bound() {
    let wrong_urls: [fn(u16) -> String; 8] = [
        |port| format!("http://localhost:{port}/v1/hook/{SESSION}"),
        |port| format!("https://127.0.0.1:{port}/v1/hook/{SESSION}"),
        |port| format!("http://127.0.0.1:0{port}/v1/hook/{SESSION}"),
        |port| format!("http://127.0.0.1:{port}/v1/other/{SESSION}"),
        |port| format!("http://127.0.0.1:{port}/v1/hook/{}", SESSION.to_uppercase()),
        |port| format!("http://127.0.0.1:{port}/v1/hook/{SESSION}/"),
        |port| format!("http://127.0.0.1:{port}/v1/hook/"),
        |port| {
            format!(
                "http://127.0.0.1:{}/v1/hook/{SESSION}",
                u32::from(port) + 65536
            )
        },
    ];
    let payload = || Input::closed_after("{}");
    let mut cases = vec![
        Case::new("Unknown", payload()),
        Case::new("stop", payload()),
        Case::new("Stop", payload()).secret(None),
        Case::new("Stop", payload()).secret(Some("")),
        Case::new("Stop", payload()).secret(Some("a\r\nX: y")),
        Case::new("Stop", payload()).url(|_| String::new()),
        Case::new("Stop", payload()).without_url(),
    ];
    cases.extend(wrong_urls.map(|url| Case::new("Stop", payload()).url(url)));
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for case in cases {
            let sender = sender.clone();
            scope.spawn(move || sender.send(run_case(case)).expect("send"));
        }
    });
    drop(sender);
    for outcome in receiver {
        outcome.assert_silent_success_within(RUN_BOUND);
        assert!(outcome.request.is_none(), "a rejected value sent a request");
    }
}

#[test]
fn a_listener_that_fails_or_stalls_still_ends_the_run_in_time() {
    let modes = [
        Listener::Closed,
        Listener::NeverAnswers,
        Listener::Answers(404),
    ];
    thread::scope(|scope| {
        for mode in modes {
            scope.spawn(move || {
                let outcome = run_case(Case::new("Stop", Input::closed_after("{}")).listener(mode));
                outcome.assert_silent_success_within(RUN_BOUND);
            });
        }
    });
}

#[test]
fn a_stalled_listener_after_a_slow_payload_still_ends_within_two_seconds() {
    let outcome = run_case(
        Case::new(PERMISSION_REQUEST, Input::open_after("")).listener(Listener::NeverAnswers),
    );
    outcome.assert_silent_success_within(RUN_BOUND);
    assert_eq!(outcome.body(), plain_body(PERMISSION_REQUEST));
}

#[test]
fn standard_input_that_never_closes_ends_the_run_in_time_for_every_event() {
    for_each_event(|event| {
        let outcome = run_case(Case::new(event, Input::open_after("")));
        outcome.assert_silent_success_within(RUN_BOUND);
    });
}

#[cfg(target_os = "linux")]
#[test]
fn the_sender_starts_no_child_process_and_shows_no_secret_on_its_command_line() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let finished = Arc::new(AtomicBool::new(false));
    let server = serve(listener, Listener::NeverAnswers, Arc::clone(&finished));
    let mut child = sender_command()
        .args(["hook-report", "Stop"])
        .env("OFFICE_HARNESS_HOOK_URL", contract_url(port))
        .env("OFFICE_HARNESS_HOOK_SECRET", SECRET)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"{}")
        .expect("write");
    // The listener never answers, so the sender lives until its own deadline
    // and every look at it sees it in the middle of its work.
    let deadline = Instant::now() + PROCESS_WATCH;
    while Instant::now() < deadline {
        let children = read_children_of(child.id());
        assert!(children.trim().is_empty(), "the sender started {children}");
        let command_line = fs::read(format!("/proc/{}/cmdline", child.id())).expect("cmdline");
        assert!(!String::from_utf8_lossy(&command_line).contains(SECRET));
        thread::sleep(POLL);
        if child.try_wait().expect("wait").is_some() {
            break;
        }
    }
    finished.store(true, Ordering::SeqCst);
    wait_for_exit(&mut child);
    drop(server.join());
}

#[cfg(target_os = "linux")]
fn read_children_of(pid: u32) -> String {
    let mut children = String::new();
    let tasks = fs::read_dir(format!("/proc/{pid}/task")).expect("the task list of the sender");
    for task in tasks.flatten() {
        let path = task.path().join("children");
        children.push_str(&fs::read_to_string(path).expect("the children of a task"));
    }
    children
}

#[test]
fn a_run_touches_no_file_in_its_working_and_data_folders() {
    let folder = tempfile::tempdir().expect("folder");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let finished = Arc::new(AtomicBool::new(false));
    let server = serve(listener, Listener::Answers(200), Arc::clone(&finished));
    let status = sender_command()
        .args(["hook-report", "Stop"])
        .env("OFFICE_HARNESS_HOOK_URL", contract_url(port))
        .env("OFFICE_HARNESS_HOOK_SECRET", SECRET)
        .env("HOME", folder.path())
        .env("XDG_DATA_HOME", folder.path())
        .env("XDG_CONFIG_HOME", folder.path())
        .env("LOCALAPPDATA", folder.path())
        .env("APPDATA", folder.path())
        .current_dir(folder.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .and_then(|mut child| {
            child.stdin.take().expect("stdin").write_all(b"{}")?;
            Ok(wait_for_exit(&mut child))
        })
        .expect("run");
    finished.store(true, Ordering::SeqCst);
    assert!(status.success());
    assert!(server.join().expect("server").is_some());
    let entries = fs::read_dir(folder.path()).expect("list").count();
    assert_eq!(entries, 0, "the sender left files behind");
}
