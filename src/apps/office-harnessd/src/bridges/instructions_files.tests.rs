// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use kernel::StreamRedactor;

use super::*;

const NO_NAMES: [&str; 0] = [];
const VALUE: &str = "hq7Lm29xZpa1";
const PLACEHOLDER: &str = "[secret API_KEY]";

/// Knows the one value, as the office does once the secret is saved.
struct KnowsTheValue;

impl TextRedactor for KnowsTheValue {
    fn redact_text(&self, text: &str) -> String {
        text.replace(VALUE, PLACEHOLDER)
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        kernel::NoRedaction.stream()
    }
}

struct Fixture {
    root: tempfile::TempDir,
    files: InstructionsFiles,
}

impl Fixture {
    fn new() -> Self {
        Self::knowing(Arc::new(kernel::NoRedaction))
    }

    fn knowing(redactor: Arc<dyn TextRedactor>) -> Self {
        let root = tempfile::tempdir().expect("folder");
        let config = crate::config::Config::at(root.path().join("office"));
        let log = crate::bootstrap::open_log(&config).expect("log");
        let files = InstructionsFiles::new(
            root.path().join("instructions"),
            BriefingTextGate::new(redactor),
            log,
        );
        Self { root, files }
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.root.path().join("instructions"))
            .expect("the folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn text_of(&self, session_id: &str) -> String {
        fs::read_to_string(self.files.path_of(session_id)).expect("file")
    }
}

#[test]
fn a_file_holds_the_text_until_the_session_of_the_agent_ends() {
    let fixture = Fixture::new();
    let (ana, bo) = (AgentId::generate(), AgentId::generate());
    fixture
        .files
        .write(ana, "one", "You are Ana.")
        .expect("file");
    fixture.files.write(bo, "two", "You are Bo.").expect("file");
    assert_eq!(fixture.text_of("one"), "You are Ana.");

    fixture.files.end(ana);

    assert_eq!(fixture.names(), ["two.md"]);
    fixture.files.end_all();
    assert_eq!(fixture.names(), NO_NAMES);
}

#[test]
fn a_later_start_of_the_agent_removes_the_file_of_the_session_before() {
    let fixture = Fixture::new();
    let agent = AgentId::generate();
    fixture.files.write(agent, "one", "text").expect("file");
    fixture.files.write(agent, "two", "text").expect("file");
    assert_eq!(fixture.names(), ["two.md"]);
    let own = fixture.files.path_of("two");
    assert_eq!(fixture.files.file_of_start(agent, "two"), Some(own));

    // The next start passes no file.
    assert_eq!(fixture.files.file_of_start(agent, "three"), None);

    assert_eq!(fixture.names(), NO_NAMES);
}

#[test]
fn a_server_start_removes_what_an_earlier_server_left() {
    let fixture = Fixture::new();
    let folder = fixture.root.path().join("instructions");
    fs::create_dir(&folder).expect("folder");
    for name in ["old.md", "old.md.new"] {
        fs::write(folder.join(name), "text").expect("file");
    }

    fixture.files.sweep_stale();

    assert_eq!(fixture.names(), NO_NAMES);
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_folder_and_a_file() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    fixture
        .files
        .write(AgentId::generate(), "one", "text")
        .expect("file");

    let file = fixture.files.path_of("one");
    for (path, mode) in [(file.parent().expect("folder"), 0o700), (&*file, 0o600)] {
        let metadata = fs::metadata(path).expect("metadata");
        assert_eq!(metadata.permissions().mode() & 0o777, mode, "{path:?}");
    }
}

/// The text was built before the secret was saved, so it still holds the
/// value; the write replaces it.
#[test]
fn a_secret_saved_after_the_text_was_built_does_not_reach_the_file() {
    let fixture = Fixture::knowing(Arc::new(KnowsTheValue));

    fixture
        .files
        .write(AgentId::generate(), "one", &format!("Use {VALUE}."))
        .expect("file");

    assert_eq!(fixture.text_of("one"), format!("Use {PLACEHOLDER}."));
}

/// A hidden session sees the very file that it started with, so the file must
/// stay the same one.
#[cfg(unix)]
#[test]
fn a_value_leaves_a_running_file_in_place_and_comes_back_when_the_change_stops() {
    use std::os::unix::fs::MetadataExt;

    let fixture = Fixture::new();
    let before = format!("Use {VALUE} for the long build that runs at night.");
    fixture
        .files
        .write(AgentId::generate(), "one", &before)
        .expect("file");
    let inode = || fs::metadata(fixture.files.path_of("one")).map(|metadata| metadata.ino());
    let first = inode().expect("inode");

    let earlier = fixture
        .files
        .replace_values(&KnowsTheValue)
        .expect("replaced");

    assert_eq!(fixture.text_of("one"), before.replace(VALUE, PLACEHOLDER));
    assert_eq!(inode().expect("inode"), first);
    fixture.files.restore(earlier);
    assert_eq!(fixture.text_of("one"), before);
}

/// A running file that cannot be written stops the change of the secret, and
/// the other files keep their text.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_written_fails_the_change_and_no_other_file_changes() {
    let fixture = Fixture::new();
    let text = format!("Use {VALUE}.");
    for session in ["one", "two", "three"] {
        fixture
            .files
            .write(AgentId::generate(), session, &text)
            .expect("file");
    }
    let target = fixture.root.path().join("elsewhere");
    fs::write(&target, "mine").expect("target");
    let linked = fixture.files.path_of("two");
    fs::remove_file(&linked).expect("removed");
    std::os::unix::fs::symlink(&target, &linked).expect("link");

    let failure = fixture.files.replace_values(&KnowsTheValue).err();

    assert!(failure.is_some_and(|reason| !reason.contains(VALUE)));
    assert_eq!(fixture.text_of("one"), text);
    assert_eq!(fixture.text_of("three"), text);
    assert_eq!(fs::read_to_string(&target).expect("target"), "mine");
}

/// A write to a named pipe waits for a reader, and the whole office would
/// wait with it. With a reader it opens at once and is no file either.
#[cfg(unix)]
#[test]
fn a_named_pipe_in_place_of_a_file_fails_the_change_at_once() {
    use std::os::unix::fs::OpenOptionsExt;

    let fixture = Fixture::new();
    let text = format!("Use {VALUE}.");
    fixture
        .files
        .write(AgentId::generate(), "one", &text)
        .expect("file");
    let pipe = fixture.files.path_of("one");
    fs::remove_file(&pipe).expect("removed");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.expect("mkfifo").success());

    assert!(fixture.files.replace_values(&KnowsTheValue).is_err());

    let _reader = fs::OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NONBLOCK)
        .open(&pipe)
        .expect("reader");
    assert!(fixture.files.replace_values(&KnowsTheValue).is_err());
}

#[test]
fn a_file_that_cannot_be_made_is_an_error_and_leaves_nothing() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("instructions"), "no folder").expect("file");

    let written = fixture.files.write(AgentId::generate(), "one", "text");

    assert!(written.is_err());
    assert_eq!(
        fixture.files.file_of_start(AgentId::generate(), "one"),
        None
    );
}
