// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use hierarchy_domain::value_objects::TeamName;
use hierarchy_domain::{Hold, HoldScope, HoldSetter, LimitRefusal, RateLimits};
use kernel::Timestamp;

use super::*;
use crate::common::interfaces::{HoldStore, TreeExclusion};
use crate::common::ports::{
    HoldClock, HoldJournal, HoldNotifier, KnownProjects, PlaceChangeJournal, RateLimitSource,
    TempAgents,
};

const NOW_MILLIS: i64 = 1_700_000_000_000;
const CEO: u128 = 1;
const WEB_LEAD: u128 = 2;
const WEB_MEMBER: u128 = 3;
const WEB_OTHER: u128 = 4;
const TEMP: u128 = 5;
const API_LEAD: u128 = 6;
const LOOSE: u128 = 7;
const WEB: u128 = 10;
const API: u128 = 20;

fn agent(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn team(value: u128) -> TeamId {
    TeamId::from_u128(value)
}

fn project(value: u128) -> ProjectId {
    ProjectId::from_uuid_text(&format!("{value:032x}")).expect("a project id")
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn never_called() -> ! {
    panic!("not used in these tests")
}

fn row(agent_id: u128, role: Option<Role>, parent: Option<u128>, team_id: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: agent(agent_id),
        name: format!("agent-{agent_id}"),
        role,
        parent_agent_id: parent.map(agent),
        team_id: team_id.map(team),
    }
}

fn stored_team(id: u128, name: &str, project_id: u128, lead: u128) -> Team {
    Team::stored(
        team(id),
        TeamName::parse(name).expect("a team name"),
        Some(project(project_id)),
        agent(lead),
        Timestamp::from_unix_millis(id.try_into().expect("a small id")),
    )
}

/// A CEO; the team web with its lead, two members, and a temp under the
/// first member (stored, like every temp, as a member of its parent's
/// team); the team api with its lead; one agent without a place.
fn office() -> TreeSnapshot {
    TreeSnapshot {
        rows: vec![
            row(CEO, Some(Role::Ceo), None, None),
            row(WEB_LEAD, Some(Role::Lead), Some(CEO), Some(WEB)),
            row(WEB_MEMBER, Some(Role::Member), Some(WEB_LEAD), Some(WEB)),
            row(WEB_OTHER, Some(Role::Member), Some(WEB_LEAD), Some(WEB)),
            row(TEMP, Some(Role::Member), Some(WEB_MEMBER), Some(WEB)),
            row(API_LEAD, Some(Role::Lead), Some(CEO), Some(API)),
            row(LOOSE, None, None, None),
        ],
        teams: vec![
            stored_team(WEB, "web", 1, WEB_LEAD),
            stored_team(API, "api", 2, API_LEAD),
        ],
    }
}

/// The tree and the holds in memory; a place-change write applies to them
/// unless the write is set to fail.
#[derive(Default)]
struct MemoryOffice {
    tree: Mutex<TreeSnapshot>,
    holds: Mutex<Vec<Hold>>,
    writes: Mutex<Vec<PlaceChangeWrite>>,
    fail_write: AtomicBool,
    tree_writes: Mutex<()>,
}

impl MemoryOffice {
    fn tree(&self) -> TreeSnapshot {
        locked(&self.tree).clone()
    }

    fn row(&self, agent_id: u128) -> TreeRow {
        self.tree()
            .rows
            .into_iter()
            .find(|row| row.agent_id == agent(agent_id))
            .expect("the agent row")
    }

    fn writes(&self) -> Vec<PlaceChangeWrite> {
        locked(&self.writes).clone()
    }
}

impl HierarchyStore for MemoryOffice {
    fn snapshot(&self) -> Result<TreeSnapshot, HierarchyApplicationError> {
        Ok(self.tree())
    }

    fn tree_exclusion(&self) -> TreeExclusion<'_> {
        TreeExclusion::new(&self.tree_writes)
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

impl PlaceChangeStore for MemoryOffice {
    fn write_place_change_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        write: &PlaceChangeWrite,
    ) -> Result<(), HierarchyApplicationError> {
        if self.fail_write.load(Ordering::SeqCst) {
            return Err(HierarchyApplicationError::Storage("disk full".to_owned()));
        }
        let mut tree = locked(&self.tree);
        for moved in &write.rows {
            if let Some(row) = tree
                .rows
                .iter_mut()
                .find(|row| row.agent_id == moved.agent_id)
            {
                row.clone_from(moved);
            }
        }
        for changed in &write.teams {
            if let Some(team) = tree.teams.iter_mut().find(|team| team.id() == changed.id()) {
                team.clone_from(changed);
            }
        }
        tree.teams
            .retain(|team| Some(team.id()) != write.deleted_team);
        locked(&self.holds).extend(write.kept_holds.iter().cloned());
        locked(&self.writes).push(write.clone());
        Ok(())
    }
}

impl HoldStore for MemoryOffice {
    fn load_holds(&self) -> Result<Vec<Hold>, HierarchyApplicationError> {
        Ok(locked(&self.holds).clone())
    }

    fn save_hold(&self, _hold: &Hold) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn delete_hold(&self, _scope: HoldScope) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn delete_agent_holds(&self, _agent_ids: &[AgentId]) -> Result<(), HierarchyApplicationError> {
        never_called()
    }
}

/// The ports the hold service needs; only `held` is looked at.
#[derive(Default)]
struct HoldPorts {
    held: Mutex<Vec<Hold>>,
}

impl HoldJournal for HoldPorts {
    fn held(&self, hold: &Hold) {
        locked(&self.held).push(hold.clone());
    }

    fn released(&self, _scope: HoldScope) {}

    fn storage_failed(&self, _message: &str) {}
}

impl HoldNotifier for HoldPorts {
    fn auto_held(&self, _agent: AgentId, _limit: &LimitRefusal) {}

    fn resume_held(&self, _agent: AgentId, _reason: &str) {}
}

impl HoldClock for HoldPorts {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(NOW_MILLIS)
    }

    fn steady_now(&self) -> Timestamp {
        Timestamp::from_unix_millis(NOW_MILLIS)
    }
}

impl RateLimitSource for HoldPorts {
    fn limits(&self) -> RateLimits {
        RateLimits::default()
    }
}

struct Temps(HashSet<AgentId>);

impl TempAgents for Temps {
    fn temp_ids(&self) -> Result<HashSet<AgentId>, String> {
        Ok(self.0.clone())
    }
}

/// The projects 1 and 2 exist; the journal keeps each entry as text.
#[derive(Default)]
struct OfficePorts {
    entries: Mutex<Vec<String>>,
}

impl KnownProjects for OfficePorts {
    fn exists(&self, project_id: ProjectId) -> Result<bool, String> {
        Ok([project(1), project(2)].contains(&project_id))
    }
}

impl PlaceChangeJournal for OfficePorts {
    fn agent_moved(&self, agent_id: AgentId, detail: &str) {
        locked(&self.entries).push(format!("{agent_id}: {detail}"));
    }

    fn team_moved(
        &self,
        lead_agent_id: AgentId,
        team_name: &str,
        from: Option<ProjectId>,
        to: Option<ProjectId>,
    ) {
        locked(&self.entries).push(format!(
            "{lead_agent_id}: {team_name} {:?} -> {:?}",
            from.is_some(),
            to.is_some()
        ));
    }
}

struct Fixture {
    office: Arc<MemoryOffice>,
    ports: Arc<HoldPorts>,
    office_ports: Arc<OfficePorts>,
    holds: Arc<HoldService>,
    service: PlaceChangeService,
}

fn fixture_with_holds(holds: Vec<Hold>) -> Fixture {
    let office = Arc::new(MemoryOffice {
        tree: Mutex::new(office()),
        holds: Mutex::new(holds),
        ..MemoryOffice::default()
    });
    let ports = Arc::new(HoldPorts::default());
    let holds = Arc::new(
        HoldService::new(
            Arc::clone(&office) as Arc<dyn HoldStore>,
            Arc::clone(&ports) as Arc<dyn RateLimitSource>,
            Arc::clone(&ports) as Arc<dyn HoldJournal>,
            Arc::clone(&ports) as Arc<dyn HoldNotifier>,
            Arc::clone(&ports) as Arc<dyn HoldClock>,
        )
        .expect("the hold service"),
    );
    let office_ports = Arc::new(OfficePorts::default());
    let service = PlaceChangeService::new(
        Arc::clone(&office) as Arc<dyn HierarchyStore>,
        Arc::clone(&office) as Arc<dyn PlaceChangeStore>,
        Arc::clone(&holds),
        PlaceChangePorts {
            temps: Arc::new(Temps(HashSet::from([agent(TEMP)]))),
            projects: Arc::clone(&office_ports) as Arc<dyn KnownProjects>,
            journal: Arc::clone(&office_ports) as Arc<dyn PlaceChangeJournal>,
        },
    );
    Fixture {
        office,
        ports,
        office_ports,
        holds,
        service,
    }
}

fn fixture() -> Fixture {
    fixture_with_holds(Vec::new())
}

fn user_hold(agent_id: u128, reason: Option<&str>) -> Hold {
    Hold {
        scope: HoldScope::Agent(agent(agent_id)),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(NOW_MILLIS - 1),
        reason: reason.map(str::to_owned),
    }
}

fn member_move(agent_id: u128, to: Option<u128>) -> PlaceChangeRequest {
    PlaceChangeRequest::AgentMove {
        agent_id: agent(agent_id),
        team_id: to.map(team),
        expected_team_id: Some(team(WEB)),
        expected_role: Some(Role::Member),
    }
}

#[test]
fn an_agent_move_places_the_member_under_the_new_lead_and_keeps_its_temp() {
    let f = fixture();

    let outcome = f
        .service
        .handle(member_move(WEB_MEMBER, Some(API)))
        .expect("the move");

    assert_eq!(
        f.office.row(WEB_MEMBER),
        row(WEB_MEMBER, Some(Role::Member), Some(API_LEAD), Some(API))
    );
    assert_eq!(
        f.office.row(TEMP),
        row(TEMP, Some(Role::Member), Some(WEB_MEMBER), Some(API))
    );
    assert_eq!(outcome.changed.len(), 2);
    assert_eq!(
        outcome.changed[0].before,
        row(WEB_MEMBER, Some(Role::Member), Some(WEB_LEAD), Some(WEB))
    );
    assert_eq!(outcome.changed[1].after, f.office.row(TEMP));
}

#[test]
fn an_agent_move_to_no_team_leaves_the_agent_without_a_role() {
    let f = fixture();

    f.service
        .handle(member_move(WEB_MEMBER, None))
        .expect("the move");

    assert_eq!(f.office.row(WEB_MEMBER), row(WEB_MEMBER, None, None, None));
}

#[test]
fn an_agent_move_with_a_stale_place_is_a_conflict_that_names_the_current_place() {
    let f = fixture();
    let request = PlaceChangeRequest::AgentMove {
        agent_id: agent(LOOSE),
        team_id: Some(team(API)),
        expected_team_id: Some(team(WEB)),
        expected_role: Some(Role::Member),
    };

    let error = f.service.handle(request).expect_err("a stale move");

    assert_eq!(
        error,
        HierarchyApplicationError::Conflict(
            "agent-7 changed its place: it is now no role in no team".to_owned()
        )
    );
    assert_eq!(f.office.writes(), Vec::new());
}

#[test]
fn an_agent_move_of_a_gone_agent_or_to_a_gone_team_is_not_found() {
    let f = fixture();

    let gone_agent = f.service.handle(member_move(99, Some(API)));
    let gone_team = f.service.handle(member_move(WEB_MEMBER, Some(99)));

    assert!(matches!(
        gone_agent,
        Err(HierarchyApplicationError::NotFound(_))
    ));
    assert!(matches!(
        gone_team,
        Err(HierarchyApplicationError::NotFound(_))
    ));
    assert_eq!(f.office.writes(), Vec::new());
}

#[test]
fn an_agent_move_of_a_lead_the_ceo_or_a_temp_is_refused() {
    let f = fixture();
    let refusals = [
        (WEB_LEAD, Some(WEB), Some(Role::Lead)),
        (CEO, None, Some(Role::Ceo)),
        (TEMP, Some(WEB), Some(Role::Member)),
    ]
    .map(|(agent_id, expected_team, expected_role)| {
        f.service.handle(PlaceChangeRequest::AgentMove {
            agent_id: agent(agent_id),
            team_id: Some(team(API)),
            expected_team_id: expected_team.map(team),
            expected_role,
        })
    });

    for refusal in refusals {
        assert!(
            matches!(refusal, Err(HierarchyApplicationError::Refused(_))),
            "{refusal:?}"
        );
    }
    assert_eq!(f.office.writes(), Vec::new());
}

#[test]
fn a_failed_write_changes_neither_the_tree_nor_the_holds() {
    let f = fixture_with_holds(vec![user_hold(WEB_LEAD, None)]);
    f.office.fail_write.store(true, Ordering::SeqCst);

    let error = f
        .service
        .handle(member_move(WEB_MEMBER, Some(API)))
        .expect_err("a failed write");

    assert!(matches!(error, HierarchyApplicationError::Storage(_)));
    assert_eq!(f.office.tree(), office());
    assert_eq!(f.holds.list().agents.len(), 1);
    assert_eq!(*locked(&f.ports.held), Vec::new());
}

#[test]
fn a_member_that_leaves_a_held_lead_keeps_a_hold_of_its_own_and_its_temp_stays_covered() {
    let f = fixture_with_holds(vec![user_hold(WEB_LEAD, Some("lead hold"))]);

    let outcome = f
        .service
        .handle(member_move(WEB_MEMBER, Some(API)))
        .expect("the move");

    let kept = Hold {
        reason: Some("lead hold; kept on a change of place".to_owned()),
        since: Timestamp::from_unix_millis(NOW_MILLIS),
        ..user_hold(WEB_MEMBER, None)
    };
    assert_eq!(outcome.kept_holds.len(), 1);
    assert_eq!(f.office.writes()[0].kept_holds, vec![kept.clone()]);
    assert_eq!(*locked(&f.ports.held), vec![kept.clone()]);
    assert!(f.holds.list().agents.contains(&kept));
}

#[test]
fn an_agent_moved_under_a_held_lead_is_named_as_covered() {
    let f = fixture_with_holds(vec![user_hold(API_LEAD, None)]);

    let outcome = f
        .service
        .handle(member_move(WEB_MEMBER, Some(API)))
        .expect("the move");

    assert_eq!(outcome.kept_holds, Vec::new());
    assert!(
        outcome
            .covered_by
            .contains(&(agent(WEB_MEMBER), agent(API_LEAD)))
    );
}

#[test]
fn a_team_move_changes_only_the_team_project() {
    let f = fixture();

    let outcome = f
        .service
        .handle(PlaceChangeRequest::TeamMove {
            team_id: team(WEB),
            project_id: None,
            expected_project_id: Some(project(1)),
        })
        .expect("the move");

    let moved = f.office.tree();
    assert_eq!(moved.teams[0].project_id(), None);
    assert_eq!(moved.rows, office().rows);
    assert_eq!(outcome.changed, Vec::new());
}

#[test]
fn a_team_move_with_a_stale_project_is_a_conflict() {
    let f = fixture();

    let error = f
        .service
        .handle(PlaceChangeRequest::TeamMove {
            team_id: team(WEB),
            project_id: None,
            expected_project_id: Some(project(2)),
        })
        .expect_err("a stale move");

    assert!(matches!(error, HierarchyApplicationError::Conflict(_)));
    assert_eq!(f.office.writes(), Vec::new());
}

#[test]
fn a_lead_change_puts_the_members_and_the_staying_old_lead_under_the_new_lead() {
    let f = fixture();

    f.service
        .handle(PlaceChangeRequest::LeadChange {
            team_id: team(WEB),
            new_lead_id: agent(WEB_MEMBER),
            old_lead_stays: true,
            expected_lead_id: Some(agent(WEB_LEAD)),
        })
        .expect("the lead change");

    let new_lead = Some(WEB_MEMBER);
    assert_eq!(
        f.office.row(WEB_MEMBER),
        row(WEB_MEMBER, Some(Role::Lead), Some(CEO), Some(WEB))
    );
    assert_eq!(
        f.office.row(WEB_LEAD),
        row(WEB_LEAD, Some(Role::Member), new_lead, Some(WEB))
    );
    assert_eq!(
        f.office.row(WEB_OTHER),
        row(WEB_OTHER, Some(Role::Member), new_lead, Some(WEB))
    );
    assert_eq!(
        f.office.row(TEMP),
        row(TEMP, Some(Role::Member), Some(WEB_MEMBER), Some(WEB))
    );
    assert_eq!(
        f.office.tree().teams[0].lead_agent_id(),
        Some(agent(WEB_MEMBER))
    );
}

#[test]
fn a_lead_change_with_a_stale_lead_is_a_conflict_and_a_temp_cannot_lead() {
    let f = fixture();

    let stale = f.service.handle(PlaceChangeRequest::LeadChange {
        team_id: team(WEB),
        new_lead_id: agent(WEB_MEMBER),
        old_lead_stays: false,
        expected_lead_id: Some(agent(WEB_OTHER)),
    });
    let temp = f.service.handle(PlaceChangeRequest::LeadChange {
        team_id: team(WEB),
        new_lead_id: agent(TEMP),
        old_lead_stays: false,
        expected_lead_id: Some(agent(WEB_LEAD)),
    });

    assert_eq!(
        stale,
        Err(HierarchyApplicationError::Conflict(
            "the team web changed its lead: it is now agent-2".to_owned()
        ))
    );
    assert!(matches!(temp, Err(HierarchyApplicationError::Refused(_))));
    assert_eq!(f.office.writes(), Vec::new());
}

#[test]
fn a_team_delete_unplaces_the_lead_and_the_members_and_keeps_the_temp_under_its_parent() {
    let f = fixture();

    f.service
        .handle(PlaceChangeRequest::TeamDelete {
            team_id: team(WEB),
            confirm: true,
            expected_agent_ids: None,
        })
        .expect("the delete");

    for unplaced in [WEB_LEAD, WEB_MEMBER, WEB_OTHER] {
        assert_eq!(f.office.row(unplaced), row(unplaced, None, None, None));
    }
    assert_eq!(
        f.office.row(TEMP),
        row(TEMP, Some(Role::Member), Some(WEB_MEMBER), None)
    );
    assert_eq!(f.office.writes()[0].deleted_team, Some(team(WEB)));
    assert_eq!(f.office.tree().teams.len(), 1);
}

/// 0074 D19: a delete that names the agents it takes out of the team runs
/// only while the team still holds exactly those agents.
#[test]
fn a_team_delete_with_a_moved_agent_set_is_stale_and_one_with_the_current_set_runs() {
    let f = fixture();
    let before_the_move = vec![agent(WEB_LEAD), agent(WEB_MEMBER)];
    let current = vec![
        agent(TEMP),
        agent(WEB_OTHER),
        agent(WEB_MEMBER),
        agent(WEB_LEAD),
    ];

    let stale = f.service.handle(PlaceChangeRequest::TeamDelete {
        team_id: team(WEB),
        confirm: true,
        expected_agent_ids: Some(before_the_move),
    });

    assert!(matches!(stale, Err(HierarchyApplicationError::Conflict(_))));
    assert_eq!(f.office.writes(), Vec::new());
    f.service
        .handle(PlaceChangeRequest::TeamDelete {
            team_id: team(WEB),
            confirm: true,
            expected_agent_ids: Some(current),
        })
        .expect("the delete with the current set");
    assert_eq!(f.office.writes()[0].deleted_team, Some(team(WEB)));
}

#[test]
fn an_unconfirmed_team_delete_and_a_gone_team_change_nothing() {
    let f = fixture();

    let unconfirmed = f.service.handle(PlaceChangeRequest::TeamDelete {
        team_id: team(WEB),
        confirm: false,
        expected_agent_ids: None,
    });
    let gone = f.service.handle(PlaceChangeRequest::TeamDelete {
        team_id: team(99),
        confirm: true,
        expected_agent_ids: None,
    });

    assert!(matches!(
        unconfirmed,
        Err(HierarchyApplicationError::Invalid(_))
    ));
    assert!(matches!(gone, Err(HierarchyApplicationError::NotFound(_))));
    assert_eq!(f.office.writes(), Vec::new());
}

#[test]
fn each_moved_agent_gets_one_entry_naming_its_old_and_new_place_and_its_kept_hold() {
    let f = fixture_with_holds(vec![user_hold(WEB_LEAD, Some("lead hold"))]);

    f.service
        .handle(member_move(WEB_MEMBER, Some(API)))
        .expect("the move");

    assert_eq!(
        *locked(&f.office_ports.entries),
        vec![format!(
            "{}: team: web -> api; role: member -> member; parent: agent-2 -> agent-6; \
             hold kept: lead hold; kept on a change of place",
            agent(WEB_MEMBER)
        )]
    );
}

#[test]
fn a_team_move_to_a_gone_project_is_not_found_and_a_move_records_the_lead() {
    let f = fixture();

    let gone = f.service.handle(PlaceChangeRequest::TeamMove {
        team_id: team(WEB),
        project_id: Some(project(9)),
        expected_project_id: Some(project(1)),
    });
    f.service
        .handle(PlaceChangeRequest::TeamMove {
            team_id: team(WEB),
            project_id: Some(project(2)),
            expected_project_id: Some(project(1)),
        })
        .expect("the move");

    assert!(matches!(gone, Err(HierarchyApplicationError::NotFound(_))));
    assert_eq!(
        *locked(&f.office_ports.entries),
        vec![format!("{}: web true -> true", agent(WEB_LEAD))]
    );
}
