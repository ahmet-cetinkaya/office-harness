// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::{AgentCommand, DisplayName, MachineId, Objective, TempMark};
use serde_json::json;

use super::*;

fn snapshot(worktree: Option<AgentWorktree>) -> TempSnapshot {
    TempSnapshot {
        agent_id: AgentId::from_u128(1),
        name: "Temp".to_owned(),
        objective: "job".to_owned(),
        creator: Actor::User,
        creator_label: None,
        creator_maker: None,
        parent_name: None,
        started_at: Timestamp::from_unix_millis(0),
        worktree,
    }
}

fn worktree() -> AgentWorktree {
    AgentWorktree {
        repository: PathBuf::from("/repo"),
        base: "main".to_owned(),
        branch: "office-harness/temp".to_owned(),
        folder: PathBuf::from("/worktrees/temp"),
    }
}

#[test]
fn a_temp_without_a_worktree_kept_nothing() {
    let outcome = json!({"kept_folders": ["/worktrees/temp"], "kept_branches": ["x"]});

    assert_eq!(
        KeptWork::from_outcome(&snapshot(None), &outcome, true),
        KeptWork::default()
    );
}

#[test]
fn a_folder_and_branch_the_delete_kept_are_named_and_are_no_failure_when_keeping_was_the_choice() {
    let outcome = json!({
        "deleted_branches": [],
        "kept_branches": ["office-harness/temp"],
        "kept_folders": ["/worktrees/temp"],
    });

    let kept = KeptWork::from_outcome(&snapshot(Some(worktree())), &outcome, false);

    assert_eq!(kept.folder, Some(PathBuf::from("/worktrees/temp")));
    assert_eq!(kept.branch.as_deref(), Some("office-harness/temp"));
    assert_eq!(kept.removal_failure, None);
}

#[test]
fn a_folder_that_stays_after_a_remove_is_a_failure_that_names_the_worktree() {
    let outcome = json!({
        "kept_branches": ["office-harness/temp"],
        "kept_folders": ["/worktrees/temp"],
    });

    let kept = KeptWork::from_outcome(&snapshot(Some(worktree())), &outcome, true);

    assert_eq!(kept.removal_failure.as_deref(), Some(WORKTREE_STAYS));
}

#[test]
fn a_branch_that_stays_after_a_remove_is_a_failure_that_names_the_branch() {
    let outcome = json!({"kept_branches": ["office-harness/temp"], "kept_folders": []});

    let kept = KeptWork::from_outcome(&snapshot(Some(worktree())), &outcome, true);

    assert_eq!(kept.folder, None);
    assert_eq!(kept.branch.as_deref(), Some("office-harness/temp"));
    assert_eq!(kept.removal_failure.as_deref(), Some(BRANCH_STAYS));
}

#[test]
fn a_removed_worktree_and_branch_keep_nothing() {
    let outcome = json!({"deleted_branches": ["office-harness/temp"], "kept_folders": []});

    let kept = KeptWork::from_outcome(&snapshot(Some(worktree())), &outcome, true);

    assert_eq!(kept, KeptWork::default());
}

#[test]
fn a_snapshot_copies_the_schedule_label_of_the_temp() {
    let mut agent = Agent::new(
        AgentId::from_u128(1),
        DisplayName::parse("agent name", "Nightly 1").expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(std::env::temp_dir()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(0),
    )
    .expect("agent");
    agent.temp = Some(TempMark {
        objective: Objective::new("job").expect("objective"),
        creator: Actor::Schedule(kernel::ScheduleId::from_u128(9)),
        creator_label: Some("Nightly".to_owned()),
        creator_maker: Some("Lead".to_owned()),
    });

    let snapshot = TempSnapshot::of(&agent, None).expect("a temp");

    assert_eq!(snapshot.creator_label.as_deref(), Some("Nightly"));
    assert_eq!(snapshot.creator_maker.as_deref(), Some("Lead"));
}

#[test]
fn after_a_failed_delete_a_folder_that_still_exists_is_kept_with_its_branch() {
    let folder = std::env::temp_dir().join(format!("kept-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let worktree = AgentWorktree {
        folder: folder.clone(),
        ..worktree()
    };

    let kept = KeptWork::after_failed_delete(&snapshot(Some(worktree)), true);
    std::fs::remove_dir(&folder).expect("cleanup");

    assert_eq!(kept.folder, Some(folder));
    assert_eq!(kept.branch.as_deref(), Some("office-harness/temp"));
    assert_eq!(kept.removal_failure.as_deref(), Some(WORKTREE_STAYS));
}

#[test]
fn after_a_failed_delete_a_folder_that_is_gone_names_nothing() {
    let kept = KeptWork::after_failed_delete(&snapshot(Some(worktree())), true);

    assert_eq!(kept, KeptWork::default());
}
