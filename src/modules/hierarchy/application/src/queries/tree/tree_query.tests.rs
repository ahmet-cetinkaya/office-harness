// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::{ArchivedRow, Role, Team, TeamName, TreeRow};
use kernel::{AgentId, ArchiveSetId, Timestamp};

use super::{RowPlace, assemble, last_places, row_places};

fn row(
    agent_id: AgentId,
    role: Option<Role>,
    parent: Option<AgentId>,
    team: Option<TeamId>,
) -> TreeRow {
    TreeRow {
        agent_id,
        name: agent_id.to_string(),
        role,
        parent_agent_id: parent,
        team_id: team,
    }
}

fn team(id: TeamId, name: &str, seat: AgentId) -> Team {
    Team::stored(
        id,
        TeamName::parse(name).expect("team name"),
        None,
        seat,
        Timestamp::from_unix_millis(0),
    )
}

/// The tree finds a lead's team through the lead's own row, so a team row
/// whose seat column still names an earlier lead does not hide the team
/// (the stale-seat case after a lead moves).
#[test]
fn a_lead_shows_on_its_rows_team_even_when_the_seat_column_is_stale() {
    let lead = AgentId::from_u128(1);
    let member = AgentId::from_u128(2);
    let stale_seat = AgentId::from_u128(3);
    let team_id = TeamId::from_u128(10);
    let rows = [
        row(lead, Some(Role::Lead), None, Some(team_id)),
        row(member, Some(Role::Member), Some(lead), Some(team_id)),
    ];

    let tree = assemble(&rows, &[team(team_id, "Backend", stale_seat)]);

    assert_eq!(tree.teams.len(), 1);
    assert_eq!(tree.teams[0].team.id(), team_id);
    assert_eq!(tree.teams[0].lead.as_ref().expect("a lead").agent_id, lead);
    assert_eq!(tree.teams[0].members.len(), 1);
    assert_eq!(tree.teams[0].members[0].agent_id, member);
}

/// A row's place carries the role and the team's current name; a placed
/// agent without a team carries no name.
#[test]
fn row_places_name_each_rows_team() {
    let ceo = AgentId::from_u128(1);
    let lead = AgentId::from_u128(2);
    let team_id = TeamId::from_u128(10);
    let rows = [
        row(ceo, Some(Role::Ceo), None, None),
        row(lead, Some(Role::Lead), Some(ceo), Some(team_id)),
    ];

    let places = row_places(&rows, &[team(team_id, "Backend", lead)]);

    assert_eq!(
        places.get(&ceo),
        Some(&RowPlace {
            role: Some(Role::Ceo),
            team_name: None
        })
    );
    assert_eq!(
        places.get(&lead),
        Some(&RowPlace {
            role: Some(Role::Lead),
            team_name: Some("Backend".to_owned())
        })
    );
}

#[test]
fn the_last_place_names_the_parent_and_the_team_of_an_archived_agent() {
    let ceo = AgentId::from_u128(1);
    let lead = AgentId::from_u128(2);
    let member = AgentId::from_u128(3);
    let team_id = TeamId::from_u128(10);
    let set_id = ArchiveSetId::from_u128(1);
    let archived = [
        ArchivedRow {
            row: row(lead, Some(Role::Lead), Some(ceo), Some(team_id)),
            set_id,
        },
        ArchivedRow {
            row: row(member, Some(Role::Member), Some(lead), Some(team_id)),
            set_id,
        },
    ];
    let active = [row(ceo, Some(Role::Ceo), None, None)];

    let places = last_places(&archived, &active, &[team(team_id, "Backend", lead)]);

    let lead_place = places.get(&lead).expect("the lead");
    assert_eq!(lead_place.parent_name, Some(ceo.to_string()));
    assert_eq!(lead_place.team_name.as_deref(), Some("Backend"));
    let member_place = places.get(&member).expect("the member");
    assert_eq!(member_place.parent_name, Some(lead.to_string()));
    assert_eq!(member_place.role, Some(Role::Member));
    assert_eq!(member_place.team_id, Some(team_id));
}

#[test]
fn an_archived_agent_without_a_role_has_an_empty_last_place() {
    let loose = AgentId::from_u128(4);
    let archived = [ArchivedRow {
        row: row(loose, None, None, None),
        set_id: ArchiveSetId::from_u128(1),
    }];

    let places = last_places(&archived, &[], &[]);

    let place = places.get(&loose).expect("the agent");
    assert_eq!(place.role, None);
    assert_eq!(place.parent_name, None);
    assert_eq!(place.team_name, None);
    assert_eq!(place.project_id, None);
}

#[test]
fn a_team_without_a_lead_shows_with_the_members_that_sit_under_the_ceo() {
    let ceo = AgentId::from_u128(1);
    let member = AgentId::from_u128(2);
    let temp = AgentId::from_u128(3);
    let team_id = TeamId::from_u128(10);
    let rows = [
        row(ceo, Some(Role::Ceo), None, None),
        row(member, Some(Role::Member), Some(ceo), Some(team_id)),
        row(temp, Some(Role::Member), Some(member), Some(team_id)),
    ];
    let team = Team::stored(
        team_id,
        TeamName::parse("Web").expect("team name"),
        None,
        None,
        Timestamp::from_unix_millis(0),
    );

    let tree = assemble(&rows, &[team]);

    assert_eq!(tree.teams.len(), 1);
    assert!(tree.teams[0].lead.is_none());
    let members: Vec<AgentId> = tree.teams[0]
        .members
        .iter()
        .map(|agent| agent.agent_id)
        .collect();
    assert_eq!(members, [member]);
}
