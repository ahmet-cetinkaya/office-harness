// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Duration;

use agent_application::common::models::{ChangeKind, ChangedFile};
use agent_domain::services::MAX_CHANGED_FILES;

use super::*;
use crate::services::file_view_fixture::{Repo, WorktreeLink, runner};
use crate::services::git_runner::parse_version;

const AGENT_BRANCH: &str = "office-harness/ana";
const BASE: &str = "main";
const TRIALS: usize = 20;
const REFERENCE_TRIALS: usize = 10;
const MISSING_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
/// `worktree add --relative-paths` came with git 2.48.
const RELATIVE_PATHS_VERSION: (u32, u32) = (2, 48);

/// A repository with one commit on `main` and the agent's worktree made
/// from it, as the office makes one.
struct Office {
    repo: Repo,
    worktree: AgentWorktree,
}

impl Office {
    fn new() -> Self {
        Self::with_link(WorktreeLink::Absolute)
    }

    fn with_link(link: WorktreeLink) -> Self {
        Self::with_start(&[], link)
    }

    /// The first commit holds `start.txt` and `files`.
    fn with_start(files: &[(&str, &str)], link: WorktreeLink) -> Self {
        let repo = Repo::new();
        repo.write("start.txt", "start\n");
        for (path, content) in files {
            repo.write(path, content);
        }
        repo.commit_all("start");
        let worktree = repo.linked_worktree(AGENT_BRANCH, BASE, "agent", link);
        Self { repo, worktree }
    }

    fn compare(&self) -> Result<BranchComparison, FileViewError> {
        self.compare_at(&self.worktree.folder)
    }

    fn compare_at(&self, root: &Path) -> Result<BranchComparison, FileViewError> {
        GitCompare::new(self.repo.lazy_runner()).compare(root, &self.worktree)
    }

    fn compared(&self) -> Compared {
        match self.compare().expect("compared") {
            BranchComparison::Compared(compared) => compared,
            state => panic!("not compared: {state:?}"),
        }
    }

    /// Commits one new file in the agent's worktree.
    fn agent_commit(&self, name: &str) {
        self.commit_in(&self.worktree.folder, name);
    }

    /// Commits one new file on `main`.
    fn base_commit(&self, name: &str) {
        self.commit_in(&self.repo.work, name);
    }

    fn commit_in(&self, folder: &Path, name: &str) {
        let file = folder.join(name);
        fs::create_dir_all(file.parent().expect("a parent")).expect("folders");
        fs::write(&file, format!("{name}\n")).expect("file");
        self.repo.git_at(folder, &["add", "--all"]);
        self.repo.git_at(folder, &["commit", "--quiet", "-m", name]);
    }

    /// Writes `files` in the agent's worktree and commits all changes.
    fn agent_commit_files(&self, files: &[(&str, &str)], message: &str) {
        for (path, content) in files {
            let file = self.worktree.folder.join(path);
            fs::create_dir_all(file.parent().expect("a parent")).expect("folders");
            fs::write(file, content).expect("file");
        }
        self.agent(&["add", "--all"]);
        self.agent(&["commit", "--quiet", "--allow-empty", "-m", message]);
    }

    /// Every changed record of the comparison at `root`, before the cap.
    fn full_list(&self, root: &Path) -> Vec<RawRecord> {
        let compare = GitCompare::new(self.repo.lazy_runner());
        let comparer = compare.open(root, &self.worktree).expect("opened");
        let Reading::Ready(points) = comparer.points().expect("points") else {
            panic!("no comparison");
        };
        comparer.changed_records(&points).expect("records")
    }

    fn agent(&self, arguments: &[&str]) -> String {
        self.repo.git_at(&self.worktree.folder, arguments)
    }

    fn id_of(&self, revision: &str) -> String {
        self.repo.git(&["rev-parse", revision]).trim().to_owned()
    }

    fn with_base(mut self, base: &str) -> Self {
        base.clone_into(&mut self.worktree.base);
        self
    }
}

fn counts(compared: &Compared) -> (usize, bool, usize, bool) {
    (
        compared.ahead.count,
        compared.ahead.is_more,
        compared.behind.count,
        compared.behind.is_more,
    )
}

fn assert_failed(answer: Result<BranchComparison, FileViewError>, reason: &str) {
    match answer {
        Err(FileViewError::Failed(text)) => assert!(text.contains(reason), "{text}"),
        other => panic!("not a failure with {reason:?}: {other:?}"),
    }
}

fn is_base_missing(answer: &BranchComparison) -> bool {
    matches!(answer, BranchComparison::BaseMissing { .. })
}

#[test]
fn a_branch_three_ahead_and_two_behind_counts_so() {
    let office = Office::new();
    let start = office.id_of(BASE);
    for name in ["a.txt", "b.txt", "c.txt"] {
        office.agent_commit(name);
    }
    office.base_commit("main-1.txt");
    office.base_commit("main-2.txt");

    let compared = office.compared();

    assert_eq!(counts(&compared), (3, false, 2, false));
    assert_eq!(compared.base, BASE);
    assert_eq!(compared.base_kind, BaseKind::Branch);
    assert_eq!(compared.tip, ComparedTip::Branch(AGENT_BRANCH.to_owned()));
    assert_eq!(compared.agent_branch, AGENT_BRANCH);
    assert!(compared.tip_is_agent_branch);
    assert_eq!(compared.merge_base, start);
    assert!(!compared.merge_base_ambiguous);
}

#[test]
fn a_tip_at_the_base_counts_nothing_until_the_agent_commits() {
    let office = Office::new();

    for _ in 0..TRIALS {
        assert_eq!(counts(&office.compared()), (0, false, 0, false));
    }
    office.agent_commit("a.txt");

    assert_eq!(counts(&office.compared()), (1, false, 0, false));
}

#[test]
fn a_deleted_base_branch_is_missing() {
    let office = Office::new();
    office.repo.git(&["checkout", "--quiet", "--detach"]);
    office.repo.git(&["branch", "--quiet", "-D", BASE]);

    let answer = office.compare().expect("an answer");

    assert_eq!(
        answer,
        BranchComparison::BaseMissing {
            base: BASE.to_owned(),
            base_kind: BaseKind::Branch,
            read_at: read_at(&answer),
        }
    );
}

#[test]
fn a_renamed_base_branch_is_missing() {
    let office = Office::new();
    office.repo.git(&["branch", "-m", BASE, "trunk"]);

    assert!(is_base_missing(&office.compare().expect("an answer")));
}

#[test]
fn a_base_commit_the_repository_lacks_is_missing() {
    let office = Office::new().with_base(MISSING_COMMIT);

    let answer = office.compare().expect("an answer");

    assert_eq!(
        answer,
        BranchComparison::BaseMissing {
            base: MISSING_COMMIT.to_owned(),
            base_kind: BaseKind::Commit,
            read_at: read_at(&answer),
        }
    );
}

#[test]
fn a_base_commit_that_exists_is_compared_by_its_id() {
    let office = Office::new();
    let start = office.id_of(BASE);
    let office = office.with_base(&start);
    office.agent_commit("a.txt");

    let compared = office.compared();

    assert_eq!(compared.base_kind, BaseKind::Commit);
    assert_eq!(counts(&compared), (1, false, 0, false));
}

#[test]
fn unrelated_histories_share_nothing() {
    let office = Office::new().with_base("other");
    office
        .repo
        .git(&["checkout", "--quiet", "--orphan", "other"]);
    office.repo.commit_all("other start");

    assert!(matches!(
        office.compare().expect("an answer"),
        BranchComparison::NoSharedHistory { .. }
    ));
}

#[test]
fn a_checkout_with_no_commit_says_so_before_a_missing_base() {
    let office = Office::new().with_base("gone");
    office.agent(&["checkout", "--quiet", "--orphan", "fresh"]);

    assert!(matches!(
        office.compare().expect("an answer"),
        BranchComparison::NoCommit { .. }
    ));
}

/// Unix only: the `file://` address below is built from a Unix path.
#[cfg(unix)]
#[test]
fn a_shallow_copy_that_lacks_the_merge_base_shares_nothing() {
    let source = Office::new();
    source.agent_commit("a.txt");
    source.base_commit("b.txt");
    let url = format!("file://{}", source.repo.work.display());
    let shallow = source.repo.temp_path.join("shallow");
    let shallow_text = shallow.display().to_string();
    source.repo.git(&[
        "-c",
        "protocol.file.allow=always",
        "clone",
        "--quiet",
        "--depth=1",
        "--no-single-branch",
        &url,
        &shallow_text,
    ]);
    let folder = source.repo.temp_path.join("shallow-agent");
    let folder_text = folder.display().to_string();
    let remote_branch = format!("origin/{AGENT_BRANCH}");
    source.repo.git_at(
        &shallow,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            AGENT_BRANCH,
            &folder_text,
            &remote_branch,
        ],
    );
    let worktree = AgentWorktree {
        repository: shallow,
        base: BASE.to_owned(),
        branch: AGENT_BRANCH.to_owned(),
        folder: folder.clone(),
    };

    let answer = GitCompare::new(source.repo.lazy_runner()).compare(&folder, &worktree);

    assert!(
        matches!(answer, Ok(BranchComparison::NoSharedHistory { .. })),
        "{answer:?}"
    );
}

#[test]
fn a_root_in_a_nested_repository_is_not_the_worktree() {
    let office = Office::new();
    let nested = office.worktree.folder.join("nested");
    fs::create_dir_all(&nested).expect("nested");
    office.repo.git_at(&nested, &["init", "--quiet"]);

    assert_failed(office.compare_at(&nested), NOT_THE_WORKTREE);
}

#[test]
fn a_git_file_that_points_at_another_repository_is_not_the_worktree() {
    let office = Office::new();
    let other = Repo::new();
    other.commit_all("other");
    let link = format!("gitdir: {}\n", other.work.join(DOT_GIT).display());
    fs::write(office.worktree.folder.join(DOT_GIT), link).expect("link");

    assert_failed(office.compare(), NOT_THE_WORKTREE);
}

#[test]
fn a_git_file_that_points_at_the_main_git_data_is_not_the_worktree() {
    let office = Office::new();
    let link = format!("gitdir: {}\n", office.repo.work.join(DOT_GIT).display());
    fs::write(office.worktree.folder.join(DOT_GIT), link).expect("link");

    assert_failed(office.compare(), NOT_THE_WORKTREE);
}

#[test]
fn a_git_file_that_points_at_another_agents_worktree_is_not_the_worktree() {
    let office = Office::new();
    let other =
        office
            .repo
            .linked_worktree("office-harness/bo", BASE, "bo", WorktreeLink::Absolute);
    let other_git = fs::read_to_string(other.folder.join(DOT_GIT)).expect("link");
    fs::write(office.worktree.folder.join(DOT_GIT), other_git).expect("link");

    assert_failed(office.compare(), NOT_THE_WORKTREE);
}

#[test]
fn a_deleted_worktree_is_a_failure() {
    let office = Office::new();
    fs::remove_dir_all(&office.worktree.folder).expect("removed");

    assert_failed(office.compare(), NOT_THE_WORKTREE);
}

#[test]
fn a_worktree_linked_with_relative_paths_is_compared() {
    let probe = Repo::new();
    let version = parse_version(&probe.git(&["version"])).expect("a version");
    if version < RELATIVE_PATHS_VERSION {
        eprintln!("skipped: git {version:?} cannot link a worktree with relative paths");
        return;
    }
    let office = Office::with_link(WorktreeLink::Relative);
    for name in ["a.txt", "b.txt", "c.txt"] {
        office.agent_commit(name);
    }
    office.base_commit("main-1.txt");
    office.base_commit("main-2.txt");

    assert_eq!(counts(&office.compared()), (3, false, 2, false));
}

#[test]
fn a_criss_cross_merge_has_more_than_one_merge_base() {
    let office = Office::new();
    office.agent_commit("a.txt");
    office.base_commit("b.txt");
    let agent_tip = office.id_of(AGENT_BRANCH);
    let base_tip = office.id_of(BASE);
    office.agent(&["merge", "--quiet", "--no-edit", &base_tip]);
    office
        .repo
        .git(&["merge", "--quiet", "--no-edit", &agent_tip]);

    assert!(office.compared().merge_base_ambiguous);
}

#[test]
fn a_base_merged_into_the_branch_counts_only_later_base_commits() {
    let office = Office::new();
    office.agent_commit("a.txt");
    office.base_commit("b.txt");
    office.agent(&["merge", "--quiet", "--no-edit", BASE]);
    let merged = office.id_of(BASE);

    let compared = office.compared();
    assert_eq!(compared.merge_base, merged);
    assert_eq!(compared.behind.count, 0);

    office.base_commit("c.txt");
    assert_eq!(office.compared().behind.count, 1);
}

#[test]
fn another_branch_or_a_detached_commit_is_named_as_the_tip() {
    let office = Office::new();
    office.agent(&["switch", "--quiet", "-c", "elsewhere"]);

    let compared = office.compared();
    assert_eq!(compared.tip, ComparedTip::Branch("elsewhere".to_owned()));
    assert!(!compared.tip_is_agent_branch);

    office.agent(&["switch", "--quiet", "--detach"]);
    let tip = office.agent(&["rev-parse", "HEAD"]).trim().to_owned();

    let compared = office.compared();
    assert_eq!(compared.tip, ComparedTip::Detached(tip));
    assert!(!compared.tip_is_agent_branch);
}

#[test]
fn a_tag_or_a_remote_branch_named_as_the_base_loses_to_the_local_branch() {
    let office = Office::new();
    office.agent_commit("a.txt");
    office.repo.git(&["tag", BASE, AGENT_BRANCH]);
    let remote_base = format!("refs/remotes/origin/{BASE}");
    office.repo.git(&["update-ref", &remote_base, AGENT_BRANCH]);

    for _ in 0..REFERENCE_TRIALS {
        assert_eq!(counts(&office.compared()), (1, false, 0, false));
    }
}

#[test]
fn a_base_that_reads_as_an_option_or_an_expression_runs_as_a_name_only() {
    let office = Office::new();
    let start = office.id_of(BASE);
    office
        .repo
        .git(&["update-ref", "refs/heads/--output=x", &start]);
    let written = |office: &Office| {
        office.repo.work.join("x").exists() || office.worktree.folder.join("x").exists()
    };

    let office = office.with_base("--output=x");
    assert!(matches!(
        office.compare().expect("an answer"),
        BranchComparison::Compared(_)
    ));
    assert!(!written(&office));

    office
        .repo
        .git(&["update-ref", "-d", "refs/heads/--output=x"]);
    let mut office = office;
    for base in ["--output=x", "a b", "main~1", "a..b", "@{-1}"] {
        office = office.with_base(base);
        assert!(is_base_missing(&office.compare().expect(base)), "{base}");
        assert!(!written(&office), "{base}");
    }
}

#[test]
fn counts_above_ten_thousand_are_capped_and_marked() {
    let office = Office::new();
    let start = office.id_of(BASE);
    empty_commits(&office.repo, "far", &start, COUNT_CAP + 1);
    empty_commits(&office.repo, "exact", &start, COUNT_CAP);

    let office = office.with_base("far");
    assert_eq!(counts(&office.compared()), (0, false, COUNT_CAP, true));
    let office = office.with_base("exact");
    assert_eq!(counts(&office.compared()), (0, false, COUNT_CAP, false));
}

#[test]
fn a_file_named_as_the_count_range_changes_no_count() {
    let office = Office::new();
    office.agent_commit("a.txt");
    let range = format!("{}..{}", office.id_of(BASE), office.id_of(AGENT_BRANCH));
    fs::write(office.worktree.folder.join(&range), "x").expect("file");

    assert_eq!(counts(&office.compared()), (1, false, 0, false));
}

#[test]
fn a_replace_reference_does_not_hide_the_agents_work() {
    let office = Office::new();
    office.agent_commit("a.txt");
    let tip = office.id_of(AGENT_BRANCH);
    let base = office.id_of(BASE);
    office.repo.git(&["replace", &tip, &base]);

    let compared = office.compared();
    assert_eq!(counts(&compared), (1, false, 0, false));
    assert_eq!(listed(&compared), [("a.txt", ChangeKind::Added, None)]);
}

/// Grafts are not replace references: `--no-replace-objects` leaves them
/// on (git 2.56), so a graft the agent writes changes the comparison, a
/// known limit as moving the base branch is. Here the graft cuts the
/// history, and git's notice about the deprecated file is the error.
#[test]
fn a_graft_is_still_honored() {
    let office = Office::new();
    office.agent_commit("a.txt");
    office.agent_commit("b.txt");
    let tip = office.id_of(AGENT_BRANCH);
    let common = office.repo.git(&["rev-parse", "--git-common-dir"]);
    let grafts = office.repo.work.join(common.trim()).join("info/grafts");
    fs::create_dir_all(grafts.parent().expect("info")).expect("info");
    fs::write(&grafts, format!("{tip}\n")).expect("grafts");

    assert_failed(office.compare(), "grafts");
}

#[test]
fn a_timeout_is_a_failure_not_a_state() {
    let office = Office::new();
    let slow = runner(&office.repo.home).with_timeouts(Duration::ZERO, Duration::ZERO);
    let compare = GitCompare::new(Arc::new(LazyGitRunner::fixed(Some(slow))));

    let answer = compare.compare(&office.worktree.folder, &office.worktree);

    assert!(
        matches!(answer, Err(FileViewError::Failed(_))),
        "{answer:?}"
    );
}

/// Adds `count` empty commits on a new branch `name` from `from`. Their
/// times follow the time of `from`: git stops a walk early at commits that
/// look much older than their children.
fn empty_commits(repo: &Repo, name: &str, from: &str, count: usize) {
    let start: usize = repo
        .git(&["show", "-s", "--format=%ct", from])
        .trim()
        .parse()
        .expect("a commit time");
    let mut script = String::new();
    for index in 0..count {
        let parent = if index == 0 {
            format!("from {from}\n")
        } else {
            String::new()
        };
        write!(
            script,
            "commit refs/heads/{name}\ncommitter T <t@e.com> {time} +0000\ndata 1\nx\n{parent}\n",
            time = start + 1 + index,
        )
        .expect("a string takes text");
    }
    repo.git_input(&["fast-import", "--quiet"], script.as_bytes());
}

fn read_at(answer: &BranchComparison) -> kernel::Timestamp {
    match answer {
        BranchComparison::Compared(compared) => compared.read_at,
        BranchComparison::BaseMissing { read_at, .. }
        | BranchComparison::NoSharedHistory { read_at, .. }
        | BranchComparison::NoCommit { read_at } => *read_at,
    }
}

const ROOT: &str = "app";
const TEXT: &str = "one\ntwo\nthree\nfour\nfive\n";

fn listed(compared: &Compared) -> Vec<(&str, ChangeKind, Option<&str>)> {
    compared
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.kind, file.old_path.as_deref()))
        .collect()
}

fn compared_at(office: &Office, root: &Path) -> Compared {
    match office.compare_at(root).expect("compared") {
        BranchComparison::Compared(compared) => compared,
        state => panic!("not compared: {state:?}"),
    }
}

#[test]
fn the_list_holds_the_committed_files_inside_the_root_only() {
    let office = Office::new();
    office.agent_commit_files(&[("app/b.txt", "b\n"), ("app/a.txt", "a\n")], "one");
    office.agent_commit_files(&[("app/c.txt", "c\n"), ("outside.txt", "o\n")], "two");
    office.agent_commit_files(&[("app/d.txt", "d\n")], "three");
    office.base_commit("app/main-1.txt");
    office.base_commit("app/main-2.txt");
    let root = office.worktree.folder.join(ROOT);
    fs::write(root.join("staged.txt"), "s\n").expect("staged");
    office.agent(&["add", "app/staged.txt"]);
    fs::write(root.join("a.txt"), "changed\n").expect("unstaged");
    fs::write(root.join("untracked.txt"), "u\n").expect("untracked");

    let compared = compared_at(&office, &root);

    assert_eq!(
        listed(&compared),
        ["a.txt", "b.txt", "c.txt", "d.txt"].map(|path| (path, ChangeKind::Added, None))
    );
    assert_eq!(compared.more, 0);
    assert_eq!(counts(&compared), (3, false, 2, false));
}

#[test]
fn a_move_across_the_edge_of_the_root_is_an_add_or_a_delete() {
    let office = Office::with_start(
        &[
            ("app/in.txt", TEXT),
            ("top.txt", "top\nfile\nwith\nlines\n"),
        ],
        WorktreeLink::Absolute,
    );
    office.agent(&["mv", "app/in.txt", "moved-out.txt"]);
    office.agent(&["mv", "top.txt", "app/moved-in.txt"]);
    office.agent(&["commit", "--quiet", "-m", "moves"]);

    let compared = compared_at(&office, &office.worktree.folder.join(ROOT));

    assert_eq!(
        listed(&compared),
        [
            ("in.txt", ChangeKind::Deleted, None),
            ("moved-in.txt", ChangeKind::Added, None),
        ]
    );
}

#[test]
fn a_submodule_pointer_and_a_file_that_became_a_link_have_their_kinds() {
    let office = Office::with_start(&[("link.txt", "plain\n")], WorktreeLink::Absolute);
    let start = office.id_of(BASE);
    let first = format!("160000,{start},sub");
    office.agent(&["update-index", "--add", "--cacheinfo", &first]);
    office.agent(&["commit", "--quiet", "-m", "add submodule"]);
    let next = office.id_of(AGENT_BRANCH);
    let target = office
        .repo
        .git_input(&["hash-object", "-w", "--stdin"], b"start.txt");
    let pointer = format!("160000,{next},sub");
    let link = format!("120000,{},link.txt", target.trim());
    office.agent(&["update-index", "--cacheinfo", &pointer]);
    office.agent(&["update-index", "--cacheinfo", &link]);
    office.agent(&["commit", "--quiet", "-m", "move pointer and link"]);

    assert_eq!(
        listed(&office.compared()),
        [
            ("link.txt", ChangeKind::TypeChanged, None),
            ("sub", ChangeKind::Submodule, None),
        ]
    );
}

#[test]
fn a_secret_looking_new_or_old_name_marks_the_file_secret() {
    let office = Office::with_start(&[(".env.local", TEXT)], WorktreeLink::Absolute);
    office.agent(&["mv", ".env.local", "plain.txt"]);
    office.agent_commit_files(&[("cert.pem", "c\n"), ("normal.txt", "n\n")], "secrets");

    let secrets: Vec<(String, bool)> = office
        .compared()
        .files
        .into_iter()
        .map(|file: ChangedFile| (file.path, file.secret))
        .collect();

    assert_eq!(
        secrets,
        [
            ("cert.pem".to_owned(), true),
            ("normal.txt".to_owned(), false),
            ("plain.txt".to_owned(), true),
        ]
    );
}

#[test]
fn more_than_a_thousand_files_are_cut_and_counted_but_kept_whole_for_the_diff() {
    let office = Office::new();
    let names: Vec<String> = (0..=MAX_CHANGED_FILES)
        .map(|index| format!("many/{index:04}.txt"))
        .collect();
    let files: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "x\n")).collect();
    office.agent_commit_files(&files, "many");

    let compared = office.compared();

    assert_eq!(compared.files.len(), MAX_CHANGED_FILES);
    assert_eq!(compared.more, 1);
    assert_eq!(
        office.full_list(&office.worktree.folder).len(),
        MAX_CHANGED_FILES + 1
    );
}

#[test]
fn a_branch_with_no_net_change_inside_the_root_lists_nothing_but_counts() {
    let office = Office::with_start(&[("app/kept.txt", TEXT)], WorktreeLink::Absolute);
    office.agent_commit_files(&[("outside.txt", "o\n")], "outside");
    office.agent_commit_files(&[("app/kept.txt", "changed\n")], "change");
    office.agent_commit_files(&[("app/kept.txt", TEXT)], "revert");

    let compared = compared_at(&office, &office.worktree.folder.join(ROOT));

    assert_eq!(compared.files, []);
    assert_eq!(compared.more, 0);
    assert_eq!(counts(&compared), (3, false, 0, false));
}

#[test]
fn a_new_commit_shows_in_the_next_read() {
    let office = Office::new();
    assert_eq!(office.compared().files, []);

    office.agent_commit("a.txt");

    let compared = office.compared();
    assert_eq!(listed(&compared), [("a.txt", ChangeKind::Added, None)]);
    assert_eq!(counts(&compared), (1, false, 0, false));
}

#[test]
fn a_list_over_the_output_limit_is_a_failure() {
    let office = Office::new();
    let long_name = "x".repeat(200);
    let mut script = String::from("blob\nmark :1\ndata 2\nx\n\n");
    let time: usize = office
        .repo
        .git(&["show", "-s", "--format=%ct", AGENT_BRANCH])
        .trim()
        .parse()
        .expect("a commit time");
    write!(
        script,
        "commit refs/heads/{AGENT_BRANCH}\ncommitter T <t@e.com> {} +0000\ndata 1\nx\nfrom {}\n",
        time + 1,
        office.id_of(AGENT_BRANCH)
    )
    .expect("a string takes text");
    for index in 0..30_000 {
        writeln!(script, "M 644 :1 d{index}/{long_name}").expect("a string takes text");
    }
    office
        .repo
        .git_input(&["fast-import", "--quiet", "--force"], script.as_bytes());

    assert_failed(office.compare(), STATUS_TOO_LARGE);
}
