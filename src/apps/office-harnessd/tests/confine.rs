// SPDX-License-Identifier: AGPL-3.0-or-later

//! The session shim on the real program (0080/FR-002, FR-003, D3). The skip
//! rule of a machine without namespaces is in `support::confine_gate` (D10).

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use office_harnessd::confine::cause::Cause;
use office_harnessd::confine::status_channel::{self, StatusListener};
use tempfile::TempDir;

const PROGRAM: &str = env!("CARGO_BIN_EXE_office-harnessd");
/// Set for the run of this test binary inside a session; it names the data
/// folder.
const INSIDE_VARIABLE: &str = "OFFICE_CONFINE_INSIDE";
const PATHS_VARIABLE: &str = "OFFICE_CONFINE_PRIVATE_PATHS";
const OUTSIDE_PID_VARIABLE: &str = "OFFICE_CONFINE_OUTSIDE_PID";
const TOKEN_VALUE: &str = "token-of-the-test";
const HOOK_TEXT: &str = "settings of this session";
const STARTED: &str = "started";
const WAIT_LIMIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(50);
const CLAIM_HEAD_START: Duration = Duration::from_millis(100);

/// A data folder with a private file, a session's hook file, and a worktree,
/// and the channel on which its shim tells how a session started.
struct Office {
    root: TempDir,
    data_folder: PathBuf,
    status: StatusListener,
}

impl Office {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("root");
        let data_folder = root.path().join("office");
        for folder in ["private", "hooks/session", "bin", "call", "worktrees/agent"] {
            fs::create_dir_all(data_folder.join(folder)).expect("folder");
        }
        for folder in [&data_folder, &data_folder.join("private")] {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).expect("mode");
        }
        fs::write(data_folder.join("private/token"), TOKEN_VALUE).expect("token");
        fs::write(data_folder.join("server.json"), "{}").expect("server file");
        fs::write(self_hook(&data_folder), HOOK_TEXT).expect("hook file");
        let status = StatusListener::bind().expect("status channel");
        Self {
            root,
            data_folder,
            status,
        }
    }

    fn worktree(&self) -> PathBuf {
        self.data_folder.join("worktrees/agent")
    }

    fn session_file(&self, name: &str) -> PathBuf {
        self.data_folder.join("hooks/session").join(name)
    }

    /// `confine` for `program`, started in the worktree, with the pid file
    /// and the status channel of the session.
    fn shim(&self, program: &[&str]) -> Command {
        self.shim_with(&[], program)
    }

    /// As `shim`, with more `options` of the shim.
    fn shim_with(&self, options: &[&str], program: &[&str]) -> Command {
        let mut command = Command::new(PROGRAM);
        command
            .arg("confine")
            .arg("--data-folder")
            .arg(&self.data_folder)
            .arg("--pid-file")
            .arg(self.session_file("pid"))
            .arg("--status-socket")
            .arg(self.status.address())
            .args(options)
            .arg("--")
            .args(program)
            .current_dir(self.worktree())
            .stdin(Stdio::null());
        command
    }

    /// The status that the shim `shim` sent; a status of another process
    /// is not taken. The shim waits until it is read, as the server reads it
    /// while the session starts.
    fn status_of(&self, shim: u32) -> String {
        self.status.receive(shim, WAIT_LIMIT)
    }

    /// Runs a shim to its end: its output and the status it sent.
    fn run_to_end(&self, command: &mut Command) -> (Output, String) {
        let child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("session");
        let status = self.status_of(child.id());
        (child.wait_with_output().expect("session end"), status)
    }
}

fn self_hook(data_folder: &Path) -> PathBuf {
    data_folder.join("hooks/session/settings.json")
}

fn path_text(path: &Path) -> String {
    path.display().to_string()
}

fn text_of(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The checks of `inside_a_session`, by name, from its output.
fn verdicts(output: &Output) -> BTreeMap<String, String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        // The first check line follows the name of the test on its line.
        .filter_map(|line| line.split_once("check ").map(|(_, check)| check))
        .filter_map(|line| line.split_once('='))
        .map(|(name, verdict)| (name.to_owned(), verdict.to_owned()))
        .collect()
}

/// Runs this test binary inside a session to run the checks there.
fn run_checks_inside(office: &Office, private_paths: &[PathBuf]) -> (Output, String) {
    let this_test = env::current_exe().expect("test binary");
    let paths = env::join_paths(private_paths).expect("paths");
    office.run_to_end(
        office
            .shim(&[
                this_test.to_str().expect("utf-8 path"),
                "--exact",
                "inside_a_session",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(INSIDE_VARIABLE, &office.data_folder)
            .env(PATHS_VARIABLE, paths)
            .env(OUTSIDE_PID_VARIABLE, std::process::id().to_string()),
    )
}

fn assert_every_check_passed(output: &Output, expected: &[&str]) {
    let found = verdicts(output);
    for name in expected {
        assert_eq!(
            found.get(*name).map(String::as_str),
            Some("ok"),
            "check {name}: {}",
            text_of(output)
        );
    }
}

const CHECKS: [&str; 12] = [
    "private-folder-empty",
    "token-unreadable",
    "server-file-read-only",
    "hooks-read-only",
    "bin-read-only",
    "call-read-only",
    "own-hook-file-reads",
    "worktree-writable",
    "no-capabilities",
    "first-process-closed",
    "cover-stays",
    "outside-process-hidden",
];

#[test]
fn a_session_reads_nothing_of_the_private_folder_and_keeps_its_worktree() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();

    let copies = office.data_folder.join("private/upgrade-copies");
    fs::create_dir(&copies).expect("copies");
    fs::write(copies.join("20270214T091500Z-before-0.2.0.db"), "copy").expect("copy");

    let (output, status) = run_checks_inside(&office, &[office.data_folder.join("private")]);

    assert!(output.status.success(), "{}", text_of(&output));
    assert_every_check_passed(&output, &CHECKS);
    assert_eq!(status, STARTED);
}

/// 0106/FR-002: a session lists and reads its own instructions file alone and
/// cannot change it, and it sees what the office writes into that file later.
#[test]
fn a_session_reads_its_own_instructions_file_and_no_other() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let folder = office.data_folder.join("instructions");
    fs::create_dir(&folder).expect("instructions folder");
    fs::write(folder.join("own.md"), "text of this session").expect("own file");
    fs::write(folder.join("other.md"), "text of another").expect("other file");
    let script = format!(
        "cd '{}'; ls -A; cat own.md; echo; cat other.md; \
         echo x >> own.md; echo x > made.md; rm -f own.md; mv own.md x.md; ls -A; \
         touch '{worktree}/ready'; \
         until [ -e '{worktree}/changed' ]; do sleep 0.05; done; cat own.md",
        folder.display(),
        worktree = office.worktree().display(),
    );
    let worktree = office.worktree();
    let own_file = folder.join("own.md");
    let writer = thread::spawn(move || {
        wait_for(|| worktree.join("ready").exists());
        let mut file = OpenOptions::new().write(true).open(own_file).expect("file");
        file.write_all(b"new").expect("write");
        file.set_len(3).expect("length");
        fs::write(worktree.join("changed"), "").expect("signal");
    });

    let mut shim = office.shim_with(
        &["--instructions-file", &path_text(&folder.join("own.md"))],
        &["sh", "-c", &script],
    );
    let (output, status) = office.run_to_end(&mut shim);

    writer.join().expect("writer");
    assert_eq!(status, STARTED, "{}", text_of(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "own.md\ntext of this session\nown.md\nnew",
        "{}",
        text_of(&output)
    );
}

#[test]
fn a_session_without_an_instructions_file_sees_an_empty_folder() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let folder = office.data_folder.join("instructions");
    fs::create_dir(&folder).expect("instructions folder");
    fs::write(folder.join("other.md"), "text of another").expect("other file");
    let list = format!("ls -A '{0}'; cat '{0}/other.md'", folder.display());

    let (output, status) = office.run_to_end(&mut office.shim(&["sh", "-c", &list]));

    assert_eq!(status, STARTED, "{}", text_of(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

/// The name counts, so a path or a link cannot open a file elsewhere.
#[test]
fn an_instructions_file_that_is_a_link_does_not_open_in_a_hidden_session() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let folder = office.data_folder.join("instructions");
    fs::create_dir(&folder).expect("instructions folder");
    let link = folder.join("own.md");
    std::os::unix::fs::symlink(office.data_folder.join("private/token"), &link).expect("link");

    let (_, status) = office.run_to_end(&mut office.shim_with(
        &["--instructions-file", &path_text(&link)],
        &["sh", "-c", "true"],
    ));

    assert_ne!(status, STARTED);
}

/// The shim must not wait for the other end of the pipe.
#[test]
fn a_named_pipe_in_place_of_the_instructions_file_is_not_hidden_and_does_not_wait() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let folder = office.data_folder.join("instructions");
    fs::create_dir(&folder).expect("instructions folder");
    let pipe = folder.join("own.md");
    let made = Command::new("mkfifo").arg(&pipe).status().expect("mkfifo");
    assert!(made.success());

    let mut session = office
        .shim_with(
            &["--instructions-file", &path_text(&pipe)],
            &["sh", "-c", "true"],
        )
        .spawn()
        .expect("session");
    let status = office.status_of(session.id());
    let _ = session.kill();
    let _ = session.wait();

    assert_eq!(status, Cause::AliasNotCoverable.name());
}

/// A start that names a file needs the folder of it to call itself hidden.
#[test]
fn an_instructions_file_without_its_folder_is_not_hidden() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let file = office.data_folder.join("instructions/own.md");

    let (_, status) = office.run_to_end(&mut office.shim_with(
        &["--instructions-file", &path_text(&file)],
        &["sh", "-c", "true"],
    ));

    assert_eq!(status, Cause::FolderNotFound.name());
}

/// The folder is reached by three paths: its own, one through a second mount
/// of the data folder, and a mount of the folder alone.
#[test]
fn every_path_to_the_instructions_files_shows_the_own_file_alone() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let folder = office.data_folder.join("instructions");
    fs::create_dir(&folder).expect("instructions folder");
    fs::write(folder.join("own.md"), "own text").expect("own file");
    fs::write(folder.join("other.md"), "text of another").expect("other file");
    let data_alias = office.root.path().join("data-alias");
    let folder_alias = office.root.path().join("folder-alias");
    for alias in [&data_alias, &folder_alias] {
        fs::create_dir(alias).expect("alias");
    }
    let look = format!(
        "for folder in '{}' '{}' '{}'; do cd \"$folder\"; ls -A; cat own.md; echo; \
         cat other.md; echo x >> own.md; done",
        folder.display(),
        data_alias.join("instructions").display(),
        folder_alias.display(),
    );
    // A user namespace of the test's own may bind; the shim runs inside it.
    let bind_and_start = format!(
        "mount --bind '{data}' '{data_alias}' && mount --bind '{folder}' '{folder_alias}' && \
         exec '{PROGRAM}' confine --data-folder '{data}' \
         --instructions-file '{folder}/own.md' -- sh -c \"$1\"",
        data = office.data_folder.display(),
        data_alias = data_alias.display(),
        folder = folder.display(),
        folder_alias = folder_alias.display(),
    );

    let output = Command::new("unshare")
        .args(["-Urm", "sh", "-c", &bind_and_start, "sh", &look])
        .current_dir(office.worktree())
        .stdin(Stdio::null())
        .output()
        .expect("session under the aliases");

    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "own.md\nown text\n".repeat(3),
        "{}",
        text_of(&output)
    );
    assert_eq!(
        fs::read_to_string(folder.join("own.md")).expect("own file"),
        "own text"
    );
}

#[test]
fn a_bind_mounted_path_to_the_data_folder_reads_nothing_either() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let alias = office.root.path().join("alias");
    fs::create_dir(&alias).expect("alias");
    let this_test = env::current_exe().expect("test binary");
    let paths = env::join_paths([office.data_folder.join("private"), alias.join("private")])
        .expect("paths");
    // A user namespace of the test's own may bind; the shim runs inside it.
    let script = format!(
        "mount --bind '{}' '{}' && exec '{}' confine --data-folder '{}' -- \
         '{}' --exact inside_a_session --nocapture --test-threads=1",
        office.data_folder.display(),
        alias.display(),
        PROGRAM,
        office.data_folder.display(),
        this_test.display(),
    );

    let output = Command::new("unshare")
        .args(["-Urm", "sh", "-c", &script])
        .current_dir(office.worktree())
        .env(INSIDE_VARIABLE, &office.data_folder)
        .env(PATHS_VARIABLE, paths)
        .env(OUTSIDE_PID_VARIABLE, std::process::id().to_string())
        .stdin(Stdio::null())
        .output()
        .expect("session under an alias");

    assert!(output.status.success(), "{}", text_of(&output));
    assert_every_check_passed(&output, &["private-folder-empty", "token-unreadable"]);
}

#[test]
fn the_shim_ends_as_the_program_did_and_writes_its_files() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();

    let (output, status) = office.run_to_end(&mut office.shim(&["sh", "-c", "exit 7"]));

    assert_eq!(output.status.code(), Some(7), "{}", text_of(&output));
    assert_eq!(status, STARTED);
    let pid = fs::read_to_string(office.session_file("pid")).expect("pid file");
    assert!(pid.trim().parse::<u32>().is_ok(), "{pid}");
}

#[test]
fn a_session_that_cannot_be_hidden_still_starts_and_names_the_cause() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    fs::remove_file(office.data_folder.join("private/token")).expect("token");
    fs::remove_dir(office.data_folder.join("private")).expect("no private folder");

    // Another process of the user claims the start; it is not the shim, so
    // its claim is not taken (0080/FR-005).
    let address = office.status.address().to_owned();
    let claim = thread::spawn(move || status_channel::send(&address, STARTED));
    // The claim connects long before the shim is up, so it is the first
    // connection that the office sees.
    sleep(CLAIM_HEAD_START);

    let (output, status) =
        office.run_to_end(&mut office.shim(&["sh", "-c", "touch started-unhidden; exit 7"]));

    assert_eq!(output.status.code(), Some(7), "{}", text_of(&output));
    assert!(office.worktree().join("started-unhidden").exists());
    assert_eq!(status, "folder-not-found");
    claim.join().expect("claim");
}

#[test]
fn the_program_gets_no_descriptor_of_the_shim() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();

    let (output, _) = office.run_to_end(&mut office.shim(&["sh", "-c", "exec ls /proc/self/fd"]));

    let descriptors: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    // 3 is the folder that `ls` itself reads.
    assert_eq!(descriptors, ["0", "1", "2", "3"], "{}", text_of(&output));
}

#[test]
fn common_tools_work_in_a_session() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let script = "git init -q . && git status --short && unshare -Urm true && \
                  { ! command -v bwrap >/dev/null || bwrap --unshare-all --dev-bind / / true; } && \
                  ssh -V 2>/dev/null; echo tools-ok";

    let (output, _) = office.run_to_end(&mut office.shim(&["sh", "-c", script]));

    assert!(
        String::from_utf8_lossy(&output.stdout).contains("tools-ok"),
        "{}",
        text_of(&output)
    );
    assert!(output.status.success(), "{}", text_of(&output));
}

#[test]
fn a_stop_from_a_process_reaches_the_program_once() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let script = "trap 'echo term >> stops; exit 0' TERM; echo ready > ready; \
                  while :; do sleep 0.1; done";
    let mut shim = office.shim(&["sh", "-c", script]).spawn().expect("session");
    assert_eq!(office.status_of(shim.id()), STARTED);
    wait_for(|| office.worktree().join("ready").exists());

    kill(pid_of(shim.id()), Signal::SIGTERM).expect("stop");
    let status = wait_with_limit(&mut shim);

    assert!(status.success(), "{status:?}");
    let stops = fs::read_to_string(office.worktree().join("stops")).expect("stops");
    assert_eq!(stops.lines().count(), 1, "{stops}");
}

#[test]
fn a_killed_shim_leaves_no_process_of_the_session() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let mut shim = office
        .shim(&["sh", "-c", "sleep 300 & echo $! > child; wait"])
        .spawn()
        .expect("session");
    assert_eq!(office.status_of(shim.id()), STARTED);
    let first = read_pid(&office.session_file("pid"));
    wait_for(|| !children_of(first).is_empty());
    let program = children_of(first)[0];

    kill(pid_of(shim.id()), Signal::SIGKILL).expect("kill");
    let _ = shim.wait();

    wait_for(|| !Path::new(&format!("/proc/{first}")).exists());
    wait_for(|| !Path::new(&format!("/proc/{program}")).exists());
}

#[test]
fn ctrl_c_reaches_the_program_as_often_as_without_the_shim() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::new();
    let program = "trap 'echo int >> interrupts' INT; echo ready > ready; sleep 2; sleep 2";
    let shim = format!(
        "'{}' confine --data-folder '{}' -- sh -c \"{program}\"",
        PROGRAM,
        office.data_folder.display(),
    );
    let direct = format!("sh -c \"{program}\"");

    let through_the_shim = interrupts_after_ctrl_c(&office, &shim);
    let without_the_shim = interrupts_after_ctrl_c(&office, &direct);

    assert_eq!(through_the_shim, without_the_shim);
    // A shell started with the interrupt ignored cannot catch it; a test run
    // in the background starts so.
    if !interrupt_is_ignored() {
        assert_eq!(through_the_shim, 1);
    }
}

/// Runs `command` on a terminal of its own, types one Ctrl-C once it is
/// ready, and counts the interrupts that its program caught.
fn interrupts_after_ctrl_c(office: &Office, command: &str) -> usize {
    let worktree = office.worktree();
    for file in ["ready", "interrupts"] {
        let _ = fs::remove_file(worktree.join(file));
    }
    let mut terminal = Command::new("script")
        .args(["-qfec", command, "/dev/null"])
        .current_dir(&worktree)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("terminal");
    wait_for(|| worktree.join("ready").exists());
    let mut input = terminal.stdin.take().expect("input");
    input.write_all(b"\x03").expect("ctrl-c");
    let _ = wait_with_limit(&mut terminal);
    fs::read_to_string(worktree.join("interrupts"))
        .unwrap_or_default()
        .lines()
        .count()
}

/// Whether this test process ignores the interrupt, which every program it
/// starts then ignores too.
fn interrupt_is_ignored() -> bool {
    const INTERRUPT_BIT: u64 = 1 << (Signal::SIGINT as u64 - 1);
    fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find_map(|line| line.strip_prefix("SigIgn:"))
        .and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok())
        .is_some_and(|mask| mask & INTERRUPT_BIT != 0)
}

/// Runs the checks when this binary runs inside a session; a normal run of
/// the tests does nothing here.
#[test]
fn inside_a_session() {
    let Ok(data_folder) = env::var(INSIDE_VARIABLE) else {
        return;
    };
    let data_folder = PathBuf::from(data_folder);
    let private_paths: Vec<PathBuf> = env::var_os(PATHS_VARIABLE)
        .map_or_else(Vec::new, |paths| env::split_paths(&paths).collect());
    let outside_pid = env::var(OUTSIDE_PID_VARIABLE).unwrap_or_default();
    let checks: [(&str, bool); 12] = [
        (
            "private-folder-empty",
            private_paths.iter().all(|path| is_empty_folder(path)),
        ),
        (
            "token-unreadable",
            private_paths
                .iter()
                .all(|path| fs::read(path.join("token")).is_err()),
        ),
        (
            "server-file-read-only",
            is_read_only(&data_folder.join("server.json")),
        ),
        (
            "hooks-read-only",
            is_read_only(&data_folder.join("hooks/planted")),
        ),
        (
            "bin-read-only",
            is_read_only(&data_folder.join("bin/planted")),
        ),
        (
            "call-read-only",
            is_read_only(&data_folder.join("call/planted")),
        ),
        (
            "own-hook-file-reads",
            fs::read_to_string(self_hook(&data_folder)).is_ok_and(|text| text == HOOK_TEXT),
        ),
        (
            "worktree-writable",
            fs::write("written-in-the-session", "x").is_ok(),
        ),
        ("no-capabilities", has_no_capabilities()),
        ("first-process-closed", first_process_is_closed()),
        (
            "cover-stays",
            private_paths
                .iter()
                .all(|path| cover_cannot_be_removed(path)),
        ),
        (
            "outside-process-hidden",
            !Path::new(&format!("/proc/{outside_pid}")).exists(),
        ),
    ];
    for (name, passed) in checks {
        let verdict = if passed { "ok" } else { "failed" };
        println!("check {name}={verdict}");
    }
}

fn is_empty_folder(path: &Path) -> bool {
    fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none())
}

fn is_read_only(path: &Path) -> bool {
    let opened = OpenOptions::new().append(true).create(true).open(path);
    matches!(opened, Err(error) if error.kind() == ErrorKind::ReadOnlyFilesystem)
}

/// The program holds no capability and cannot gain one.
fn has_no_capabilities() -> bool {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let value_of = |field: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(field))
            .map(str::trim)
            .map(str::to_owned)
    };
    let sets_empty = ["CapInh:", "CapPrm:", "CapEff:", "CapAmb:"]
        .iter()
        .all(|field| value_of(field).is_some_and(|value| value.trim_start_matches('0').is_empty()));
    sets_empty && value_of("NoNewPrivs:").as_deref() == Some("1")
}

/// The memory, the environment, the open files, and the folders of the first
/// process stay closed, and it cannot be traced.
fn first_process_is_closed() -> bool {
    let opens_fail = ["/proc/1/environ", "/proc/1/mem"]
        .iter()
        .all(|path| File::open(path).is_err());
    let links_fail = ["/proc/1/fd/0", "/proc/1/cwd", "/proc/1/root"]
        .iter()
        .all(|path| fs::read_link(path).is_err());
    let trace_fails = nix::sys::ptrace::attach(Pid::from_raw(1)).is_err();
    opens_fail && links_fail && trace_fails
}

fn cover_cannot_be_removed(path: &Path) -> bool {
    use nix::mount::{MntFlags, umount2};

    umount2(path, MntFlags::empty()).is_err() && umount2(path, MntFlags::MNT_DETACH).is_err()
}

fn pid_of(id: u32) -> Pid {
    Pid::from_raw(i32::try_from(id).expect("pid"))
}

fn read_pid(path: &Path) -> u32 {
    fs::read_to_string(path)
        .expect("pid file")
        .trim()
        .parse()
        .expect("pid")
}

fn children_of(pid: u32) -> Vec<u32> {
    fs::read_to_string(format!("/proc/{pid}/task/{pid}/children"))
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|child| child.parse().ok())
        .collect()
}

fn wait_for(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + WAIT_LIMIT;
    while !condition() {
        assert!(Instant::now() < deadline, "waited too long");
        sleep(POLL);
    }
}

fn wait_with_limit(child: &mut std::process::Child) -> std::process::ExitStatus {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        if let Some(status) = child.try_wait().expect("wait") {
            return status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            panic!("the session did not end");
        }
        sleep(POLL);
    }
}
