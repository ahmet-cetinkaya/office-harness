// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use agent_domain::entities::{Agent, Session};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ExitResult, OfficeAdditions, SessionId};
use kernel::Timestamp;

use super::*;
use crate::common::interfaces::FileViewError;
use crate::test_support::{Office, absolute_folder, agent_in_project, project_named};

const FULL_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// Records the root of every call, and the worktree and path of every
/// comparison, and answers with empty results.
#[derive(Default)]
struct RecordingView {
    roots: Mutex<Vec<PathBuf>>,
    comparisons: Mutex<Vec<(AgentWorktree, Option<String>)>>,
}

impl RecordingView {
    fn record(&self, root: &Path) {
        self.roots.lock().expect("lock").push(root.to_path_buf());
    }

    fn record_comparison(&self, root: &Path, worktree: &AgentWorktree, path: Option<String>) {
        self.record(root);
        self.comparisons
            .lock()
            .expect("lock")
            .push((worktree.clone(), path));
    }

    fn roots(&self) -> Vec<PathBuf> {
        self.roots.lock().expect("lock").clone()
    }

    fn comparisons(&self) -> Vec<(AgentWorktree, Option<String>)> {
        self.comparisons.lock().expect("lock").clone()
    }
}

impl FileView for RecordingView {
    fn list(&self, root: &Path, path: &RelativePath) -> Result<FolderListing, FileViewError> {
        self.record(root);
        Ok(FolderListing {
            root: root.display().to_string(),
            path: path.to_text(),
            entries: Vec::new(),
            more: 0,
            read_at: Timestamp::from_unix_millis(0),
        })
    }

    fn read(&self, _: &Path, _: &RelativePath, _: bool) -> Result<FileContent, FileViewError> {
        Err(FileViewError::Failed("unused".to_owned()))
    }

    fn check_contained(&self, root: &Path, path: &RelativePath) -> Result<(), FileViewError> {
        self.record(root);
        if path.name() == Some("escape") {
            return Err(FileViewError::Refused("outside".to_owned()));
        }
        Ok(())
    }

    fn changes(&self, _: &Path) -> Result<ChangeList, FileViewError> {
        Err(FileViewError::Failed("unused".to_owned()))
    }

    fn diff(&self, _: &Path, _: &DiffRequest) -> Result<FileDiff, FileViewError> {
        Err(FileViewError::Failed("unused".to_owned()))
    }

    fn history(&self, root: &Path, _: u32) -> Result<CommitPage, FileViewError> {
        self.record(root);
        Ok(CommitPage {
            repository: true,
            commits: Vec::new(),
            more: false,
        })
    }

    fn commit(&self, _: &Path, _: &str) -> Result<CommitDetail, FileViewError> {
        Err(FileViewError::Failed("unused".to_owned()))
    }

    fn compare(
        &self,
        root: &Path,
        worktree: &AgentWorktree,
    ) -> Result<BranchComparison, FileViewError> {
        self.record_comparison(root, worktree, None);
        Ok(BranchComparison::NoCommit {
            read_at: Timestamp::from_unix_millis(0),
        })
    }

    fn compare_diff(
        &self,
        root: &Path,
        worktree: &AgentWorktree,
        path: &RelativePath,
        _: bool,
    ) -> Result<FileDiff, FileViewError> {
        self.record_comparison(root, worktree, Some(path.to_text()));
        Err(FileViewError::Failed("unused".to_owned()))
    }
}

fn handler(office: &Office) -> (FileViewHandler, Arc<RecordingView>) {
    let view = Arc::new(RecordingView::default());
    let handler = FileViewHandler::new(
        office.agents.clone(),
        office.projects.clone(),
        office.sessions.clone(),
        view.clone(),
    );
    (handler, view)
}

#[test]
fn an_agent_with_a_working_folder_is_viewed_at_that_folder() {
    let office = Office::new();
    let folder = absolute_folder("work");
    let agent = office.add_agent("Ana", "claude", &folder, AgentStatus::Stopped);
    let (handler, view) = handler(&office);

    handler.list(agent.id, "").expect("list");

    assert_eq!(view.roots(), [folder]);
}

#[test]
fn an_agent_without_a_working_folder_is_viewed_at_its_project_folder() {
    let office = Office::new();
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let agent = agent_in_project("Ana", project.id);
    office.agents.insert(&agent).expect("agent");
    let (handler, view) = handler(&office);

    handler.history(agent.id, 0).expect("history");

    assert_eq!(view.roots(), [project.folder]);
}

/// A session of `agent` that started in `folder` and still runs.
fn run_session(office: &Office, agent: &Agent, folder: &Path) {
    let session = Session::begin(
        SessionId::generate(),
        agent.id,
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(1),
    )
    .with_origin(Some("claude".to_owned()), Some(folder.to_path_buf()));
    office.sessions.insert(&session).expect("session");
}

#[test]
fn a_running_agent_is_viewed_at_the_folder_of_its_session_until_it_ends() {
    let office = Office::new();
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let agent = agent_in_project("Ana", project.id);
    office.agents.insert(&agent).expect("agent");
    let old_folder = absolute_folder("old-site");
    run_session(&office, &agent, &old_folder);
    let (handler, view) = handler(&office);

    handler.list(agent.id, "").expect("while it runs");
    office
        .sessions
        .end_running(
            agent.id,
            &ExitResult::Code(0),
            Timestamp::from_unix_millis(2),
        )
        .expect("end");
    handler.list(agent.id, "").expect("after the end");

    assert_eq!(view.roots(), [old_folder, project.folder]);
}

#[test]
fn an_agent_with_its_own_folder_is_not_viewed_at_the_folder_of_its_session() {
    let office = Office::new();
    let folder = absolute_folder("work");
    let agent = office.add_agent("Ana", "claude", &folder, AgentStatus::Stopped);
    run_session(&office, &agent, &absolute_folder("elsewhere"));
    let (handler, view) = handler(&office);

    handler.list(agent.id, "").expect("list");

    assert_eq!(view.roots(), [folder]);
}

#[test]
fn a_reference_path_is_checked_against_the_root_of_the_agent() {
    let office = Office::new();
    let folder = absolute_folder("work");
    let agent = office.add_agent("Ana", "claude", &folder, AgentStatus::Stopped);
    let (handler, view) = handler(&office);

    handler
        .check_reference_path(agent.id, "src/a.rs")
        .expect("inside");
    let outside = handler
        .check_reference_path(agent.id, "escape")
        .expect_err("outside");
    let malformed = handler
        .check_reference_path(agent.id, "../x")
        .expect_err("parent");

    assert!(
        matches!(outside, ApplicationError::Refused(_)),
        "{outside:?}"
    );
    assert!(
        matches!(malformed, ApplicationError::Invalid(_)),
        "{malformed:?}"
    );
    assert_eq!(view.roots(), [folder.clone(), folder]);
}

#[test]
fn an_unknown_agent_is_not_found() {
    let office = Office::new();
    let (handler, view) = handler(&office);

    let error = handler.list(AgentId::generate(), "").expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)), "{error:?}");
    assert_eq!(view.roots(), Vec::<PathBuf>::new());
}

#[test]
fn a_malformed_input_is_refused_before_the_view_is_asked() {
    let office = Office::new();
    let agent = office.add_agent("Ana", "claude", &absolute_folder("w"), AgentStatus::Stopped);
    let (handler, view) = handler(&office);
    let question = |commit| DiffQuestion {
        path: "a.txt",
        old_path: None,
        commit,
        reveal: false,
    };

    let errors = [
        handler.list(agent.id, "../x").expect_err("parent"),
        handler.read(agent.id, "", false).expect_err("root file"),
        handler
            .diff(
                agent.id,
                &DiffQuestion {
                    old_path: Some("/abs"),
                    ..question(None)
                },
            )
            .expect_err("old path"),
        handler
            .diff(agent.id, &question(Some("HEAD")))
            .expect_err("revision"),
        handler
            .diff(agent.id, &question(Some("--output=x")))
            .expect_err("option"),
        handler
            .diff(agent.id, &question(Some(&FULL_COMMIT.to_uppercase())))
            .expect_err("upper case"),
        handler.commit(agent.id, "abc1234").expect_err("short id"),
        handler.history(agent.id, 1_000_001).expect_err("skip"),
    ];

    for error in errors {
        assert!(matches!(error, ApplicationError::Invalid(_)), "{error:?}");
    }
    assert_eq!(view.roots(), Vec::<PathBuf>::new());
}

#[test]
fn a_view_refusal_keeps_its_code() {
    let error: ApplicationError = FileViewError::Refused("outside".to_owned()).into();
    assert_eq!(error, ApplicationError::Refused("outside".to_owned()));
}

fn worktree_in(folder: &Path) -> AgentWorktree {
    AgentWorktree {
        repository: absolute_folder("repo"),
        base: "main".to_owned(),
        branch: "office-harness/ana".to_owned(),
        folder: folder.to_path_buf(),
    }
}

fn agent_with_worktree(office: &Office, folder: &Path) -> Agent {
    let mut agent = office.add_agent("Ana", "claude", folder, AgentStatus::Stopped);
    office.agents.delete(agent.id).expect("delete");
    agent.worktree = Some(worktree_in(folder));
    office.agents.insert(&agent).expect("insert");
    agent
}

#[test]
fn a_comparison_gets_the_root_and_the_recorded_worktree_unchanged() {
    let office = Office::new();
    let folder = absolute_folder("worktree");
    let agent = agent_with_worktree(&office, &folder);
    let (handler, view) = handler(&office);

    handler.compare(agent.id).expect("compare");
    let _ = handler.compare_diff(agent.id, "src/a.rs", true);

    assert_eq!(view.roots(), [folder.clone(), folder.clone()]);
    assert_eq!(
        view.comparisons(),
        [
            (worktree_in(&folder), None),
            (worktree_in(&folder), Some("src/a.rs".to_owned())),
        ]
    );
}

#[test]
fn an_agent_without_an_own_worktree_is_not_compared() {
    let office = Office::new();
    let agent = office.add_agent("Ana", "claude", &absolute_folder("w"), AgentStatus::Stopped);
    let (handler, view) = handler(&office);

    let errors = [
        handler.compare(agent.id).expect_err("compare"),
        handler
            .compare_diff(agent.id, "a.txt", false)
            .expect_err("diff"),
    ];

    for error in errors {
        assert_eq!(
            error,
            ApplicationError::Invalid("this agent has no own worktree".to_owned())
        );
    }
    assert_eq!(view.roots(), Vec::<PathBuf>::new());
}

#[test]
fn an_unknown_agent_is_not_compared() {
    let office = Office::new();
    let (handler, view) = handler(&office);

    let errors = [
        handler.compare(AgentId::generate()).expect_err("compare"),
        handler
            .compare_diff(AgentId::generate(), "a.txt", false)
            .expect_err("diff"),
    ];

    for error in errors {
        assert!(matches!(error, ApplicationError::NotFound(_)), "{error:?}");
    }
    assert_eq!(view.roots(), Vec::<PathBuf>::new());
}

#[test]
fn a_compared_path_outside_the_root_is_refused_before_the_view_is_asked() {
    let office = Office::new();
    let agent = agent_with_worktree(&office, &absolute_folder("worktree"));
    let (handler, view) = handler(&office);

    for path in ["..", "../x", "/abs", ""] {
        let error = handler.compare_diff(agent.id, path, false).expect_err(path);
        assert!(matches!(error, ApplicationError::Invalid(_)), "{error:?}");
    }
    assert_eq!(view.roots(), Vec::<PathBuf>::new());
}

#[test]
fn an_archived_agent_gets_no_commit_and_the_view_is_not_asked() {
    let office = Office::new();
    let agent = office.add_agent("Ana", "claude", &absolute_folder("w"), AgentStatus::Stopped);
    office.agents.archive(agent.id);
    let (handler, view) = handler(&office);

    let error = handler.commit(agent.id, FULL_COMMIT).expect_err("archived");

    assert_eq!(
        error,
        ApplicationError::Archived("Ana is archived; restore it first".to_owned())
    );
    assert_eq!(view.roots(), Vec::<PathBuf>::new());
}
