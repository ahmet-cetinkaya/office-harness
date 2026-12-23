// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, ArchiveSetId, ProjectId, Timestamp};

use crate::entities::{Team, TeamId};
use crate::services::archive::{ArchiveSet, ArchivedRow};
use crate::services::tree_rules::TreeRow;
use crate::value_objects::{Role, TeamName};

use super::{NoPlaceReason, RestoreRefusal, RestoredPlace, restore_places, restore_set};

fn agent(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn team_id(value: u128) -> TeamId {
    TeamId::from_u128(value)
}

fn set_id(value: u128) -> ArchiveSetId {
    ArchiveSetId::from_u128(value)
}

fn tree_row(
    id: AgentId,
    role: Option<Role>,
    parent: Option<AgentId>,
    team: Option<TeamId>,
) -> TreeRow {
    TreeRow {
        agent_id: id,
        name: format!("agent {id}"),
        role,
        parent_agent_id: parent,
        team_id: team,
    }
}

fn archived(
    id: AgentId,
    role: Option<Role>,
    parent: Option<AgentId>,
    team: Option<TeamId>,
    set: ArchiveSetId,
) -> ArchivedRow {
    ArchivedRow {
        row: tree_row(id, role, parent, team),
        set_id: set,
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

const CEO: u128 = 1;
const LEAD: u128 = 2;
const TEAM: u128 = 20;

/// A lead 2 with team 20 and members 3 to 6, all archived in set 1.
fn archived_team_of_five() -> (Vec<ArchivedRow>, Vec<Team>) {
    let mut rows = vec![archived(
        agent(LEAD),
        Some(Role::Lead),
        Some(agent(CEO)),
        Some(team_id(TEAM)),
        set_id(1),
    )];
    rows.extend((3..=6).map(|member| {
        archived(
            agent(member),
            Some(Role::Member),
            Some(agent(LEAD)),
            Some(team_id(TEAM)),
            set_id(1),
        )
    }));
    (rows, vec![team(team_id(TEAM), agent(LEAD))])
}

fn ceo_row() -> TreeRow {
    tree_row(agent(CEO), Some(Role::Ceo), None, None)
}

fn place_of(places: &[RestoredPlace], id: u128) -> &RestoredPlace {
    places
        .iter()
        .find(|place| place.agent_id == agent(id))
        .expect("a place for the agent")
}

fn restore(
    active: &[TreeRow],
    active_teams: &[Team],
    rows: &[ArchivedRow],
    teams: &[Team],
    picked: u128,
) -> Result<Vec<RestoredPlace>, RestoreRefusal> {
    let set = restore_set(rows, teams, agent(picked)).expect("an archived agent");
    restore_places(active, active_teams, rows, teams, &set)
}

#[test]
fn an_agent_that_is_not_archived_has_no_restore_set() {
    let (rows, teams) = archived_team_of_five();

    assert_eq!(restore_set(&rows, &teams, agent(99)), None);
}

#[test]
fn a_lead_restores_with_its_four_members_and_its_team() {
    let (rows, teams) = archived_team_of_five();

    let set = restore_set(&rows, &teams, agent(LEAD)).expect("a set");

    assert_eq!(set.agent_ids.len(), 5);
    assert_eq!(set.agent_ids[0], agent(LEAD));
    assert_eq!(set.team_ids, vec![team_id(TEAM)]);
    assert_eq!(set.temp_ids, Vec::<AgentId>::new());
}

#[test]
fn a_member_restores_alone_without_a_team_set() {
    let (rows, teams) = archived_team_of_five();

    let set = restore_set(&rows, &teams, agent(3)).expect("a set");

    assert_eq!(
        set,
        ArchiveSet {
            agent_ids: vec![agent(3)],
            temp_ids: vec![],
            team_ids: vec![],
        }
    );
}

#[test]
fn an_agent_of_another_set_below_the_lead_is_not_in_the_set() {
    let (mut rows, teams) = archived_team_of_five();
    rows[4].set_id = set_id(2);

    let set = restore_set(&rows, &teams, agent(LEAD)).expect("a set");

    assert_eq!(set.agent_ids.len(), 4);
    assert!(!set.agent_ids.contains(&agent(6)));
}

#[test]
fn a_lead_comes_back_under_the_active_ceo_and_its_members_at_their_last_place() {
    let (rows, teams) = archived_team_of_five();

    let places = restore(&[ceo_row()], &[], &rows, &teams, LEAD).expect("places");

    let lead = place_of(&places, LEAD);
    assert_eq!(lead.role, Some(Role::Lead));
    assert_eq!(lead.parent_agent_id, Some(agent(CEO)));
    assert_eq!(lead.team_id, Some(team_id(TEAM)));
    assert_eq!(lead.reason, None);
    for member in 3..=6 {
        let place = place_of(&places, member);
        assert_eq!(place.role, Some(Role::Member));
        assert_eq!(place.parent_agent_id, Some(agent(LEAD)));
        assert_eq!(place.team_id, Some(team_id(TEAM)));
        assert_eq!(place.reason, None);
    }
}

#[test]
fn a_lead_comes_back_with_no_parent_while_no_ceo_is_active() {
    let (rows, teams) = archived_team_of_five();

    let places = restore(&[], &[], &rows, &teams, LEAD).expect("places");

    assert_eq!(place_of(&places, LEAD).parent_agent_id, None);
    assert_eq!(place_of(&places, LEAD).role, Some(Role::Lead));
}

#[test]
fn a_lead_takes_the_ceo_that_the_same_restore_brings_back() {
    let mut rows = vec![archived(agent(CEO), Some(Role::Ceo), None, None, set_id(1))];
    let (team_rows, teams) = archived_team_of_five();
    rows.extend(team_rows.into_iter().map(|mut entry| {
        entry.set_id = set_id(1);
        entry
    }));

    let places = restore(&[], &[], &rows, &teams, CEO).expect("places");

    assert_eq!(places.len(), 6);
    assert_eq!(place_of(&places, CEO).role, Some(Role::Ceo));
    assert_eq!(place_of(&places, LEAD).parent_agent_id, Some(agent(CEO)));
}

#[test]
fn a_member_whose_lead_is_active_and_leads_its_team_comes_back_to_it() {
    let (rows, teams) = archived_team_of_five();
    let active = [
        ceo_row(),
        tree_row(
            agent(LEAD),
            Some(Role::Lead),
            Some(agent(CEO)),
            Some(team_id(TEAM)),
        ),
    ];

    let places = restore(&active, &[], &rows, &teams, 3).expect("places");

    assert_eq!(places.len(), 1);
    assert_eq!(places[0].role, Some(Role::Member));
    assert_eq!(places[0].parent_agent_id, Some(agent(LEAD)));
    assert_eq!(places[0].reason, None);
}

#[test]
fn a_member_whose_lead_is_archived_comes_back_without_a_role_and_says_why() {
    let (rows, teams) = archived_team_of_five();

    let places = restore(&[ceo_row()], &[], &rows, &teams, 3).expect("places");

    assert_eq!(
        places,
        vec![RestoredPlace {
            agent_id: agent(3),
            role: None,
            parent_agent_id: None,
            team_id: None,
            reason: Some(NoPlaceReason::LeadNotActive),
        }]
    );
}

/// The team delete unplaces the active lead and leaves the archived member's
/// last place, which names the deleted team; a permanent delete of the lead
/// removes the team with it. Either way the lead is not in the active tree and
/// the team is what is gone.
#[test]
fn a_member_whose_team_is_gone_says_the_team_is_gone_not_the_lead() {
    let (rows, _) = archived_team_of_five();

    let places = restore(&[ceo_row()], &[], &rows, &[], 3).expect("places");

    assert_eq!(
        places,
        vec![RestoredPlace {
            agent_id: agent(3),
            role: None,
            parent_agent_id: None,
            team_id: None,
            reason: Some(NoPlaceReason::TeamGone),
        }]
    );
}

#[test]
fn a_member_whose_lead_is_active_but_leads_another_team_comes_back_without_a_role() {
    let (rows, teams) = archived_team_of_five();
    let active = [tree_row(
        agent(LEAD),
        Some(Role::Lead),
        None,
        Some(team_id(TEAM + 1)),
    )];

    let places = restore(&active, &[], &rows, &teams, 3).expect("places");

    assert_eq!(places[0].role, None);
    assert_eq!(places[0].reason, Some(NoPlaceReason::TeamGone));
}

#[test]
fn a_lead_and_its_members_of_a_deleted_team_come_back_without_a_role_and_say_the_team_is_gone() {
    let (rows, _) = archived_team_of_five();

    let places = restore(&[ceo_row()], &[], &rows, &[], LEAD).expect("places");

    assert_eq!(
        place_of(&places, LEAD).reason,
        Some(NoPlaceReason::TeamGone)
    );
    assert_eq!(place_of(&places, LEAD).role, None);
    for member in 3..=6 {
        assert_eq!(place_of(&places, member).role, None);
        assert_eq!(
            place_of(&places, member).reason,
            Some(NoPlaceReason::TeamGone)
        );
    }
}

#[test]
fn a_lead_whose_team_has_another_lead_now_has_its_role_taken() {
    let (rows, _) = archived_team_of_five();
    let other_lead = team(team_id(TEAM), agent(77));

    let places = restore(&[ceo_row()], &[other_lead], &rows, &[], LEAD).expect("places");

    assert_eq!(
        place_of(&places, LEAD).reason,
        Some(NoPlaceReason::RoleTaken)
    );
}

#[test]
fn a_ceo_is_refused_while_an_active_ceo_exists() {
    let rows = vec![archived(
        agent(CEO + 100),
        Some(Role::Ceo),
        None,
        None,
        set_id(1),
    )];

    let refusal = restore(&[ceo_row()], &[], &rows, &[], CEO + 100);

    assert_eq!(refusal, Err(RestoreRefusal::CeoExists));
}

#[test]
fn an_agent_without_a_role_comes_back_without_one_and_without_a_reason() {
    let rows = vec![archived(agent(9), None, None, None, set_id(1))];

    let places = restore(&[], &[], &rows, &[], 9).expect("places");

    assert_eq!(
        places,
        vec![RestoredPlace {
            agent_id: agent(9),
            role: None,
            parent_agent_id: None,
            team_id: None,
            reason: None,
        }]
    );
}

#[test]
fn the_reasons_have_their_wire_words() {
    assert_eq!(NoPlaceReason::LeadNotActive.as_str(), "lead_not_active");
    assert_eq!(NoPlaceReason::TeamGone.as_str(), "team_gone");
    assert_eq!(NoPlaceReason::RoleTaken.as_str(), "role_taken");
}

/// The probe of an agent's restore request sends empty expected sets, so it
/// stays a probe only while every set holds its target first.
#[test]
fn every_restore_set_holds_its_target_first() {
    let (rows, teams) = archived_team_of_five();

    for archived in &rows {
        let target = archived.row.agent_id;
        let set = restore_set(&rows, &teams, target).expect("a set");

        assert_eq!(set.agent_ids.first(), Some(&target), "{set:?}");
    }
}

/// The member takes the lead that its team has at the restore (0098 SC-008).
#[test]
fn a_member_archived_before_a_change_of_lead_comes_back_under_the_new_lead() {
    let (rows, teams) = archived_team_of_five();
    let new_lead = agent(30);
    let active = [
        ceo_row(),
        tree_row(
            new_lead,
            Some(Role::Lead),
            Some(agent(CEO)),
            Some(team_id(TEAM)),
        ),
    ];

    let places = restore(&active, &teams, &rows[1..], &[], 3).expect("places");

    assert_eq!(places[0].role, Some(Role::Member));
    assert_eq!(places[0].parent_agent_id, Some(new_lead));
}

/// A team without a lead, and its member 3 archived under the CEO.
fn archived_member_of_a_team_without_a_lead() -> (Vec<ArchivedRow>, Vec<Team>) {
    let rows = vec![archived(
        agent(3),
        Some(Role::Member),
        Some(agent(CEO)),
        Some(team_id(TEAM)),
        set_id(1),
    )];
    let team = Team::stored(
        team_id(TEAM),
        TeamName::parse("Web").expect("name"),
        None,
        None,
        Timestamp::from_unix_millis(1),
    );
    (rows, vec![team])
}

#[test]
fn a_member_of_a_team_without_a_lead_comes_back_under_the_ceo_or_the_person() {
    let (rows, teams) = archived_member_of_a_team_without_a_lead();

    let under_ceo = restore(&[ceo_row()], &teams, &rows, &[], 3).expect("places");
    let under_person = restore(&[], &teams, &rows, &[], 3).expect("places");

    assert_eq!(under_ceo[0].role, Some(Role::Member));
    assert_eq!(under_ceo[0].parent_agent_id, Some(agent(CEO)));
    assert_eq!(under_person[0].role, Some(Role::Member));
    assert_eq!(under_person[0].parent_agent_id, None);
}

#[test]
fn a_member_archived_before_its_team_got_a_lead_comes_back_under_that_lead() {
    let (rows, teams) = archived_member_of_a_team_without_a_lead();
    let lead = agent(30);
    let active = [
        ceo_row(),
        tree_row(
            lead,
            Some(Role::Lead),
            Some(agent(CEO)),
            Some(team_id(TEAM)),
        ),
    ];

    let places = restore(&active, &teams, &rows, &[], 3).expect("places");

    assert_eq!(places[0].parent_agent_id, Some(lead));
}

/// The CEO goes to the archive with the members of a team without a lead, and
/// both come back to their places.
#[test]
fn a_ceo_restores_with_the_members_of_a_team_without_a_lead() {
    let (mut rows, teams) = archived_member_of_a_team_without_a_lead();
    rows.push(archived(agent(CEO), Some(Role::Ceo), None, None, set_id(1)));

    let places = restore(&[], &teams, &rows, &[], CEO).expect("places");

    assert_eq!(place_of(&places, 3).role, Some(Role::Member));
    assert_eq!(place_of(&places, 3).parent_agent_id, Some(agent(CEO)));
}
