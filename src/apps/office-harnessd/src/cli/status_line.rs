// SPDX-License-Identifier: AGPL-3.0-or-later

//! The status line helper of a `claude` session (0054 D7):
//! `office-harnessd status-line <port> <office session id> [<command>]`. The
//! CLI runs it as the session's status line. It posts the status line data to
//! the office, and runs the person's own status line command at the same time,
//! so the person sees the same line as without the office. It never writes a
//! file and never logs or prints the input.

use std::ffi::OsString;
use std::process::{ExitCode, ExitStatus, Stdio};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::{Child, ChildStdout, Command};
use tokio::time::timeout;
use wire::{MAX_HOOK_REPORT_BYTES, STATUS_LINE_PATH_PREFIX};

use crate::bridges::HOOK_SECRET_VARIABLE;

/// The subcommand name.
pub const STATUS_LINE: &str = "status-line";

/// The most of the CLI's input that the helper reads; the person's command
/// gets all of it.
const MAX_INPUT_BYTES: u64 = 1024 * 1024;
/// The whole time of the post, so the helper adds at most this to the line.
const POST_BUDGET: Duration = Duration::from_millis(500);
/// How long a pipe may stay open after the person's command exited: a
/// leftover process of its group holds it, and the group is ended.
const OUTPUT_DRAIN: Duration = Duration::from_millis(500);
const COPY_CHUNK_BYTES: usize = 8 * 1024;
const POST_ANSWER_LIMIT: u64 = 1024;
const FAILURE_EXIT_CODE: u8 = 1;

/// What the helper was asked to do.
#[derive(Debug, PartialEq, Eq)]
struct HelperRequest {
    port: u16,
    session: String,
    person_command: Option<String>,
}

/// Reads the arguments; `None` for any other form, which gives no output.
fn read_request(arguments: &[OsString]) -> Option<HelperRequest> {
    let [port, session, rest @ ..] = arguments else {
        return None;
    };
    let session = session.to_str()?;
    // The id goes into the request line, so it holds no separator.
    if session.is_empty()
        || !session
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return None;
    }
    let person_command = match rest {
        [] => None,
        [encoded] => Some(decode_command(encoded.to_str()?)?),
        _ => return None,
    };
    Some(HelperRequest {
        port: port.to_str()?.parse().ok()?,
        session: session.to_owned(),
        person_command,
    })
}

fn decode_command(encoded: &str) -> Option<String> {
    let bytes = URL_SAFE_NO_PAD.decode(encoded).ok()?;
    String::from_utf8(bytes).ok()
}

/// Runs the helper and returns the exit code of the person's command, or 0
/// when there is none. Every failure of its own is silent.
pub async fn run(arguments: &[OsString]) -> ExitCode {
    let Some(request) = read_request(arguments) else {
        return ExitCode::SUCCESS;
    };
    let input = read_input().await;
    let posting = (input.len() <= MAX_HOOK_REPORT_BYTES).then(|| {
        tokio::spawn(post_status_line(
            request.port,
            request.session,
            input.clone(),
        ))
    });
    let code = match &request.person_command {
        Some(command) => run_person_command(command, input).await,
        None => 0,
    };
    if let Some(posting) = posting {
        let _ = posting.await;
    }
    ExitCode::from(code)
}

async fn read_input() -> Vec<u8> {
    let mut input = Vec::new();
    let _ = tokio::io::stdin()
        .take(MAX_INPUT_BYTES)
        .read_to_end(&mut input)
        .await;
    input
}

/// Posts the body to the office, within `POST_BUDGET`. Without the secret, or
/// on any failure, nothing happens.
async fn post_status_line(port: u16, session: String, body: Vec<u8>) {
    let Ok(secret) = std::env::var(HOOK_SECRET_VARIABLE) else {
        return;
    };
    let _ = timeout(POST_BUDGET, send_post(port, &session, &secret, &body)).await;
}

async fn send_post(port: u16, session: &str, secret: &str, body: &[u8]) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await?;
    let head = format!(
        "POST {STATUS_LINE_PATH_PREFIX}{session} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
         Content-Type: application/json\r\nAuthorization: Bearer {secret}\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.flush().await?;
    // The answer is empty and decides nothing; reading it lets the server
    // finish before the connection closes.
    let mut answer = Vec::new();
    stream
        .take(POST_ANSWER_LIMIT)
        .read_to_end(&mut answer)
        .await?;
    Ok(())
}

/// How the person's command and its output relay ended.
enum Relay {
    Exited(ExitStatus),
    /// The helper's own output failed, or the child could not be waited for.
    Failed,
}

/// Runs the person's command in its own process group with the CLI's
/// environment and working folder, copies its standard output unchanged, drops
/// its standard error, and returns its exit code. A signal that asks the
/// helper to end, and a failed write to its output, end the child's group.
async fn run_person_command(command: &str, input: Vec<u8>) -> u8 {
    let Some(mut child) = spawn_shell(command) else {
        return FAILURE_EXIT_CODE;
    };
    let (Some(pid), Some(mut stdin), Some(stdout)) =
        (child.id(), child.stdin.take(), child.stdout.take())
    else {
        return FAILURE_EXIT_CODE;
    };
    // The command may exit before it reads its input.
    tokio::spawn(async move {
        let _ = stdin.write_all(&input).await;
    });
    let relay = tokio::select! {
        relay = relay_output(&mut child, stdout, pid) => relay,
        () = wait_for_end_signal() => Relay::Failed,
    };
    match relay {
        Relay::Exited(status) => exit_code(status),
        Relay::Failed => {
            end_child_tree(pid);
            FAILURE_EXIT_CODE
        }
    }
}

fn exit_code(status: ExitStatus) -> u8 {
    status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or(FAILURE_EXIT_CODE)
}

async fn relay_output(child: &mut Child, stdout: ChildStdout, pid: u32) -> Relay {
    let copying = copy_output(stdout);
    tokio::pin!(copying);
    tokio::select! {
        copied = &mut copying => {
            if copied.is_err() {
                return Relay::Failed;
            }
            wait_for_child(child).await
        }
        waited = child.wait() => {
            let Ok(status) = waited else { return Relay::Failed };
            match timeout(OUTPUT_DRAIN, &mut copying).await {
                Ok(Err(())) => return Relay::Failed,
                Ok(Ok(())) => {}
                // A process of the group still holds the pipe.
                Err(_) => end_child_tree(pid),
            }
            Relay::Exited(status)
        }
    }
}

async fn wait_for_child(child: &mut Child) -> Relay {
    child.wait().await.map_or(Relay::Failed, Relay::Exited)
}

/// Copies the child's output to the helper's output, chunk by chunk. An error
/// of the write is the only error; the read ends at the end of the pipe.
async fn copy_output(mut pipe: ChildStdout) -> Result<(), ()> {
    let mut output = tokio::io::stdout();
    let mut chunk = [0_u8; COPY_CHUNK_BYTES];
    loop {
        let count = match pipe.read(&mut chunk).await {
            Ok(0) | Err(_) => return Ok(()),
            Ok(count) => count,
        };
        output.write_all(&chunk[..count]).await.map_err(|_| ())?;
        output.flush().await.map_err(|_| ())?;
    }
}

#[cfg(unix)]
fn spawn_shell(command: &str) -> Option<Child> {
    Command::new("/bin/sh")
        .args(["-c", command])
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

/// Git Bash runs the command, as the CLI does on Windows, with no console
/// window.
#[cfg(windows)]
fn spawn_shell(command: &str) -> Option<Child> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("bash.exe")
        .args(["-c", command])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

/// Ends the child's whole process group. A group that is already gone is the
/// state the caller wants.
#[cfg(unix)]
fn end_child_tree(pid: u32) {
    use nix::sys::signal::{Signal, killpg};
    use nix::unistd::Pid;
    if let Ok(raw) = i32::try_from(pid) {
        let _ = killpg(Pid::from_raw(raw), Signal::SIGKILL);
    }
}

#[cfg(windows)]
fn end_child_tree(pid: u32) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // The full path, so no folder on PATH supplies another program.
    let program = std::env::var_os("SystemRoot").map_or_else(
        || std::path::PathBuf::from("taskkill"),
        |root| {
            std::path::Path::new(&root)
                .join("System32")
                .join("taskkill.exe")
        },
    );
    let _ = std::process::Command::new(program)
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Completes when the OS asks the helper to end: `SIGTERM` (how the CLI ends
/// a status line run), `SIGINT`, or `SIGHUP`. A handler that cannot be
/// installed leaves that signal to its default.
#[cfg(unix)]
async fn wait_for_end_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    let kinds = [
        SignalKind::terminate(),
        SignalKind::interrupt(),
        SignalKind::hangup(),
    ];
    let mut signals: Vec<_> = kinds
        .into_iter()
        .filter_map(|kind| signal(kind).ok())
        .collect();
    if signals.is_empty() {
        std::future::pending::<()>().await;
    }
    let waits = signals.iter_mut().map(|signal| Box::pin(signal.recv()));
    futures_util::future::select_all(waits).await;
}

/// Windows has no signal that the CLI sends; only a failed write ends the
/// child.
#[cfg(windows)]
async fn wait_for_end_signal() {
    std::future::pending::<()>().await;
}

#[cfg(test)]
#[path = "status_line.tests.rs"]
mod tests;
