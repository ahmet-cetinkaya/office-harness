// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use backup_domain::{Agent, Hold, HoldSetter as RecordSetter, Link, Team};
use hierarchy_domain::{HoldScope, HoldSetter};
use hierarchy_infrastructure::persistence::{HierarchyBackupRows, MemberBackupRow, TeamBackupRow};
use kernel::{AgentId, Timestamp};

use super::*;

const LEAD: u128 = 1;
const MEMBER: u128 = 2;
const TEMP: u128 = 3;
const TEAM_ONE: &str = "team-old-1";
const TEAM_TWO: &str = "team-old-2";
const PERSON_SINCE: i64 = 1_700_000_000_500;
const OFFICE_SINCE: i64 = 1_700_000_000_900;

fn text(agent: u128) -> String {
    AgentId::from_u128(agent).as_uuid_text()
}

fn export_refs() -> ExportRefs {
    let mut refs = ExportRefs::default();
    refs.agents.insert(text(LEAD), "a1".to_owned());
    refs.agents.insert(text(MEMBER), "a2".to_owned());
    refs.projects
        .insert("project-old".to_owned(), "p1".to_owned());
    refs
}

fn stored_hold(agent: u128, set_by: HoldSetter, reason: Option<&str>, since: i64) -> StoredHold {
    StoredHold {
        scope: HoldScope::Agent(AgentId::from_u128(agent)),
        set_by,
        since: Timestamp::from_unix_millis(since),
        reason: reason.map(str::to_owned),
    }
}

fn team_row(id: &str, name: &str, lead: u128) -> TeamBackupRow {
    TeamBackupRow {
        id: id.to_owned(),
        name: name.to_owned(),
        project_id: Some("project-old".to_owned()),
        lead_agent_id: Some(text(lead)),
        created_at: 10,
    }
}

fn member_row(agent: u128, team: &str) -> MemberBackupRow {
    MemberBackupRow {
        agent_id: text(agent),
        team_id: team.to_owned(),
        joined_at: 11,
    }
}

fn rows() -> HierarchyBackupRows {
    HierarchyBackupRows {
        teams: vec![
            team_row(TEAM_ONE, "Alpha", LEAD),
            team_row(TEAM_TWO, "Temp led", TEMP),
        ],
        members: vec![
            member_row(LEAD, TEAM_ONE),
            member_row(MEMBER, TEAM_ONE),
            member_row(TEMP, TEAM_TWO),
        ],
        agent_holds: vec![
            stored_hold(LEAD, HoldSetter::User, None, PERSON_SINCE),
            stored_hold(
                MEMBER,
                HoldSetter::Office,
                Some("limit reached"),
                OFFICE_SINCE,
            ),
            stored_hold(TEMP, HoldSetter::User, None, 1),
        ],
    }
}

fn agent(reference: &str, team: Option<&str>, parent: Link, holds: Vec<Hold>) -> Agent {
    Agent {
        reference: reference.to_owned(),
        name: reference.to_owned(),
        command: "claude".to_owned(),
        working_folder: None,
        project: None,
        role: None,
        parent,
        team: team.map(str::to_owned),
        created_at: 1,
        flags: Vec::new(),
        startup_prompt: None,
        env_names: Vec::new(),
        holds,
        archive: None,
        worktree_branch: None,
    }
}

fn import_ids() -> ImportIds {
    let mut ids = ImportIds::default();
    ids.agents.insert("a1".to_owned(), text(11));
    ids.agents.insert("a2".to_owned(), text(12));
    ids.teams.insert("t1".to_owned(), "team-new-1".to_owned());
    ids.projects
        .insert("p1".to_owned(), "project-new".to_owned());
    ids
}

#[test]
fn a_team_with_a_temp_lead_is_not_written_and_the_others_get_refs_in_order() {
    let mut refs = export_refs();

    let records = export_hierarchy(&rows(), &mut refs);

    assert_eq!(
        records.teams,
        [Team {
            reference: "t1".to_owned(),
            name: "Alpha".to_owned(),
            project: Some("p1".to_owned()),
            lead: Some("a1".to_owned()),
            members: vec!["a1".to_owned(), "a2".to_owned()],
            created_at: 10,
        }]
    );
    assert_eq!(refs.teams.get(TEAM_ONE).map(String::as_str), Some("t1"));
    assert!(!refs.teams.contains_key(TEAM_TWO));
}

#[test]
fn holds_of_persons_and_the_office_keep_reason_and_since_and_a_temp_holds_none() {
    let mut refs = export_refs();

    let records = export_hierarchy(&rows(), &mut refs);

    assert_eq!(
        records.holds_by_agent["a1"],
        [Hold {
            set_by: RecordSetter::Person,
            reason: None,
            since: PERSON_SINCE
        }]
    );
    assert_eq!(
        records.holds_by_agent["a2"],
        [Hold {
            set_by: RecordSetter::Office,
            reason: Some("limit reached".to_owned()),
            since: OFFICE_SINCE
        }]
    );
    assert_eq!(records.holds_by_agent.len(), 2);
}

#[test]
fn an_import_gives_the_rows_the_new_ids_and_keeps_holds_and_times() {
    let held = vec![Hold {
        set_by: RecordSetter::Office,
        reason: Some("limit reached".to_owned()),
        since: OFFICE_SINCE,
    }];
    let team = Team {
        reference: "t1".to_owned(),
        name: "Alpha".to_owned(),
        project: Some("p1".to_owned()),
        lead: Some("a1".to_owned()),
        members: vec!["a1".to_owned(), "a2".to_owned()],
        created_at: 10,
    };
    let agents = [
        agent("a1", Some("t1"), Link::None, Vec::new()),
        agent("a2", Some("t1"), Link::Ref("a1".to_owned()), held),
    ];

    let imported = import_hierarchy(&[team], &agents, &import_ids());

    assert_eq!(
        imported.teams,
        [TeamBackupRow {
            id: "team-new-1".to_owned(),
            name: "Alpha".to_owned(),
            project_id: Some("project-new".to_owned()),
            lead_agent_id: Some(text(11)),
            created_at: 10,
        }]
    );
    assert_eq!(
        imported.members,
        [
            MemberBackupRow {
                agent_id: text(11),
                team_id: "team-new-1".to_owned(),
                joined_at: 10
            },
            MemberBackupRow {
                agent_id: text(12),
                team_id: "team-new-1".to_owned(),
                joined_at: 10
            },
        ]
    );
    assert_eq!(
        imported.agent_holds,
        [stored_hold(
            12,
            HoldSetter::Office,
            Some("limit reached"),
            OFFICE_SINCE
        )]
    );
}

#[test]
fn an_agent_whose_parent_is_not_carried_joins_no_team() {
    let team = Team {
        reference: "t1".to_owned(),
        name: "Alpha".to_owned(),
        project: None,
        lead: Some("a1".to_owned()),
        members: vec!["a1".to_owned(), "a2".to_owned()],
        created_at: 10,
    };
    let agents = [
        agent("a1", Some("t1"), Link::None, Vec::new()),
        agent(
            "a2",
            Some("t1"),
            Link::NotCarried("a temp".to_owned()),
            Vec::new(),
        ),
    ];

    let imported = import_hierarchy(&[team], &agents, &import_ids());

    assert_eq!(imported.members.len(), 1);
    assert_eq!(imported.members[0].agent_id, text(11));
}
