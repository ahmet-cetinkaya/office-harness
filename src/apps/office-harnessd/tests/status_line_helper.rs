// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0054 T5: the `status-line` helper, run as the CLI runs it: as a program
//! with the input on its standard input. A local listener stands in for the
//! office route.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use office_harnessd::bridges::{HOOK_SECRET_VARIABLE, helper_command};

const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
const SESSION: &str = "11111111-1111-1111-1111-111111111111";
const SECRET: &str = "a-secret-for-the-test";
const BODY: &str = r#"{"session_id":"x","context_window":{"used_percentage":12}}"#;
const POST_LIMIT: usize = 64 * 1024;
const WAIT: Duration = Duration::from_secs(10);

/// What the stand-in route received: the head and the body of one request.
#[derive(Debug)]
struct Received {
    head: String,
    body: Vec<u8>,
}

/// A listener that answers an empty `200` to each request and reports it.
struct Route {
    port: u16,
    received: mpsc::Receiver<Received>,
}

fn route() -> Route {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let (sender, received) = mpsc::channel();
    thread::spawn(move || {
        while let Ok((stream, _)) = listener.accept() {
            let _ = sender.send(read_request(stream));
        }
    });
    Route { port, received }
}

fn read_request(mut stream: TcpStream) -> Received {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 4096];
    let split = loop {
        let count = stream.read(&mut chunk).expect("read");
        bytes.extend_from_slice(&chunk[..count]);
        if let Some(at) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            break at + 4;
        }
    };
    let head = String::from_utf8_lossy(&bytes[..split]).into_owned();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("Content-Length: "))
        .and_then(|value| value.trim().parse().ok())
        .expect("a length");
    while bytes.len() < split + length {
        let count = stream.read(&mut chunk).expect("read");
        bytes.extend_from_slice(&chunk[..count]);
    }
    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    Received {
        head,
        body: bytes[split..split + length].to_vec(),
    }
}

fn encoded(command: &str) -> String {
    URL_SAFE_NO_PAD.encode(command)
}

fn helper(port: u16, command: Option<&str>) -> Command {
    let mut helper = Command::new(HELPER);
    helper.arg("status-line").arg(port.to_string()).arg(SESSION);
    if let Some(command) = command {
        helper.arg(encoded(command));
    }
    helper
        .env(HOOK_SECRET_VARIABLE, SECRET)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    helper
}

/// Runs the helper with `input` on its standard input.
fn run(mut command: Command, input: &[u8]) -> Output {
    let mut child = command.spawn().expect("helper");
    let mut stdin = child.stdin.take().expect("stdin");
    let input = input.to_vec();
    // A large input may not fit the pipe before the helper reads it.
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let output = child.wait_with_output().expect("output");
    let _ = writer.join();
    output
}

fn closed_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind")
        .local_addr()
        .expect("address")
        .port()
}

#[test]
fn the_helper_prints_the_persons_output_exactly_and_exits_with_its_code() {
    let route = route();
    let command = r"printf 'first line\n  second \t line'; printf 'err' >&2; exit 3";

    let output = run(helper(route.port, Some(command)), BODY.as_bytes());

    assert_eq!(output.stdout, b"first line\n  second \t line");
    assert!(
        output.stderr.is_empty(),
        "the child's standard error is dropped"
    );
    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn the_persons_command_gets_the_whole_input_and_the_environment() {
    let route = route();
    let mut command = helper(route.port, Some("cat; printf ' %s' \"$HELPER_PROBE\""));
    command.env("HELPER_PROBE", "seen");
    let output = run(command, BODY.as_bytes());

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{BODY} seen")
    );
}

#[test]
fn with_no_person_command_the_helper_prints_nothing_and_exits_zero() {
    let route = route();

    let output = run(helper(route.port, None), BODY.as_bytes());

    assert!(output.stdout.is_empty() && output.stderr.is_empty());
    assert_eq!(output.status.code(), Some(0));
    let received = route.received.recv_timeout(WAIT).expect("the post");
    assert_eq!(received.body, BODY.as_bytes());
}

#[test]
fn the_helper_posts_the_input_with_the_secret_to_the_session_route() {
    let route = route();

    run(helper(route.port, Some("true")), BODY.as_bytes());

    let received = route.received.recv_timeout(WAIT).expect("the post");
    assert!(
        received
            .head
            .starts_with(&format!("POST /v1/status-line/{SESSION} HTTP/1.1\r\n"))
    );
    assert!(
        received
            .head
            .contains(&format!("Host: 127.0.0.1:{}\r\n", route.port))
    );
    assert!(received.head.contains("Content-Type: application/json\r\n"));
    assert!(
        received
            .head
            .contains(&format!("Authorization: Bearer {SECRET}\r\n"))
    );
    assert_eq!(received.body, BODY.as_bytes());
}

#[test]
fn a_route_that_never_answers_adds_at_most_the_budget() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let started = Instant::now();

    let output = run(helper(port, Some("printf line")), BODY.as_bytes());

    assert_eq!(output.stdout, b"line");
    assert!(
        started.elapsed() < Duration::from_millis(1500),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn the_output_ends_with_the_persons_output_while_the_post_still_waits() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let mut child = helper(port, Some("printf line")).spawn().expect("helper");
    drop(child.stdin.take());
    let mut output = Vec::new();

    child
        .stdout
        .take()
        .expect("stdout")
        .read_to_end(&mut output)
        .expect("the output ends");

    assert_eq!(output, b"line");
    assert!(
        child.try_wait().expect("state").is_none(),
        "the helper still waits for the post"
    );
    child.wait().expect("the helper ends");
}

#[test]
fn a_server_that_is_down_makes_the_helper_silent_and_changes_nothing() {
    let output = run(
        helper(closed_port(), Some("printf line; exit 2")),
        BODY.as_bytes(),
    );

    assert_eq!(output.stdout, b"line");
    assert_eq!(output.stderr, b"");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn a_missing_secret_variable_posts_nothing() {
    let route = route();
    let mut command = helper(route.port, Some("printf line"));
    command.env_remove(HOOK_SECRET_VARIABLE);

    let output = run(command, BODY.as_bytes());

    assert_eq!(output.stdout, b"line");
    assert!(
        route
            .received
            .recv_timeout(Duration::from_millis(700))
            .is_err()
    );
}

#[test]
fn an_input_over_64_kib_is_not_posted_but_the_person_command_gets_all_of_it() {
    let route = route();
    let input = vec![b'x'; POST_LIMIT + 1];

    let output = run(helper(route.port, Some("wc -c")), &input);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        (POST_LIMIT + 1).to_string()
    );
    assert!(
        route
            .received
            .recv_timeout(Duration::from_millis(700))
            .is_err()
    );
}

#[test]
fn a_bad_argument_list_prints_nothing_and_exits_zero() {
    let output = Command::new(HELPER)
        .args(["status-line", "not-a-port", SESSION])
        .stdin(Stdio::null())
        .output()
        .expect("helper");

    assert!(output.stdout.is_empty() && output.stderr.is_empty());
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn a_binary_path_with_a_space_and_a_single_quote_runs_through_the_shell() {
    let route = route();
    let folder = tempfile::tempdir().expect("folder");
    let place = folder.path().join("a folder with 'quotes'");
    std::fs::create_dir_all(&place).expect("folder");
    let binary = place.join("office-harnessd");
    std::os::unix::fs::symlink(HELPER, &binary).expect("link");
    let command = helper_command(&binary, route.port, SESSION, Some("printf 'the line'"));

    let mut shell = Command::new("/bin/sh");
    shell
        .args(["-c", &command])
        .env(HOOK_SECRET_VARIABLE, SECRET)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = run(shell, BODY.as_bytes());

    assert_eq!(output.stdout, b"the line");
    assert_eq!(output.status.code(), Some(0));
    let received = route.received.recv_timeout(WAIT).expect("the post");
    assert_eq!(received.body, BODY.as_bytes());
}

#[cfg(target_os = "linux")]
mod cleanup {
    use std::path::Path;
    use std::process::Child;

    use super::*;

    /// A script that writes the pid of a background process of its group to
    /// `pids`, then stays.
    fn staying_script(pids: &Path) -> String {
        format!(
            "sleep 300 & echo $! > {pids}/background; echo $$ > {pids}/shell; \
             while :; do echo line; sleep 0.1; done",
            pids = pids.display()
        )
    }

    fn pid_of(pids: &Path, name: &str) -> i32 {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(pid) = std::fs::read_to_string(pids.join(name))
                .ok()
                .and_then(|text| text.trim().parse().ok())
            {
                return pid;
            }
            assert!(Instant::now() < deadline, "no pid file {name}");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// True while the process runs; a zombie that nobody reaped yet is dead.
    fn is_alive(pid: i32) -> bool {
        std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
            stat.rsplit(')')
                .next()
                .and_then(|rest| rest.split_whitespace().next())
                .is_some_and(|state| state != "Z")
        })
    }

    fn wait_until_dead(pid: i32, what: &str) {
        let deadline = Instant::now() + WAIT;
        while is_alive(pid) {
            assert!(Instant::now() < deadline, "{what} is still alive");
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn start(route: &Route, pids: &Path) -> Child {
        let mut command = helper(route.port, Some(&staying_script(pids)));
        let mut child = command.spawn().expect("helper");
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(BODY.as_bytes()).expect("input");
        drop(stdin);
        child
    }

    #[test]
    fn a_sigterm_to_the_helper_ends_the_process_group_of_the_command() {
        let route = route();
        let folder = tempfile::tempdir().expect("folder");
        let mut child = start(&route, folder.path());
        let shell = pid_of(folder.path(), "shell");
        let background = pid_of(folder.path(), "background");

        let status = Command::new("kill")
            .args(["-TERM", &child.id().to_string()])
            .status()
            .expect("kill");
        assert!(status.success());
        child.wait().expect("the helper ends");

        wait_until_dead(shell, "the command");
        wait_until_dead(background, "its background process");
    }

    #[test]
    fn a_sigterm_to_the_helper_reaches_the_command_as_sigterm() {
        let route = route();
        let folder = tempfile::tempdir().expect("folder");
        let script = format!(
            "trap 'echo term > {pids}/trapped; exit 0' TERM; echo $$ > {pids}/shell; \
             while :; do sleep 0.1; done",
            pids = folder.path().display()
        );
        let mut child = helper(route.port, Some(&script)).spawn().expect("helper");
        drop(child.stdin.take());
        let shell = pid_of(folder.path(), "shell");

        let status = Command::new("kill")
            .args(["-TERM", &child.id().to_string()])
            .status()
            .expect("kill");
        assert!(status.success());
        child.wait().expect("the helper ends");

        wait_until_dead(shell, "the command");
        assert_eq!(
            std::fs::read_to_string(folder.path().join("trapped")).ok(),
            Some("term\n".to_owned()),
            "the command could clean up on SIGTERM"
        );
    }

    /// As under the CLI alone: the command's next write fails and ends it; a
    /// process of its group that writes nothing keeps running.
    #[test]
    fn a_closed_helper_output_ends_the_writing_command_and_the_helper() {
        let route = route();
        let folder = tempfile::tempdir().expect("folder");
        let mut child = start(&route, folder.path());
        let shell = pid_of(folder.path(), "shell");
        let background = pid_of(folder.path(), "background");
        let mut stdout = child.stdout.take().expect("stdout");
        let mut first = [0_u8; 5];
        stdout.read_exact(&mut first).expect("a first line");

        drop(stdout);
        child.wait().expect("the helper ends");

        wait_until_dead(shell, "the command");
        let stays = is_alive(background);
        let _ = Command::new("kill")
            .args(["-KILL", &background.to_string()])
            .status();
        assert!(
            stays,
            "the silent background process is left as the CLI leaves it"
        );
    }
}
