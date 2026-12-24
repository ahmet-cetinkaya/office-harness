// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use agent_domain::entities::FinishedReport;
use agent_domain::value_objects::{FinishedTempId, Objective};
use kernel::{Actor, AgentId, Timestamp};

use agent_application::common::models::{SessionLine, SessionView, StoredSessionName};
use agent_domain::value_objects::OfficeAdditions;

use super::*;

fn mark(creator: Actor) -> TempMark {
    TempMark {
        objective: Objective::new("fix the failing build").expect("objective"),
        creator,
        creator_label: None,
        creator_maker: None,
    }
}

#[test]
fn a_temp_shows_its_objective_and_the_creator_as_user_or_agent_id() {
    let agent_id = AgentId::generate();

    assert_eq!(
        temp_json(&mark(Actor::User)),
        json!({"objective": "fix the failing build", "creator": "user", "creator_label": null, "creator_maker": null})
    );
    assert_eq!(
        temp_json(&mark(Actor::Agent(agent_id)))["creator"],
        agent_id.to_string()
    );
}

#[test]
fn a_schedule_temp_shows_the_label_beside_its_creator() {
    let schedule = Actor::Schedule(kernel::ScheduleId::from_u128(9));
    let mut temp = mark(schedule);
    temp.creator_label = Some("Nightly".to_owned());
    temp.creator_maker = Some("Lead".to_owned());

    assert_eq!(temp_json(&temp)["creator_label"], "Nightly");
    assert_eq!(temp_json(&temp)["creator_maker"], "Lead");
}

#[test]
fn a_finished_entry_shows_every_field_and_nulls_for_the_absent_ones() {
    let id = FinishedTempId::generate();
    let agent_id = AgentId::generate();
    let mut entry = FinishedTemp {
        id,
        agent_id,
        name: "Ana".to_owned(),
        objective: "fix the failing build".to_owned(),
        creator: Actor::User,
        creator_label: None,
        creator_maker: None,
        parent_name: None,
        started_at: Timestamp::from_unix_millis(1),
        ended_at: Timestamp::from_unix_millis(2),
        reason: "the person ended it".to_owned(),
        report: None,
        kept_folder: None,
        kept_branch: None,
        removal_failure: None,
    };

    assert_eq!(
        finished_temp_json(&entry),
        json!({
            "id": id.to_string(),
            "agent_id": agent_id.to_string(),
            "name": "Ana",
            "objective": "fix the failing build",
            "creator": "user",
            "creator_label": null,
            "creator_maker": null,
            "parent_name": null,
            "started_at": 1,
            "ended_at": 2,
            "reason": "the person ended it",
            "report": null,
            "kept_folder": null,
            "kept_branch": null,
            "removal_failure": null,
        })
    );

    entry.parent_name = Some("Lead".to_owned());
    entry.report = Some(FinishedReport {
        kind: "done".to_owned(),
        text: "all green".to_owned(),
    });
    entry.kept_folder = Some(PathBuf::from("/data/worktrees/0a1b"));
    entry.kept_branch = Some("office-harness/ana".to_owned());
    entry.removal_failure = Some("git refused".to_owned());
    let body = finished_temp_json(&entry);
    assert_eq!(body["parent_name"], "Lead");
    assert_eq!(body["report"], json!({"kind": "done", "text": "all green"}));
    assert_eq!(body["kept_folder"], "/data/worktrees/0a1b");
    assert_eq!(body["kept_branch"], "office-harness/ana");
    assert_eq!(body["removal_failure"], "git refused");
}

#[test]
fn an_agent_without_a_mark_shows_a_null_temp() {
    let agent = agent_in_nowhere();
    assert_eq!(agent_json(&agent)["temp"], Value::Null);
}

fn agent_in_nowhere() -> Agent {
    use agent_domain::value_objects::{AgentCommand, DisplayName, MachineId};
    Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", "Ana").expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(std::env::temp_dir()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(0),
    )
    .expect("agent")
}

fn task_line() -> TaskSessionLine {
    TaskSessionLine {
        task_session: agent_domain::entities::TaskSession {
            id: agent_domain::value_objects::TaskSessionId::generate(),
            agent_id: AgentId::generate(),
            task_id: "T-1".to_owned(),
            session_name: "Fix login T-1".to_owned(),
            name_in_cli: true,
            cli_session_id: Some("cli-1".to_owned()),
            can_reopen: false,
            started_at: Timestamp::from_unix_millis(5_000),
            last_used_at: Timestamp::from_unix_millis(9_000),
            last_text: None,
            submitted_at: None,
        },
        task_name: "Fix login".to_owned(),
    }
}

fn run_view(started_at: i64) -> SessionView {
    SessionView {
        session: agent_domain::entities::Session::begin(
            agent_domain::value_objects::SessionId::generate(),
            AgentId::generate(),
            Some("cli-1".to_owned()),
            None,
            OfficeAdditions::default(),
            Timestamp::from_unix_millis(started_at),
        ),
        cannot_continue_reason: Some("the session is still running".to_owned()),
    }
}

#[test]
fn a_task_session_line_shows_its_task_session_fields_and_the_latest_runs_continue_state() {
    let line = SessionLine {
        view: run_view(8_000),
        task: Some(task_line()),
        name: StoredSessionName {
            name: Some("Fix login T-1".to_owned()),
            is_in_cli: true,
            is_named_by_person: false,
        },
    };

    let body = session_line_json(&line);

    assert_eq!(body["session_name"], "Fix login T-1");
    assert_eq!(body["task_id"], "T-1");
    assert_eq!(body["task_name"], "Fix login");
    assert_eq!(body["started_at"], 5_000);
    assert_eq!(body["last_used_at"], 9_000);
    assert_eq!(body["name_in_cli"], true);
    assert_eq!(body["can_reopen"], false);
    assert_eq!(body["can_continue"], false);
    assert_eq!(body["reason"], "the session is still running");
}

#[test]
fn a_line_of_a_run_without_a_task_session_is_the_run_json_as_before() {
    let view = run_view(8_000);

    let body = session_line_json(&SessionLine {
        view: view.clone(),
        task: None,
        name: StoredSessionName::default(),
    });

    assert_eq!(body, session_json(&view));
    assert!(body.get("task_id").is_none());
}

#[test]
fn a_named_run_without_a_task_session_shows_its_name_and_no_task() {
    let body = session_line_json(&SessionLine {
        view: run_view(8_000),
        task: None,
        name: StoredSessionName {
            name: Some("Fix login".to_owned()),
            is_in_cli: false,
            is_named_by_person: true,
        },
    });

    assert_eq!(body["session_name"], "Fix login");
    assert_eq!(body["name_in_cli"], false);
    assert!(body.get("task_id").is_none());
}

#[test]
fn an_agent_shows_the_task_id_and_name_of_its_task_session_or_null() {
    let agent = agent_in_nowhere();

    let with_task = agent_json_with_task(&agent, Some(&task_line()));

    assert_eq!(with_task["task_id"], "T-1");
    assert_eq!(with_task["task_name"], "Fix login");
    assert_eq!(agent_json(&agent)["task_id"], Value::Null);
    assert_eq!(agent_json(&agent)["task_name"], Value::Null);
}

fn briefing_view(state: BriefingState) -> BriefingView {
    BriefingView {
        state,
        text: "You are Ana.".to_owned(),
        way: Some(agent_domain::services::BriefingWay::StartInstructions),
        given_at: Some(Timestamp::from_unix_millis(1_700_000_000_000)),
        reason: None,
        cut_parts: vec![agent_domain::services::CutPart::MemberNames],
        current_text: None,
        delivery: None,
        note: None,
    }
}

#[test]
fn a_given_briefing_shows_its_words_its_time_and_the_cut_parts() {
    let json = briefing_view_json(&briefing_view(BriefingState::Briefed));

    assert_eq!(
        json,
        json!({
            "state": "briefed",
            "text": "You are Ana.",
            "way": "start_instructions",
            "given_at": 1_700_000_000_000_i64,
            "reason": null,
            "cut_parts": ["member_names"],
            "current_text": null,
            "delivery": null,
            "note_text": null,
            "noted_at": null,
        })
    );
}

#[test]
fn a_changed_briefing_shows_the_text_to_come_and_when_it_comes() {
    let view = BriefingView {
        current_text: Some("You are Ana, lead.".to_owned()),
        delivery: Some(ChangeDelivery::NextStart),
        ..briefing_view(BriefingState::Changed)
    };

    let json = briefing_view_json(&view);

    assert_eq!(json["state"], "changed");
    assert_eq!(json["current_text"], "You are Ana, lead.");
    assert_eq!(json["delivery"], "next_start");
    assert_eq!(
        briefing_view_json(&BriefingView {
            delivery: Some(ChangeDelivery::NextUpdate),
            ..view
        })["delivery"],
        "next_update"
    );
}

#[test]
fn every_state_has_its_word_and_an_unbriefed_agent_has_no_way_and_no_time() {
    let words = [
        (BriefingState::NeverBriefed, "never_briefed"),
        (BriefingState::Briefed, "briefed"),
        (BriefingState::Changed, "changed"),
        (BriefingState::NoBriefing, "no_briefing"),
        (BriefingState::CouldNotBeGiven, "could_not_be_given"),
    ];
    for (state, word) in words {
        assert_eq!(briefing_view_json(&briefing_view(state))["state"], word);
    }

    let never = BriefingView {
        way: None,
        given_at: None,
        reason: Some("no folder".to_owned()),
        cut_parts: Vec::new(),
        ..briefing_view(BriefingState::CouldNotBeGiven)
    };
    let json = briefing_view_json(&never);
    assert!(json["way"].is_null() && json["given_at"].is_null());
    assert_eq!(json["reason"], "no folder");
    assert_eq!(json["cut_parts"], json!([]));
}
