// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use backup_domain::{Archive, Link};

use super::ImportPlan;
use crate::bridges::office_backup_fixtures::{IMPORTED_AT, us1_document};

const FIRST_TEAM_LEAD: usize = 1;
const FIRST_TEAM_MEMBER: usize = 2;

#[test]
fn a_team_whose_lead_has_no_place_is_not_written_and_its_members_join_no_team() {
    let mut document = us1_document();
    document.agents[FIRST_TEAM_LEAD].parent = Link::NotCarried("Gone".to_owned());
    let teams_in_file = document.teams.len();

    let plan = ImportPlan::of(&document, IMPORTED_AT).expect("plan");

    assert_eq!(plan.counts().teams, (teams_in_file - 1) as u64);
    assert_eq!(plan.hierarchy.teams.len(), teams_in_file - 1);
    let first_team_members = [FIRST_TEAM_LEAD, FIRST_TEAM_MEMBER];
    let first_team_agents: Vec<_> = plan
        .agents
        .agents
        .iter()
        .enumerate()
        .filter(|(index, _)| first_team_members.contains(index))
        .collect();
    assert!(
        first_team_agents
            .iter()
            .all(|(_, agent)| agent.team_id.is_none()),
        "no agent of the left-out team keeps a team id"
    );
    let known_teams: Vec<&String> = plan.hierarchy.teams.iter().map(|team| &team.id).collect();
    assert!(
        plan.hierarchy
            .members
            .iter()
            .all(|member| known_teams.contains(&&member.team_id)),
        "every member row names a team that is written"
    );
}

#[test]
fn the_agents_whose_archive_state_does_not_come_in_are_named() {
    let mut document = us1_document();
    document.agents[FIRST_TEAM_MEMBER].archive = Some(Archive {
        archived_at: IMPORTED_AT,
        archived_by: "person".to_owned(),
        archive_set: "set-1".to_owned(),
    });

    let plan = ImportPlan::of(&document, IMPORTED_AT).expect("plan");

    assert_eq!(
        plan.archive_dropped_agents(),
        [document.agents[FIRST_TEAM_MEMBER].name.clone()]
    );
}
