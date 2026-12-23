// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use hierarchy_domain::value_objects::TeamName;
use hierarchy_domain::{ArchivedRow, NoPlaceReason, Team, TreeRow};
use kernel::{ArchiveSetId, Timestamp};

use super::*;
use crate::common::interfaces::{ArchiveWrite, TreeExclusion};
use crate::common::ports::SubtreeActionError;

const CEO: u128 = 1;
const LEAD: u128 = 2;
const MEMBERS: [u128; 4] = [3, 4, 5, 6];
const OTHER_CEO: u128 = 7;
const ACTIVE: u128 = 8;
const GONE: u128 = 99;
const TEAM: u128 = 20;

fn agent(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn team(value: u128) -> TeamId {
    TeamId::from_u128(value)
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn never_called() -> ! {
    panic!("not used in these tests")
}

fn row(id: u128, role: Option<Role>, parent: Option<u128>, team_id: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: agent(id),
        name: format!("agent-{id}"),
        role,
        parent_agent_id: parent.map(agent),
        team_id: team_id.map(team),
    }
}

fn stored_team(id: u128, lead: u128) -> Team {
    Team::stored(
        team(id),
        TeamName::parse("web").expect("a team name"),
        None,
        agent(lead),
        Timestamp::from_unix_millis(1),
    )
}

fn archived_row(set: ArchiveSetId, tree_row: TreeRow) -> ArchivedRow {
    ArchivedRow {
        row: tree_row,
        set_id: set,
    }
}

/// The active tree and the archive in memory; a restore write moves the
/// agents that have a role back to the tree and counts the writes.
#[derive(Default)]
struct MemoryOffice {
    tree: Mutex<TreeSnapshot>,
    archived: Mutex<ArchivedSnapshot>,
    writes: Mutex<Vec<RestoreWrite>>,
}

impl HierarchyStore for MemoryOffice {
    fn snapshot(&self) -> Result<TreeSnapshot, HierarchyApplicationError> {
        Ok(locked(&self.tree).clone())
    }

    fn tree_exclusion(&self) -> TreeExclusion<'_> {
        static WRITES: Mutex<()> = Mutex::new(());
        TreeExclusion::new(&WRITES)
    }

    fn team_name_taken(&self, _key: &str) -> Result<bool, HierarchyApplicationError> {
        never_called()
    }

    fn save_team_and_place_lead_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _team: &Team,
        _parent_agent_id: Option<AgentId>,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn delete_team_and_unplace_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _team_id: TeamId,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn place_agent(
        &self,
        _agent_id: AgentId,
        _role: Option<Role>,
        _parent_agent_id: Option<AgentId>,
        _team_id: Option<TeamId>,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn team_name_of(
        &self,
        _team_id: TeamId,
    ) -> Result<Option<TeamName>, HierarchyApplicationError> {
        never_called()
    }
}

impl ArchiveStore for MemoryOffice {
    fn archived(&self) -> Result<ArchivedSnapshot, HierarchyApplicationError> {
        Ok(locked(&self.archived).clone())
    }

    fn write_archive_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _write: &ArchiveWrite,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn write_restore_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        write: &RestoreWrite,
    ) -> Result<(), HierarchyApplicationError> {
        let mut tree = locked(&self.tree);
        let mut archived = locked(&self.archived);
        for place in &write.places {
            archived
                .agents
                .retain(|entry| entry.row.agent_id != place.agent_id);
            if place.role.is_some() {
                tree.rows.push(TreeRow {
                    agent_id: place.agent_id,
                    name: String::new(),
                    role: place.role,
                    parent_agent_id: place.parent_agent_id,
                    team_id: place.team_id,
                });
            }
        }
        let (back, still): (Vec<Team>, Vec<Team>) = archived.teams.drain(..).partition(|team| {
            write
                .places
                .iter()
                .any(|place| Some(place.agent_id) == team.lead_agent_id())
        });
        archived.teams = still;
        tree.teams.extend(back);
        locked(&self.writes).push(write.clone());
        Ok(())
    }

    fn delete_teams_led_by_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _lead_agent_ids: &[AgentId],
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }
}

/// Names of the agents that exist, active or archived. A stop is never
/// asked for: a restore starts and stops nothing.
struct Agents(HashMap<AgentId, String>);

impl ArchiveAgents for Agents {
    fn name_of(&self, agent_id: AgentId) -> Result<Option<String>, String> {
        Ok(self.0.get(&agent_id).cloned())
    }

    fn stop_if_active(&self, _agent_id: AgentId) -> Result<(), SubtreeActionError> {
        never_called()
    }
}

#[derive(Default)]
struct Journal {
    entries: Mutex<Vec<(AgentId, String)>>,
}

impl ArchiveJournal for Journal {
    fn archived(&self, _agent_id: AgentId, _detail: &str) {
        never_called()
    }

    fn restored(&self, agent_id: AgentId, detail: &str) {
        locked(&self.entries).push((agent_id, detail.to_owned()));
    }
}

struct Fixture {
    office: Arc<MemoryOffice>,
    journal: Arc<Journal>,
    service: RestoreService,
}

/// An archived lead with its team and four members in one set, a loose agent
/// that is active, and an active CEO unless `with_ceo` is false.
fn fixture(with_ceo: bool) -> Fixture {
    let set = ArchiveSetId::from_u128(1);
    let mut archived_agents = vec![archived_row(
        set,
        row(LEAD, Some(Role::Lead), Some(CEO), Some(TEAM)),
    )];
    archived_agents.extend(MEMBERS.iter().map(|member| {
        archived_row(
            set,
            row(*member, Some(Role::Member), Some(LEAD), Some(TEAM)),
        )
    }));
    archived_agents.push(archived_row(
        ArchiveSetId::from_u128(2),
        row(OTHER_CEO, Some(Role::Ceo), None, None),
    ));
    let rows = if with_ceo {
        vec![row(CEO, Some(Role::Ceo), None, None)]
    } else {
        Vec::new()
    };
    let office = Arc::new(MemoryOffice {
        tree: Mutex::new(TreeSnapshot {
            rows,
            teams: Vec::new(),
        }),
        archived: Mutex::new(ArchivedSnapshot {
            agents: archived_agents,
            teams: vec![stored_team(TEAM, LEAD)],
        }),
        ..MemoryOffice::default()
    });
    let names = [CEO, LEAD, 3, 4, 5, 6, OTHER_CEO, ACTIVE]
        .into_iter()
        .map(|id| (agent(id), format!("agent-{id}")))
        .collect();
    let journal = Arc::new(Journal::default());
    let service = RestoreService::new(
        Arc::clone(&office) as Arc<dyn HierarchyStore>,
        Arc::clone(&office) as Arc<dyn ArchiveStore>,
        Arc::new(Agents(names)),
        Arc::clone(&journal) as Arc<dyn ArchiveJournal>,
    );
    Fixture {
        office,
        journal,
        service,
    }
}

fn request(agent_id: u128, agents: &[u128], teams: &[u128]) -> RestoreRequest {
    RestoreRequest {
        agent_id: agent(agent_id),
        expected: ArchiveSet {
            agent_ids: agents.iter().copied().map(agent).collect(),
            temp_ids: Vec::new(),
            team_ids: teams.iter().copied().map(team).collect(),
        },
    }
}

fn lead_and_members() -> Vec<u128> {
    let mut all = vec![LEAD];
    all.extend(MEMBERS);
    all
}

#[test]
fn a_lead_restores_with_its_four_members_and_its_team_under_the_active_ceo() {
    let f = fixture(true);

    let outcome = f
        .service
        .handle(&request(LEAD, &lead_and_members(), &[TEAM]))
        .expect("the restore");

    assert_eq!(outcome.restored.len(), 5);
    assert_eq!(outcome.team_id, Some(team(TEAM)));
    let lead = &outcome.restored[0];
    assert_eq!(lead.agent_id, agent(LEAD));
    assert_eq!(lead.parent_agent_id, Some(agent(CEO)));
    assert!(outcome.restored.iter().all(|place| place.reason.is_none()));
    assert_eq!(locked(&f.office.writes).len(), 1, "one transaction");
    assert_eq!(f.office.snapshot().expect("tree").teams.len(), 1);
    assert_eq!(f.office.archived().expect("archive").teams.len(), 0);
}

#[test]
fn a_restore_with_no_active_ceo_gives_the_lead_no_parent() {
    let f = fixture(false);

    let outcome = f
        .service
        .handle(&request(LEAD, &lead_and_members(), &[TEAM]))
        .expect("the restore");

    assert_eq!(outcome.restored[0].parent_agent_id, None);
}

#[test]
fn a_stale_set_answers_with_the_current_set_and_changes_nothing() {
    let f = fixture(true);

    let error = f
        .service
        .handle(&request(LEAD, &[LEAD, 3], &[TEAM]))
        .expect_err("a stale set");

    let RestoreError::Stale(current) = error else {
        panic!("expected a stale answer, got {error:?}");
    };
    assert_eq!(current.agent_ids.len(), 5);
    assert_eq!(current.team_ids, vec![team(TEAM)]);
    assert_eq!(locked(&f.office.writes).len(), 0);
    assert_eq!(f.office.archived().expect("archive").agents.len(), 6);
}

#[test]
fn a_stale_team_changes_nothing() {
    let f = fixture(true);

    let error = f
        .service
        .handle(&request(LEAD, &lead_and_members(), &[]))
        .expect_err("a stale team");

    assert!(matches!(error, RestoreError::Stale(_)));
    assert_eq!(locked(&f.office.writes).len(), 0);
}

#[test]
fn a_restore_of_an_active_agent_is_a_conflict() {
    let f = fixture(true);

    let error = f
        .service
        .handle(&request(ACTIVE, &[ACTIVE], &[]))
        .expect_err("an active agent");

    assert!(matches!(error, RestoreError::Conflict(_)));
}

#[test]
fn an_agent_that_is_gone_is_not_found() {
    let f = fixture(true);

    let error = f
        .service
        .handle(&request(GONE, &[GONE], &[]))
        .expect_err("a gone agent");

    assert!(matches!(error, RestoreError::NotFound(_)));
}

#[test]
fn a_ceo_is_refused_while_an_active_ceo_exists_and_nothing_changes() {
    let f = fixture(true);

    let error = f
        .service
        .handle(&request(OTHER_CEO, &[OTHER_CEO], &[]))
        .expect_err("a second CEO");

    assert_eq!(error, RestoreError::CeoExists);
    assert_eq!(locked(&f.office.writes).len(), 0);
}

#[test]
fn a_member_whose_lead_is_archived_comes_back_without_a_role_and_says_why() {
    let f = fixture(true);

    let outcome = f
        .service
        .handle(&request(3, &[3], &[]))
        .expect("the restore");

    assert_eq!(outcome.restored[0].role, None);
    assert_eq!(
        outcome.restored[0].reason,
        Some(NoPlaceReason::LeadNotActive)
    );
    assert_eq!(outcome.team_id, None);
    let entries = locked(&f.journal.entries).clone();
    assert_eq!(
        entries,
        vec![(
            agent(3),
            "place: no team (its lead is not active)".to_owned()
        )]
    );
}

#[test]
fn one_restore_entry_names_the_place_of_each_restored_agent() {
    let f = fixture(true);

    f.service
        .handle(&request(LEAD, &lead_and_members(), &[TEAM]))
        .expect("the restore");

    let entries = locked(&f.journal.entries).clone();
    assert_eq!(entries.len(), 5);
    assert_eq!(
        entries[0],
        (agent(LEAD), "place: lead of team web".to_owned())
    );
    assert_eq!(entries[1].1, "place: member of team web");
}

#[test]
fn a_restore_starts_stops_and_wakes_no_agent() {
    // `Agents::stop_if_active` panics when called; the restore only reads names.
    let f = fixture(true);

    f.service
        .handle(&request(LEAD, &lead_and_members(), &[TEAM]))
        .expect("the restore");
}
