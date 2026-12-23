// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use hierarchy_domain::value_objects::TeamName;
use hierarchy_domain::{
    ArchivedRow, Hold, HoldScope, HoldSetter, LimitRefusal, RateLimits, Role, Team, TreeRow,
};
use kernel::Timestamp;

use super::*;
use crate::commands::place_change::{PlaceChangeRequest, PlaceChangeService};
use crate::common::interfaces::{
    ArchivedSnapshot, HoldStore, PlaceChangeStore, PlaceChangeWrite, RestoreWrite, TreeExclusion,
};
use crate::common::ports::{
    ArchiveAgents, ArchiveJournal, HoldClock, HoldJournal, HoldNotifier, KnownProjects,
    PlaceChangeJournal, PlaceChangePorts, RateLimitSource, SubtreeActionError, TempAgents,
};

const NOW_MILLIS: i64 = 1_700_000_000_000;
const CEO: u128 = 1;
const WEB_LEAD: u128 = 2;
const WEB_MEMBER: u128 = 3;
const WEB_OTHER: u128 = 4;
const TEMP: u128 = 5;
const API_LEAD: u128 = 6;
const API_MEMBER: u128 = 7;
const LOOSE: u128 = 8;
const GONE: u128 = 99;
const WEB: u128 = 10;
const API: u128 = 20;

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

fn row(agent_id: u128, role: Option<Role>, parent: Option<u128>, team_id: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: agent(agent_id),
        name: format!("agent-{agent_id}"),
        role,
        parent_agent_id: parent.map(agent),
        team_id: team_id.map(team),
    }
}

fn stored_team(id: u128, name: &str, lead: u128) -> Team {
    Team::stored(
        team(id),
        TeamName::parse(name).expect("a team name"),
        None,
        agent(lead),
        Timestamp::from_unix_millis(id.try_into().expect("a small id")),
    )
}

/// A CEO; the team web with its lead, two members, and a temp under the
/// first member; the team api with its lead and one member. The agent without
/// a role is not in the tree, as the store reads it.
fn office() -> TreeSnapshot {
    TreeSnapshot {
        rows: vec![
            row(CEO, Some(Role::Ceo), None, None),
            row(WEB_LEAD, Some(Role::Lead), Some(CEO), Some(WEB)),
            row(WEB_MEMBER, Some(Role::Member), Some(WEB_LEAD), Some(WEB)),
            row(WEB_OTHER, Some(Role::Member), Some(WEB_LEAD), Some(WEB)),
            row(TEMP, Some(Role::Member), Some(WEB_MEMBER), Some(WEB)),
            row(API_LEAD, Some(Role::Lead), Some(CEO), Some(API)),
            row(API_MEMBER, Some(Role::Member), Some(API_LEAD), Some(API)),
        ],
        teams: vec![
            stored_team(WEB, "web", WEB_LEAD),
            stored_team(API, "api", API_LEAD),
        ],
    }
}

/// The active tree, the archived agents and teams, and the holds in memory.
/// An archive write moves the agents of the set, and the teams they lead,
/// from the first to the second, as the repository does.
#[derive(Default)]
struct MemoryOffice {
    tree: Mutex<TreeSnapshot>,
    archived: Mutex<ArchivedSnapshot>,
    holds: Mutex<Vec<Hold>>,
    archive_writes: Mutex<Vec<ArchiveWrite>>,
    tree_writes: Mutex<()>,
    fail_archive_write: AtomicBool,
}

impl MemoryOffice {
    fn tree(&self) -> TreeSnapshot {
        locked(&self.tree).clone()
    }

    fn archived(&self) -> ArchivedSnapshot {
        locked(&self.archived).clone()
    }

    fn archive_writes(&self) -> Vec<ArchiveWrite> {
        locked(&self.archive_writes).clone()
    }

    fn holds(&self) -> Vec<Hold> {
        locked(&self.holds).clone()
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

impl ArchiveStore for MemoryOffice {
    fn archived(&self) -> Result<ArchivedSnapshot, HierarchyApplicationError> {
        Ok(MemoryOffice::archived(self))
    }

    fn write_archive_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        write: &ArchiveWrite,
    ) -> Result<(), HierarchyApplicationError> {
        if self.fail_archive_write.load(Ordering::SeqCst) {
            return Err(HierarchyApplicationError::Storage("disk full".to_owned()));
        }
        let mut tree = locked(&self.tree);
        let mut archived = locked(&self.archived);
        let (gone, kept): (Vec<TreeRow>, Vec<TreeRow>) = tree
            .rows
            .drain(..)
            .partition(|row| write.agent_ids.contains(&row.agent_id));
        tree.rows = kept;
        archived
            .agents
            .extend(gone.into_iter().map(|row| ArchivedRow {
                row,
                set_id: write.set_id,
            }));
        let (archived_teams, active_teams): (Vec<Team>, Vec<Team>) =
            tree.teams.drain(..).partition(|team| {
                team.lead_agent_id()
                    .is_some_and(|lead| write.agent_ids.contains(&lead))
            });
        tree.teams = active_teams;
        archived.teams.extend(archived_teams);
        locked(&self.holds).extend(write.kept_holds.iter().cloned());
        locked(&self.archive_writes).push(write.clone());
        Ok(())
    }

    fn write_restore_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _write: &RestoreWrite,
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }

    fn delete_teams_led_by_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _lead_agent_ids: &[AgentId],
    ) -> Result<(), HierarchyApplicationError> {
        never_called()
    }
}

impl PlaceChangeStore for MemoryOffice {
    fn write_place_change_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        write: &PlaceChangeWrite,
    ) -> Result<(), HierarchyApplicationError> {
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
        Ok(())
    }
}

impl HoldStore for MemoryOffice {
    fn load_holds(&self) -> Result<Vec<Hold>, HierarchyApplicationError> {
        Ok(self.holds())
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

/// The agents of the office: the names, the stops that were asked for, the
/// ones whose stop fails, and an optional gate that holds a stop until the
/// test lets it go.
#[derive(Default)]
struct Agents {
    names: HashMap<AgentId, String>,
    failing: HashSet<AgentId>,
    stops: Mutex<Vec<AgentId>>,
    entered: Mutex<Option<Sender<()>>>,
    release: Mutex<Option<Receiver<()>>>,
}

impl ArchiveAgents for Agents {
    fn name_of(&self, agent_id: AgentId) -> Result<Option<String>, String> {
        Ok(self.names.get(&agent_id).cloned())
    }

    fn stop_if_active(&self, agent_id: AgentId) -> Result<(), SubtreeActionError> {
        locked(&self.stops).push(agent_id);
        if let Some(entered) = locked(&self.entered).take() {
            entered.send(()).expect("the test listens");
        }
        if let Some(release) = locked(&self.release).take() {
            release.recv().expect("the test releases the stop");
        }
        if self.failing.contains(&agent_id) {
            return Err(SubtreeActionError("the CLI did not exit".to_owned()));
        }
        Ok(())
    }
}

struct Temps(HashSet<AgentId>);

impl TempAgents for Temps {
    fn temp_ids(&self) -> Result<HashSet<AgentId>, String> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
struct Journal {
    entries: Mutex<Vec<(AgentId, String)>>,
}

impl ArchiveJournal for Journal {
    fn archived(&self, agent_id: AgentId, detail: &str) {
        locked(&self.entries).push((agent_id, detail.to_owned()));
    }

    fn restored(&self, _agent_id: AgentId, _detail: &str) {
        never_called()
    }
}

struct Projects;

impl KnownProjects for Projects {
    fn exists(&self, _project_id: kernel::ProjectId) -> Result<bool, String> {
        Ok(true)
    }
}

struct NoPlaceJournal;

impl PlaceChangeJournal for NoPlaceJournal {
    fn agent_moved(&self, _agent_id: AgentId, _detail: &str) {}

    fn team_moved(
        &self,
        _lead_agent_id: AgentId,
        _team_name: &str,
        _from: Option<kernel::ProjectId>,
        _to: Option<kernel::ProjectId>,
    ) {
    }
}

struct Fixture {
    office: Arc<MemoryOffice>,
    agents: Arc<Agents>,
    journal: Arc<Journal>,
    holds: Arc<HoldService>,
    service: ArchiveService,
}

fn named_agents() -> HashMap<AgentId, String> {
    [
        CEO, WEB_LEAD, WEB_MEMBER, WEB_OTHER, TEMP, API_LEAD, API_MEMBER, LOOSE,
    ]
    .into_iter()
    .map(|id| (agent(id), format!("agent-{id}")))
    .collect()
}

fn fixture_with(holds: Vec<Hold>, agents: Agents) -> Fixture {
    let office = Arc::new(MemoryOffice {
        tree: Mutex::new(office()),
        holds: Mutex::new(holds),
        ..MemoryOffice::default()
    });
    let hold_ports = Arc::new(HoldPorts::default());
    let holds = Arc::new(
        HoldService::new(
            Arc::clone(&office) as Arc<dyn HoldStore>,
            Arc::clone(&hold_ports) as Arc<dyn RateLimitSource>,
            Arc::clone(&hold_ports) as Arc<dyn HoldJournal>,
            Arc::clone(&hold_ports) as Arc<dyn HoldNotifier>,
            Arc::clone(&hold_ports) as Arc<dyn HoldClock>,
        )
        .expect("the hold service"),
    );
    let agents = Arc::new(agents);
    let journal = Arc::new(Journal::default());
    let service = ArchiveService::new(
        Arc::clone(&office) as Arc<dyn HierarchyStore>,
        Arc::clone(&office) as Arc<dyn ArchiveStore>,
        Arc::clone(&holds),
        ArchivePorts {
            agents: Arc::clone(&agents) as Arc<dyn ArchiveAgents>,
            temps: Arc::new(Temps(HashSet::from([agent(TEMP)]))),
            journal: Arc::clone(&journal) as Arc<dyn ArchiveJournal>,
        },
    );
    Fixture {
        office,
        agents,
        journal,
        holds,
        service,
    }
}

fn fixture() -> Fixture {
    fixture_with(
        Vec::new(),
        Agents {
            names: named_agents(),
            ..Agents::default()
        },
    )
}

fn expected(agents: &[u128], temps: &[u128], teams: &[u128]) -> ArchiveSet {
    ArchiveSet {
        agent_ids: agents.iter().copied().map(agent).collect(),
        temp_ids: temps.iter().copied().map(agent).collect(),
        team_ids: teams.iter().copied().map(team).collect(),
    }
}

fn request(agent_id: u128, expected: ArchiveSet) -> ArchiveRequest {
    ArchiveRequest {
        agent_id: agent(agent_id),
        expected,
    }
}

fn user_hold(agent_id: u128, reason: Option<&str>) -> Hold {
    Hold {
        scope: HoldScope::Agent(agent(agent_id)),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(NOW_MILLIS - 1),
        reason: reason.map(str::to_owned),
    }
}

fn archived_ids(office: &MemoryOffice) -> HashSet<AgentId> {
    office
        .archived()
        .agents
        .iter()
        .map(|archived| archived.row.agent_id)
        .collect()
}

#[test]
fn an_agent_without_a_role_archives_alone_and_leaves_no_other_agent() {
    let f = fixture();

    let outcome = f
        .service
        .handle(&request(LOOSE, expected(&[LOOSE], &[], &[])))
        .expect("the archive");

    assert_eq!(outcome.archived, vec![agent(LOOSE)]);
    assert_eq!(f.office.archive_writes().len(), 1);
    assert_eq!(f.office.tree().rows.len(), 7, "the tree keeps its rows");
}

#[test]
fn a_lead_with_members_archives_the_lead_the_members_and_the_team_and_ends_the_temp() {
    let f = fixture();

    let outcome = f
        .service
        .handle(&request(
            WEB_LEAD,
            expected(&[WEB_LEAD, WEB_MEMBER, WEB_OTHER], &[TEMP], &[WEB]),
        ))
        .expect("the archive");

    assert_eq!(
        archived_ids(&f.office),
        HashSet::from([agent(WEB_LEAD), agent(WEB_MEMBER), agent(WEB_OTHER)])
    );
    assert_eq!(outcome.ended_temps, vec![agent(TEMP)]);
    assert_eq!(outcome.teams, vec![team(WEB)]);
    assert_eq!(f.office.archived().teams.len(), 1);
    assert_eq!(f.office.tree().teams.len(), 1, "only the api team stays");
    let stopped = locked(&f.agents.stops).clone();
    assert_eq!(stopped.len(), 4, "the three agents and the temp stop");
    assert_eq!(stopped[0], agent(TEMP), "the temp stops before its parent");
    let writes = f.office.archive_writes();
    assert_eq!(writes.len(), 1, "one transaction");
    assert!(!writes[0].agent_ids.contains(&agent(TEMP)));
    let set_ids: HashSet<ArchiveSetId> = f
        .office
        .archived()
        .agents
        .iter()
        .map(|archived| archived.set_id)
        .collect();
    assert_eq!(set_ids, HashSet::from([outcome.set_id]));
}

#[test]
fn an_archive_of_a_ceo_names_every_lead_member_and_team_below_and_leaves_the_loose_agent() {
    let f = fixture();

    let outcome = f
        .service
        .handle(&request(
            CEO,
            expected(
                &[CEO, WEB_LEAD, WEB_MEMBER, WEB_OTHER, API_LEAD, API_MEMBER],
                &[TEMP],
                &[WEB, API],
            ),
        ))
        .expect("the archive");

    assert_eq!(outcome.archived.len(), 6);
    let left: Vec<AgentId> = f
        .office
        .tree()
        .rows
        .iter()
        .map(|row| row.agent_id)
        .collect();
    assert_eq!(
        left,
        vec![agent(TEMP)],
        "the temp ends apart from the archive"
    );
    assert!(!outcome.archived.contains(&agent(LOOSE)));
}

#[test]
fn a_stale_set_answers_with_the_current_ids_and_changes_nothing() {
    let f = fixture();

    let error = f
        .service
        .handle(&request(
            WEB_LEAD,
            expected(&[WEB_LEAD, WEB_MEMBER], &[TEMP], &[WEB]),
        ))
        .expect_err("a stale set");

    let ArchiveError::Stale(current) = error else {
        panic!("a stale set is not answered as {error}");
    };
    assert!(current.is_same_as(&expected(
        &[WEB_LEAD, WEB_MEMBER, WEB_OTHER],
        &[TEMP],
        &[WEB]
    )));
    assert_eq!(locked(&f.agents.stops).len(), 0, "no agent stopped");
    assert_eq!(f.office.archive_writes(), Vec::new());
    assert_eq!(f.office.tree(), office());
}

#[test]
fn one_failing_stop_names_the_agent_and_writes_nothing() {
    let f = fixture_with(
        Vec::new(),
        Agents {
            names: named_agents(),
            failing: HashSet::from([agent(WEB_OTHER)]),
            ..Agents::default()
        },
    );

    let error = f
        .service
        .handle(&request(
            WEB_LEAD,
            expected(&[WEB_LEAD, WEB_MEMBER, WEB_OTHER], &[TEMP], &[WEB]),
        ))
        .expect_err("a failed stop");

    assert_eq!(
        error,
        ArchiveError::StopFailed(vec![StopFailure {
            agent_id: agent(WEB_OTHER),
            name: "agent-4".to_owned(),
            message: "the CLI did not exit".to_owned(),
        }])
    );
    assert!(error.to_string().contains("agent-4"));
    let stopped = locked(&f.agents.stops).clone();
    assert_eq!(stopped.len(), 4, "every stop is tried before the refusal");
    assert_eq!(
        stopped[0],
        agent(TEMP),
        "the temp ends first and stays ended"
    );
    assert_eq!(f.office.archive_writes(), Vec::new());
    assert_eq!(f.office.tree(), office());
    assert_eq!(f.office.archived(), ArchivedSnapshot::default());
}

#[test]
fn an_archive_of_a_temp_is_refused_as_a_temp() {
    let f = fixture();

    let error = f
        .service
        .handle(&request(TEMP, expected(&[TEMP], &[], &[])))
        .expect_err("a temp");

    assert!(matches!(error, ArchiveError::IsTemp(_)), "{error}");
    assert_eq!(f.office.archive_writes(), Vec::new());
}

#[test]
fn an_archive_of_an_archived_agent_is_a_conflict() {
    let f = fixture();
    f.service
        .handle(&request(WEB_OTHER, expected(&[WEB_OTHER], &[], &[])))
        .expect("the first archive");

    let error = f
        .service
        .handle(&request(WEB_OTHER, expected(&[WEB_OTHER], &[], &[])))
        .expect_err("archived already");

    assert!(matches!(error, ArchiveError::Conflict(_)), "{error}");
    assert_eq!(f.office.archive_writes().len(), 1);
}

#[test]
fn an_agent_that_is_gone_is_not_found() {
    let f = fixture();

    let error = f
        .service
        .handle(&request(GONE, expected(&[GONE], &[], &[])))
        .expect_err("a gone agent");

    assert!(matches!(error, ArchiveError::NotFound(_)), "{error}");
}

#[test]
fn an_agent_below_that_is_archived_already_is_not_counted_again() {
    let f = fixture();
    f.service
        .handle(&request(WEB_OTHER, expected(&[WEB_OTHER], &[], &[])))
        .expect("the member");

    let outcome = f
        .service
        .handle(&request(
            WEB_LEAD,
            expected(&[WEB_LEAD, WEB_MEMBER], &[TEMP], &[WEB]),
        ))
        .expect("the lead");

    assert_eq!(outcome.archived.len(), 2);
    assert_eq!(archived_ids(&f.office).len(), 3);
}

#[test]
fn a_failed_write_changes_nothing_and_clears_the_archiving_list() {
    let f = fixture();
    f.office.fail_archive_write.store(true, Ordering::SeqCst);

    let error = f
        .service
        .handle(&request(WEB_OTHER, expected(&[WEB_OTHER], &[], &[])))
        .expect_err("a failed write");

    assert!(matches!(error, ArchiveError::Storage(_)), "{error}");
    assert_eq!(f.office.tree(), office());
    assert!(!f.service.archiving().contains(agent(WEB_OTHER)));
    assert_eq!(*locked(&f.journal.entries), Vec::new());
}

#[test]
fn the_archiving_list_names_the_set_while_a_stop_runs_and_is_empty_after() {
    let (entered_sender, entered) = channel();
    let (release_sender, release) = channel();
    let f = fixture_with(
        Vec::new(),
        Agents {
            names: named_agents(),
            entered: Mutex::new(Some(entered_sender)),
            release: Mutex::new(Some(release)),
            ..Agents::default()
        },
    );
    let archiving = f.service.archiving();

    thread::scope(|scope| {
        let running = scope.spawn(|| {
            f.service
                .handle(&request(
                    WEB_LEAD,
                    expected(&[WEB_LEAD, WEB_MEMBER, WEB_OTHER], &[TEMP], &[WEB]),
                ))
                .expect("the archive")
        });
        entered.recv().expect("a stop started");
        for id in [WEB_LEAD, WEB_MEMBER, WEB_OTHER, TEMP] {
            assert!(archiving.contains(agent(id)), "{id} is being archived");
        }
        assert!(!archiving.contains(agent(API_LEAD)));
        release_sender.send(()).expect("release the stop");
        running.join().expect("the archive thread");
    });

    assert!(!archiving.contains(agent(WEB_LEAD)));
}

#[test]
fn a_covered_member_gets_an_own_hold_with_the_nearest_actor_and_reason_and_the_hold_is_named() {
    let f = fixture_with(
        vec![user_hold(WEB_LEAD, Some("review"))],
        Agents {
            names: named_agents(),
            ..Agents::default()
        },
    );

    let outcome = f
        .service
        .handle(&request(
            WEB_LEAD,
            expected(&[WEB_LEAD, WEB_MEMBER, WEB_OTHER], &[TEMP], &[WEB]),
        ))
        .expect("the archive");

    let kept: HashSet<AgentId> = outcome
        .kept_holds
        .iter()
        .map(|kept| kept.agent_id)
        .collect();
    assert_eq!(kept, HashSet::from([agent(WEB_MEMBER), agent(WEB_OTHER)]));
    assert!(outcome.kept_holds.iter().all(|kept| {
        kept.set_by == HoldSetter::User
            && kept.reason.as_deref() == Some("review; kept on an archive")
    }));
    let stored = f.holds.list();
    assert_eq!(stored.agents.len(), 3, "the lead's own hold stays");
    let entries = locked(&f.journal.entries).clone();
    let member_entry = entries
        .iter()
        .find(|(id, _)| *id == agent(WEB_MEMBER))
        .expect("an entry");
    assert_eq!(
        member_entry.1,
        "set: 3 agents; hold kept: review; kept on an archive"
    );
}

#[test]
fn an_own_hold_stays_unchanged_and_gets_no_second_hold() {
    let f = fixture_with(
        vec![user_hold(WEB_MEMBER, Some("mine"))],
        Agents {
            names: named_agents(),
            ..Agents::default()
        },
    );

    let outcome = f
        .service
        .handle(&request(WEB_MEMBER, expected(&[WEB_MEMBER], &[TEMP], &[])))
        .expect("the archive");

    assert_eq!(outcome.kept_holds, Vec::new());
    assert_eq!(f.office.holds(), vec![user_hold(WEB_MEMBER, Some("mine"))]);
}

#[test]
fn one_archive_entry_names_each_agent_with_the_set_size_and_the_team_of_a_lead() {
    let f = fixture();

    f.service
        .handle(&request(
            WEB_LEAD,
            expected(&[WEB_LEAD, WEB_MEMBER, WEB_OTHER], &[TEMP], &[WEB]),
        ))
        .expect("the archive");

    let entries = locked(&f.journal.entries).clone();
    assert_eq!(entries.len(), 3);
    let lead_entry = entries
        .iter()
        .find(|(id, _)| *id == agent(WEB_LEAD))
        .expect("the lead");
    assert_eq!(lead_entry.1, "set: 3 agents; team: web");
    let other_entry = entries
        .iter()
        .find(|(id, _)| *id == agent(WEB_OTHER))
        .expect("the member");
    assert_eq!(other_entry.1, "set: 3 agents");
}

#[test]
fn a_place_change_sent_while_an_archive_waits_on_a_stop_waits_and_sees_the_tree_without_the_set() {
    let (entered_sender, entered) = channel();
    let (release_sender, release) = channel();
    let f = fixture_with(
        Vec::new(),
        Agents {
            names: named_agents(),
            entered: Mutex::new(Some(entered_sender)),
            release: Mutex::new(Some(release)),
            ..Agents::default()
        },
    );
    let place_change = PlaceChangeService::new(
        Arc::clone(&f.office) as Arc<dyn HierarchyStore>,
        Arc::clone(&f.office) as Arc<dyn PlaceChangeStore>,
        Arc::clone(&f.holds),
        PlaceChangePorts {
            temps: Arc::new(Temps(HashSet::from([agent(TEMP)]))),
            projects: Arc::new(Projects),
            journal: Arc::new(NoPlaceJournal),
        },
    );
    let move_member = PlaceChangeRequest::AgentMove {
        agent_id: agent(WEB_MEMBER),
        team_id: Some(team(API)),
        expected_team_id: Some(team(WEB)),
        expected_role: Some(Role::Member),
    };
    let move_finished = AtomicBool::new(false);

    thread::scope(|scope| {
        let archive = scope.spawn(|| {
            f.service
                .handle(&request(
                    WEB_LEAD,
                    expected(&[WEB_LEAD, WEB_MEMBER, WEB_OTHER], &[TEMP], &[WEB]),
                ))
                .expect("the archive")
        });
        entered.recv().expect("the archive waits on a stop");
        let place = scope.spawn(|| {
            let result = place_change.handle(move_member);
            move_finished.store(true, Ordering::SeqCst);
            result
        });
        thread::sleep(Duration::from_millis(150));
        assert!(
            !move_finished.load(Ordering::SeqCst),
            "the place change waits for the archive"
        );
        release_sender.send(()).expect("release the stop");
        archive.join().expect("the archive thread");
        let result = place.join().expect("the place change thread");
        assert!(
            matches!(result, Err(HierarchyApplicationError::NotFound(_))),
            "the member left the tree with the archive: {result:?}"
        );
    });

    assert!(move_finished.load(Ordering::SeqCst));
}
