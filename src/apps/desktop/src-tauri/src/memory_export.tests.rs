// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::VecDeque;
use std::sync::Mutex;

use tempfile::TempDir;

use super::*;

/// An office that answers from a script, in order, and keeps every request.
struct ScriptedOffice {
    answers: Mutex<VecDeque<Value>>,
    sent: Mutex<Vec<Value>>,
}

impl ScriptedOffice {
    fn answering(answers: impl IntoIterator<Item = Value>) -> Self {
        Self {
            answers: Mutex::new(answers.into_iter().collect()),
            sent: Mutex::new(Vec::new()),
        }
    }
}

impl OfficeRequests for ScriptedOffice {
    fn send(
        &self,
        kind: &str,
        fields: Value,
    ) -> impl Future<Output = Result<Value, ApiError>> + Send {
        assert_eq!(kind, MEMORY_EXPORT);
        self.sent.lock().expect("sent").push(fields);
        let answer = self.answers.lock().expect("answers").pop_front();
        std::future::ready(Ok(answer.expect("an answer for each request")))
    }
}

fn page(name: &str, next: Option<&str>, revision: u64) -> Value {
    json!({
        "folder_name": "team-1-2026-12-27",
        "files": [{ "name": name, "text": format!("# {name}\n") }],
        "next": next,
        "revision": revision,
    })
}

fn scope() -> Value {
    json!({ "kind": "team", "id": "team-1" })
}

fn export_of(names: &[&str]) -> MemoryExport {
    let files = names.iter().map(|name| ExportedFile {
        name: (*name).to_owned(),
        text: format!("text of {name}"),
    });
    MemoryExport {
        folder_name: "team-1-2026-12-27".to_owned(),
        files: files.collect(),
    }
}

fn names_in(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).expect("folder");
    let mut names: Vec<String> = entries
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .into_string()
                .expect("name")
        })
        .collect();
    names.sort();
    names
}

/// A folder to write into, and a data folder beside it.
fn folders() -> (TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("root");
    let (target, data) = (root.path().join("target"), root.path().join("data"));
    fs::create_dir(&target).expect("target");
    fs::create_dir(&data).expect("data");
    (root, target, data)
}

#[tokio::test]
async fn the_pages_are_joined_and_each_asks_from_the_one_before() {
    let office = ScriptedOffice::answering([page("a.md", Some("a"), 4), page("b.md", None, 4)]);

    let export = download(&office, &scope()).await.expect("export");

    assert_eq!(export.file_count(), 2);
    assert_eq!(
        *office.sent.lock().expect("sent"),
        [
            json!({ "scope": scope() }),
            json!({ "scope": scope(), "after": "a" })
        ]
    );
}

#[tokio::test]
async fn a_memory_that_changed_between_two_pages_is_read_again() {
    let office = ScriptedOffice::answering([
        page("old.md", Some("a"), 4),
        page("b.md", None, 5),
        page("new.md", None, 5),
    ]);

    let export = download(&office, &scope()).await.expect("export");

    assert_eq!(export.files[0].name, "new.md");
    assert_eq!(export.file_count(), 1);
}

#[tokio::test]
async fn a_memory_that_never_rests_and_an_empty_one_are_refused() {
    let restless =
        (0..MAX_READINGS).flat_map(|_| [page("a.md", Some("a"), 1), page("b.md", None, 2)]);
    let error = download(&ScriptedOffice::answering(restless), &scope())
        .await
        .expect_err("restless");
    assert!(error.message.contains("changes at the moment"));

    let empty = json!({ "folder_name": "x", "files": [], "next": null, "revision": 0 });
    let error = download(&ScriptedOffice::answering([empty]), &scope())
        .await
        .expect_err("empty");
    assert!(error.message.contains("no active entry"));
}

#[test]
fn twenty_entries_become_twenty_files_in_a_new_folder() {
    let (_root, target, data) = folders();
    let names: Vec<String> = (0..20).map(|number| format!("{number}-fact.md")).collect();
    let export = export_of(&names.iter().map(String::as_str).collect::<Vec<_>>());

    let folder = write(&export, &target, &data).expect("written");

    assert_eq!(names_in(&folder).len(), 20);
    let text = fs::read_to_string(folder.join("7-fact.md")).expect("file");
    assert_eq!(text, "text of 7-fact.md");
}

#[test]
fn a_second_export_of_the_day_gets_its_own_folder_and_replaces_nothing() {
    let (_root, target, data) = folders();
    let first = write(&export_of(&["a.md"]), &target, &data).expect("first");
    fs::write(first.join("a.md"), "changed by the person").expect("change");

    let second = write(&export_of(&["a.md"]), &target, &data).expect("second");

    assert_eq!(
        names_in(&target),
        ["team-1-2026-12-27", "team-1-2026-12-27-2"]
    );
    assert!(second.ends_with("team-1-2026-12-27-2"));
    let kept = fs::read_to_string(first.join("a.md")).expect("kept");
    assert_eq!(kept, "changed by the person");
}

#[test]
fn a_write_that_fails_leaves_no_file_and_no_folder() {
    let (_root, target, data) = folders();

    // The third name is taken by the first file, so its write fails.
    let error = write(&export_of(&["a.md", "b.md", "a.md"]), &target, &data).expect_err("taken");

    assert!(matches!(error, MemoryExportError::Write(_)));
    assert_eq!(names_in(&target), [] as [String; 0]);
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written_is_refused() {
    use std::os::unix::fs::PermissionsExt;

    let (_root, target, data) = folders();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o500)).expect("closed");
    if fs::write(target.join("probe"), "").is_ok() {
        return; // The super user writes everywhere.
    }

    let error = write(&export_of(&["a.md"]), &target, &data).expect_err("closed");

    assert!(matches!(error, MemoryExportError::Write(_)));
    assert_eq!(names_in(&target), [] as [String; 0]);
}

#[test]
fn a_name_that_leads_elsewhere_writes_nothing() {
    let (root, target, data) = folders();
    for name in [
        "../out.md",
        "/tmp/out.md",
        "a/b.md",
        "..",
        "",
        "a\\b.md",
        "C:x.md",
    ] {
        let error = write(&export_of(&["a.md", name]), &target, &data).expect_err(name);
        assert!(matches!(error, MemoryExportError::BadName(_)), "{name}");
    }
    let mut export = export_of(&["a.md"]);
    export.folder_name = "../elsewhere".to_owned();
    assert!(write(&export, &target, &data).is_err());
    assert_eq!(names_in(&target), [] as [String; 0]);
    assert_eq!(names_in(root.path()), ["data", "target"]);
}

#[test]
fn the_data_folder_of_the_server_holds_no_export() {
    let (_root, _target, data) = folders();
    let error = write(&export_of(&["a.md"]), &data, &data).expect_err("inside");
    assert!(matches!(error, MemoryExportError::InsideDataFolder));
    assert_eq!(names_in(&data), [] as [String; 0]);
}
