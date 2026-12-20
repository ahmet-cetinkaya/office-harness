// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use kernel::{AgentId, ProjectId, Timestamp};

use crate::entities::{Team, TeamId};
use crate::services::hold::{Hold, HoldScope, HoldSetter};
use crate::services::tree_rules::TreeRow;
use crate::value_objects::{Role, TeamName};

use super::{ArchiveSet, archive_kept_holds, archive_set};

const NOW: i64 = 5_000;

fn agent_id(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn team_id(value: u128) -> TeamId {
    TeamId::from_u128(value)
}

fn row(
    agent_id: AgentId,
    role: Option<Role>,
    parent_agent_id: Option<AgentId>,
    team_id: Option<TeamId>,
) -> TreeRow {
    TreeRow {
        agent_id,
        name: format!("agent {agent_id}"),
        role,
        parent_agent_id,
        team_id,
    }
}

fn team(id: TeamId, lead: AgentId) -> Team {
    Team::stored(
        id,
        TeamName::parse(&format!("team {}", id.as_uuid_text())).expect("name"),
        None::<ProjectId>,
        lead,
        Timestamp::from_unix_millis(1),
    )
}

fn hold(agent: AgentId, set_by: HoldSetter, reason: Option<&str>) -> Hold {
    Hold {
        scope: HoldScope::Agent(agent),
        set_by,
        since: Timestamp::from_unix_millis(1),
        reason: reason.map(str::to_owned),
    }
}

/// A CEO over two teams. The first lead has members 3 and 4 and a temp 5
/// under member 3; the second lead has member 7 and a temp 8 under the lead.
struct Office {
    rows: Vec<TreeRow>,
    teams: Vec<Team>,
    temps: HashSet<AgentId>,
}

fn office() -> Office {
    let (ceo, lead_a, lead_b) = (agent_id(1), agent_id(2), agent_id(6));
    let (first, second) = (team_id(10), team_id(20));
    Office {
        rows: vec![
            row(ceo, Some(Role::Ceo), None, None),
            row(lead_a, Some(Role::Lead), Some(ceo), Some(first)),
            row(agent_id(3), Some(Role::Member), Some(lead_a), Some(first)),
            row(agent_id(4), Some(Role::Member), Some(lead_a), Some(first)),
            row(
                agent_id(5),
                Some(Role::Member),
                Some(agent_id(3)),
                Some(first),
            ),
            row(lead_b, Some(Role::Lead), Some(ceo), Some(second)),
            row(agent_id(7), Some(Role::Member), Some(lead_b), Some(second)),
            row(agent_id(8), Some(Role::Member), Some(lead_b), Some(second)),
        ],
        teams: vec![team(first, lead_a), team(second, lead_b)],
        temps: HashSet::from([agent_id(5), agent_id(8)]),
    }
}

#[test]
fn an_agent_without_a_role_archives_alone() {
    let set = archive_set(&[], &[], &HashSet::new(), agent_id(99));

    assert_eq!(
        set,
        ArchiveSet {
            agent_ids: vec![agent_id(99)],
            temp_ids: Vec::new(),
            team_ids: Vec::new(),
        }
    );
}

#[test]
fn a_lead_with_four_members_archives_five_agents_and_its_team() {
    let lead = agent_id(2);
    let team = team_id(10);
    let mut rows = vec![row(lead, Some(Role::Lead), None, Some(team))];
    rows.extend(
        (3..=6).map(|member| row(agent_id(member), Some(Role::Member), Some(lead), Some(team))),
    );

    let set = archive_set(&rows, &[self::team(team, lead)], &HashSet::new(), lead);

    assert_eq!(set.agent_ids.len(), 5);
    assert_eq!(set.agent_ids[0], lead, "the agent is first");
    assert_eq!(set.team_ids, vec![team]);
    assert_eq!(set.temp_ids, Vec::<AgentId>::new());
}

#[test]
fn a_ceo_archives_every_lead_member_and_team_below_it_and_lists_the_temps_apart() {
    let Office { rows, teams, temps } = office();

    let set = archive_set(&rows, &teams, &temps, agent_id(1));

    let agents: HashSet<AgentId> = set.agent_ids.iter().copied().collect();
    assert_eq!(
        agents,
        HashSet::from([
            agent_id(1),
            agent_id(2),
            agent_id(3),
            agent_id(4),
            agent_id(6),
            agent_id(7)
        ])
    );
    assert_eq!(set.agent_ids[0], agent_id(1));
    let temp_ids: HashSet<AgentId> = set.temp_ids.iter().copied().collect();
    assert_eq!(temp_ids, HashSet::from([agent_id(5), agent_id(8)]));
    let team_ids: HashSet<TeamId> = set.team_ids.iter().copied().collect();
    assert_eq!(team_ids, HashSet::from([team_id(10), team_id(20)]));
}

#[test]
fn an_agent_without_a_role_below_nothing_stays_out_of_the_set_of_a_ceo() {
    let Office { rows, teams, temps } = office();
    let set = archive_set(&rows, &teams, &temps, agent_id(1));

    assert!(!set.agent_ids.contains(&agent_id(99)));
}

#[test]
fn a_member_with_a_temp_archives_alone_and_names_the_temp() {
    let Office { rows, teams, temps } = office();

    let set = archive_set(&rows, &teams, &temps, agent_id(3));

    assert_eq!(set.agent_ids, vec![agent_id(3)]);
    assert_eq!(set.temp_ids, vec![agent_id(5)]);
    assert_eq!(set.team_ids, Vec::<TeamId>::new());
}

#[test]
fn a_member_archives_without_the_team_of_its_lead() {
    let Office { rows, teams, temps } = office();

    let set = archive_set(&rows, &teams, &temps, agent_id(4));

    assert_eq!(set.team_ids, Vec::<TeamId>::new());
}

#[test]
fn a_set_equals_another_with_the_same_members_in_any_order() {
    let set = ArchiveSet {
        agent_ids: vec![agent_id(1), agent_id(2)],
        temp_ids: vec![agent_id(3)],
        team_ids: vec![team_id(10)],
    };
    let reordered = ArchiveSet {
        agent_ids: vec![agent_id(2), agent_id(1)],
        ..set.clone()
    };
    let with_extra_agent = ArchiveSet {
        agent_ids: vec![agent_id(1), agent_id(2), agent_id(4)],
        ..set.clone()
    };
    let without_team = ArchiveSet {
        team_ids: Vec::new(),
        ..set.clone()
    };

    assert!(set.is_same_as(&reordered));
    assert!(!set.is_same_as(&with_extra_agent));
    assert!(!set.is_same_as(&without_team));
}

fn kept_for(lead_holds: &[Hold], archived: &[AgentId]) -> Vec<(AgentId, Option<String>, bool)> {
    let Office { rows, .. } = office();
    archive_kept_holds(
        &rows,
        archived,
        lead_holds,
        Timestamp::from_unix_millis(NOW),
    )
    .into_iter()
    .map(|kept| (kept.agent_id, kept.reason, kept.set_by == HoldSetter::User))
    .collect()
}

#[test]
fn a_covered_member_keeps_an_own_hold_with_the_nearest_actor_and_reason() {
    let lead_hold = hold(agent_id(2), HoldSetter::Office, Some("rate limit"));

    let kept = kept_for(&[lead_hold], &[agent_id(2), agent_id(3), agent_id(4)]);

    assert_eq!(
        kept,
        vec![
            (
                agent_id(3),
                Some("rate limit; kept on an archive".to_owned()),
                false
            ),
            (
                agent_id(4),
                Some("rate limit; kept on an archive".to_owned()),
                false
            ),
        ]
    );
}

#[test]
fn an_agent_with_an_own_hold_keeps_it_unchanged() {
    let own = hold(agent_id(3), HoldSetter::User, Some("mine"));
    let covering = hold(agent_id(2), HoldSetter::Office, None);

    let kept = kept_for(&[own, covering], &[agent_id(2), agent_id(3), agent_id(4)]);

    let ids: Vec<AgentId> = kept.iter().map(|(id, _, _)| *id).collect();
    assert_eq!(ids, vec![agent_id(4)], "no new hold for the held member");
}

#[test]
fn a_hold_of_an_ancestor_outside_the_set_is_kept_by_each_archived_agent() {
    let ceo_hold = hold(agent_id(1), HoldSetter::User, Some("freeze"));

    let kept = kept_for(&[ceo_hold], &[agent_id(2), agent_id(3), agent_id(4)]);

    let ids: HashSet<AgentId> = kept.iter().map(|(id, _, _)| *id).collect();
    assert_eq!(ids, HashSet::from([agent_id(2), agent_id(3), agent_id(4)]));
    assert!(kept.iter().all(|(_, reason, by_user)| {
        *by_user && reason.as_deref() == Some("freeze; kept on an archive")
    }));
}

#[test]
fn a_hold_without_a_reason_gets_only_the_archive_words() {
    let lead_hold = hold(agent_id(2), HoldSetter::User, None);

    let kept = kept_for(&[lead_hold], &[agent_id(2), agent_id(3)]);

    assert_eq!(
        kept,
        vec![(agent_id(3), Some("kept on an archive".to_owned()), true)]
    );
}

#[test]
fn no_hold_and_the_office_hold_add_nothing() {
    let office_hold = Hold {
        scope: HoldScope::Office,
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(1),
        reason: None,
    };

    assert_eq!(kept_for(&[], &[agent_id(2), agent_id(3)]), Vec::new());
    assert_eq!(
        kept_for(&[office_hold], &[agent_id(2), agent_id(3)]),
        Vec::new()
    );
}

#[test]
fn an_agent_outside_the_set_gets_no_hold() {
    let ceo_hold = hold(agent_id(1), HoldSetter::User, None);

    let kept = kept_for(&[ceo_hold], &[agent_id(3)]);

    assert_eq!(
        kept,
        vec![(agent_id(3), Some("kept on an archive".to_owned()), true)]
    );
}

/// The probe of an agent's archive request sends empty expected sets, so it
/// stays a probe only while every set holds its target first.
#[test]
fn every_archive_set_holds_its_target_first() {
    let office = office();

    for row in &office.rows {
        let set = archive_set(&office.rows, &office.teams, &office.temps, row.agent_id);

        assert_eq!(set.agent_ids.first(), Some(&row.agent_id), "{set:?}");
    }
}
