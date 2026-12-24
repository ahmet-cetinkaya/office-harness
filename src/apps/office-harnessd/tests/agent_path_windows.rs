// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(windows)]

//! A path that an agent chooses never makes the office contact another host
//! on Windows. A link to a named pipe stands for a link to a share: any open
//! of it connects to the pipe, and the test holds the other end. These tests
//! make links and map a share of this computer, so they need the rights that
//! the CI runner has.

use std::fs;
use std::os::windows::fs::{symlink_dir, symlink_file};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::time::Duration;

use agent_application::common::interfaces::{FileView, FileViewError};
use agent_application::common::models::{ContentState, LinkTarget};
use agent_domain::services::RelativePath;
use agent_infrastructure::services::{LazyGitRunner, LocalFileView};
use office_harnessd::bridges::{DataFolderGuard, may_open_agent_folders, open_agent_file};
use serde_json::json;
use tempfile::TempDir;
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

const CONTACT_WAIT: Duration = Duration::from_secs(1);
const LINK: &str = "link";

/// The end of a pipe that sees every open of it.
struct Pipe {
    server: NamedPipeServer,
    name: String,
}

impl Pipe {
    fn open(name: &str) -> Self {
        let name = format!("office-test-{name}-{}", std::process::id());
        // An open over the network name of this computer counts as remote,
        // and a pipe refuses remote clients unless it says otherwise.
        let server = ServerOptions::new()
            .reject_remote_clients(false)
            .create(format!(r"\\.\pipe\{name}"))
            .expect("pipe");
        Self { server, name }
    }

    /// The path of the pipe over the network name of this computer.
    fn network_path(&self) -> PathBuf {
        PathBuf::from(format!(r"\\localhost\pipe\{}", self.name))
    }

    fn device_path(&self) -> PathBuf {
        PathBuf::from(format!(r"\\.\pipe\{}", self.name))
    }

    /// Whether anything opened the pipe. A client that already went away
    /// gives an error here, which is a contact too.
    async fn was_opened(&self) -> bool {
        tokio::time::timeout(CONTACT_WAIT, self.server.connect())
            .await
            .is_ok()
    }
}

/// A working folder with a link to `pipe`, over the network name, in it.
fn folder_with_link_to(pipe: &Pipe) -> TempDir {
    folder_with_link(&pipe.network_path())
}

fn folder_with_link(target: &Path) -> TempDir {
    let folder = tempfile::tempdir().expect("working folder");
    symlink_file(target, folder.path().join(LINK)).expect("link");
    folder
}

fn file_view() -> LocalFileView {
    LocalFileView::new(Arc::new(LazyGitRunner::fixed(None)))
}

fn relative(text: &str) -> RelativePath {
    RelativePath::parse_folder("path", text).expect("a relative path")
}

fn may_name_folder(folder: &Path) -> bool {
    let request = json!({ "working_folder": folder });
    may_open_agent_folders(request.as_object().expect("an object"))
}

fn attach(working_folder: &Path, path: &str) -> Result<u64, String> {
    let data = tempfile::tempdir().expect("data folder");
    let guard = DataFolderGuard::open(data.path());
    open_agent_file(working_folder, &guard, path, &str::to_owned).map(|file| file.size)
}

/// Without this, the tests below would pass for a pipe that sees nothing.
#[tokio::test]
async fn control_canonicalize_opens_the_pipe_behind_a_link() {
    let mut seen = Vec::new();
    for form in ["network", "device"] {
        let pipe = Pipe::open(&format!("control-{form}"));
        let target = match form {
            "network" => pipe.network_path(),
            _ => pipe.device_path(),
        };
        let folder = folder_with_link(&target);
        let link = folder.path().join(LINK);
        let answer = link.canonicalize();
        seen.push((pipe.was_opened().await, link.read_link(), answer));
    }

    assert!(seen.iter().all(|(was_opened, ..)| *was_opened), "{seen:#?}");
}

#[tokio::test]
async fn an_attachment_path_does_not_open_what_a_link_leads_to() {
    let pipe = Pipe::open("attachment");
    let folder = folder_with_link_to(&pipe);

    assert!(attach(folder.path(), LINK).is_err());

    assert!(!pipe.was_opened().await);
}

#[tokio::test]
async fn a_folder_field_does_not_open_what_a_link_leads_to() {
    let pipe = Pipe::open("folder");
    let folder = folder_with_link_to(&pipe);

    assert!(!may_name_folder(&folder.path().join(LINK)));
    assert!(!may_name_folder(&folder.path().join(LINK).join("deeper")));

    assert!(!pipe.was_opened().await);
}

#[tokio::test]
async fn the_file_view_does_not_open_what_a_link_leads_to() {
    let pipe = Pipe::open("view");
    let folder = folder_with_link_to(&pipe);
    let view = file_view();

    let listing = view.list(folder.path(), &relative("")).expect("listing");
    let targets: Vec<_> = listing.entries.iter().map(|entry| entry.target).collect();
    assert_eq!(targets, [Some(LinkTarget::Outside)]);
    for refused in [
        view.read(folder.path(), &relative(LINK), true).err(),
        view.list(folder.path(), &relative(LINK)).err(),
        view.check_contained(folder.path(), &relative(LINK)).err(),
    ] {
        assert!(
            matches!(refused, Some(FileViewError::Refused(_))),
            "{refused:?}"
        );
    }

    assert!(!pipe.was_opened().await);
}

#[test]
fn a_link_that_stays_in_the_folder_works_and_a_junction_out_of_it_does_not() {
    let working = tempfile::tempdir().expect("working folder");
    let outside = tempfile::tempdir().expect("outside folder");
    let root = working.path();
    fs::create_dir(root.join("real")).expect("folder");
    fs::write(root.join(r"real\f.txt"), b"abc").expect("file");
    fs::write(outside.path().join("f.txt"), b"x").expect("file");
    symlink_dir("real", root.join("relative")).expect("link");
    symlink_dir("relative", root.join("chain")).expect("link");
    make_junction(
        &root.join("inside"),
        &root.join("real").canonicalize().expect("real"),
    );
    make_junction(&root.join("outside"), outside.path());
    symlink_dir("loop-b", root.join("loop-a")).expect("link");
    symlink_dir("loop-a", root.join("loop-b")).expect("link");

    for link in ["relative", "chain", "inside"] {
        let path = format!("{link}/f.txt");
        assert_eq!(attach(root, &path), Ok(3), "{path}");
        let content = file_view()
            .read(root, &relative(&path), false)
            .expect("content");
        assert_eq!(content.bytes.as_deref(), Some(b"abc".as_slice()), "{path}");
        assert!(may_name_folder(&root.join(link)), "{link}");
    }
    for link in ["outside", "loop-a"] {
        let path = format!("{link}/f.txt");
        assert!(attach(root, &path).is_err(), "{path}");
        assert!(
            file_view().read(root, &relative(&path), false).is_err(),
            "{path}"
        );
    }
    assert!(may_name_folder(&root.join("outside")), "a local folder");
    assert!(
        may_name_folder(&root.join("new-folder")),
        "a missing folder"
    );
}

/// The name of the link says nothing about a secret; the file behind it does.
#[test]
fn a_plainly_named_link_to_a_secret_looking_file_is_secret() {
    let working = tempfile::tempdir().expect("working folder");
    fs::write(working.path().join(".env"), b"TOKEN=abc").expect("file");
    symlink_file(".env", working.path().join("notes")).expect("link");

    let read = |reveal| {
        file_view()
            .read(working.path(), &relative("notes"), reveal)
            .expect("content")
    };
    let (hidden, revealed) = (read(false), read(true));

    assert_eq!((hidden.state, hidden.bytes), (ContentState::Secret, None));
    assert_eq!(revealed.bytes.as_deref(), Some(b"TOKEN=abc".as_slice()));
}

/// `GIT~1` is another name of `.git`; the check must still see through it.
#[test]
fn a_short_name_of_the_git_folder_is_refused_in_the_file_view() {
    let working = tempfile::tempdir().expect("working folder");
    fs::create_dir(working.path().join(".git")).expect("folder");
    fs::write(working.path().join(r".git\config"), b"x").expect("file");

    // Refused as the git folder, or missing where the disk keeps no short names.
    assert!(
        file_view()
            .read(working.path(), &relative("GIT~1/config"), false)
            .is_err()
    );
}

/// The person may put a working folder on a share or a mapped drive; an
/// agent may name neither.
#[test]
fn a_mapped_share_that_the_person_chose_works_and_an_agent_may_not_name_it() {
    let folder = tempfile::tempdir().expect("folder");
    fs::write(folder.path().join("f.txt"), b"abc").expect("file");
    symlink_file("f.txt", folder.path().join(LINK)).expect("link");
    let share = MappedShare::of_the_drive_of(folder.path());
    let on_drive = share.on_mapped_drive(folder.path());
    let on_share = share.on_share(folder.path());

    for root in [&on_drive, &on_share] {
        assert_eq!(attach(root, "f.txt"), Ok(3), "{}", root.display());
        assert_eq!(attach(root, LINK), Ok(3), "{}", root.display());
        let listing = file_view().list(root, &relative("")).expect("listing");
        assert_eq!(listing.entries.len(), 2, "{}", root.display());
        assert!(!may_name_folder(root), "{}", root.display());
    }
    assert_eq!(
        attach(&on_drive, &on_drive.join("f.txt").to_string_lossy()),
        Ok(3)
    );
}

#[test]
fn a_substituted_letter_of_a_local_folder_passes_as_an_agent_folder() {
    const LETTER: &str = "S:";
    let folder = tempfile::tempdir().expect("folder");
    let made = run(Command::new("subst").arg(LETTER).arg(folder.path()));
    assert!(made.status.success(), "{made:?}");

    let passes = may_name_folder(Path::new(r"S:\"));

    let _ = run(Command::new("subst").args([LETTER, "/D"]));
    assert!(passes);
}

fn make_junction(junction: &Path, target: &Path) {
    let target = target.to_string_lossy();
    let made = run(Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(junction)
        .arg(target.trim_start_matches(r"\\?\")));
    assert!(made.status.success(), "{made:?}");
}

fn run(command: &mut Command) -> Output {
    command.output().expect("the program starts")
}

/// The administrator share of a drive of this computer under a letter.
struct MappedShare {
    drive: &'static str,
    share: String,
}

impl MappedShare {
    fn of_the_drive_of(path: &Path) -> Self {
        let text = path.to_string_lossy();
        let drive = "Q:";
        let share = format!(r"\\localhost\{}$", &text[..1]);
        let made = run(Command::new("net").args(["use", drive, &share]));
        assert!(made.status.success(), "net use failed: {made:?}");
        Self { drive, share }
    }

    fn on_mapped_drive(&self, path: &Path) -> PathBuf {
        PathBuf::from(format!("{}{}", self.drive, below_drive(path)))
    }

    fn on_share(&self, path: &Path) -> PathBuf {
        PathBuf::from(format!("{}{}", self.share, below_drive(path)))
    }
}

impl Drop for MappedShare {
    fn drop(&mut self) {
        let _ = Command::new("net")
            .args(["use", self.drive, "/delete", "/y"])
            .output();
    }
}

/// `\folder\file` of `C:\folder\file`.
fn below_drive(path: &Path) -> String {
    path.to_string_lossy()[2..].to_owned()
}
