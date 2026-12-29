// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use super::*;
use crate::common::ports::{AgentCreator, AgentSeed, CreatorError, CreatorErrorKind, TempSeed};
use hierarchy_domain::{AUTO_HOLD_REFUSAL_COUNT, RateLimits, Role};
use kernel::Timestamp;

const CEO: u128 = 1;
const LEAD: u128 = 2;
const MEMBER: u128 = 3;
const START_MILLIS: i64 = 1_700_000_000_000;
const SPREAD_MILLIS: i64 = 1000;
const SMALL_DIRECTIVE_LIMIT: u32 = 2;

fn id(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn row(agent: u128, parent: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: id(agent),
        name: agent.to_string(),
        role: Some(Role::Member),
        parent_agent_id: parent.map(id),
        team_id: None,
    }
}

fn rows() -> Vec<TreeRow> {
    vec![
        row(CEO, None),
        row(LEAD, Some(CEO)),
        row(MEMBER, Some(LEAD)),
    ]
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct MemoryStore {
    holds: Mutex<Vec<Hold>>,
    fail_writes: AtomicBool,
}

impl MemoryStore {
    fn check_write(&self) -> Result<(), HierarchyApplicationError> {
        if self.fail_writes.load(Ordering::SeqCst) {
            return Err(HierarchyApplicationError::Storage("disk full".to_owned()));
        }
        Ok(())
    }
}

impl HoldStore for MemoryStore {
    fn load_holds(&self) -> Result<Vec<Hold>, HierarchyApplicationError> {
        Ok(locked(&self.holds).clone())
    }

    fn save_hold(&self, hold: &Hold) -> Result<(), HierarchyApplicationError> {
        self.check_write()?;
        locked(&self.holds).push(hold.clone());
        Ok(())
    }

    fn delete_hold(&self, scope: HoldScope) -> Result<(), HierarchyApplicationError> {
        self.check_write()?;
        locked(&self.holds).retain(|hold| hold.scope != scope);
        Ok(())
    }

    fn delete_agent_holds(&self, agent_ids: &[AgentId]) -> Result<(), HierarchyApplicationError> {
        self.check_write()?;
        locked(&self.holds).retain(|hold| match hold.scope {
            HoldScope::Agent(agent_id) => !agent_ids.contains(&agent_id),
            HoldScope::Office => true,
        });
        Ok(())
    }
}

struct SettableLimits(Mutex<RateLimits>);

impl RateLimitSource for SettableLimits {
    fn limits(&self) -> RateLimits {
        *locked(&self.0)
    }
}

/// A wall clock and a steady clock that move together, unless a test steps
/// the wall clock alone.
struct SettableClock {
    wall: AtomicI64,
    steady: AtomicI64,
}

impl HoldClock for SettableClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(self.wall.load(Ordering::SeqCst))
    }

    fn steady_now(&self) -> Timestamp {
        Timestamp::from_unix_millis(self.steady.load(Ordering::SeqCst))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Event {
    Held(HoldScope, HoldSetter),
    Released(HoldScope),
    StorageFailed,
    Notified(AgentId),
    ResumeNotified(AgentId, String),
}

#[derive(Default)]
struct Recorder(Mutex<Vec<Event>>);

impl Recorder {
    fn push(&self, event: Event) {
        locked(&self.0).push(event);
    }

    fn events(&self) -> Vec<Event> {
        locked(&self.0).clone()
    }

    fn count(&self, wanted: fn(&Event) -> bool) -> usize {
        self.events().iter().filter(|event| wanted(event)).count()
    }
}

impl HoldJournal for Recorder {
    fn held(&self, hold: &Hold) {
        self.push(Event::Held(hold.scope, hold.set_by));
    }

    fn released(&self, scope: HoldScope) {
        self.push(Event::Released(scope));
    }

    fn storage_failed(&self, _message: &str) {
        self.push(Event::StorageFailed);
    }
}

impl HoldNotifier for Recorder {
    fn auto_held(&self, agent: AgentId, _limit: &LimitRefusal) {
        self.push(Event::Notified(agent));
    }

    fn resume_held(&self, agent: AgentId, reason: &str) {
        self.push(Event::ResumeNotified(agent, reason.to_owned()));
    }
}

struct Fixture {
    service: HoldService,
    store: Arc<MemoryStore>,
    limits: Arc<SettableLimits>,
    clock: Arc<SettableClock>,
    recorder: Arc<Recorder>,
}

fn fixture_with(stored: Vec<Hold>) -> Fixture {
    let store = Arc::new(MemoryStore {
        holds: Mutex::new(stored),
        fail_writes: AtomicBool::new(false),
    });
    let limits = Arc::new(SettableLimits(Mutex::new(RateLimits::default())));
    let clock = Arc::new(SettableClock {
        wall: AtomicI64::new(START_MILLIS),
        steady: AtomicI64::new(START_MILLIS),
    });
    let recorder = Arc::new(Recorder::default());
    let service = HoldService::new(
        Arc::clone(&store) as Arc<dyn HoldStore>,
        Arc::clone(&limits) as Arc<dyn RateLimitSource>,
        Arc::clone(&recorder) as Arc<dyn HoldJournal>,
        Arc::clone(&recorder) as Arc<dyn HoldNotifier>,
        Arc::clone(&clock) as Arc<dyn HoldClock>,
    )
    .expect("service");
    Fixture {
        service,
        store,
        limits,
        clock,
        recorder,
    }
}

fn fixture() -> Fixture {
    fixture_with(Vec::new())
}

impl Fixture {
    fn fail_writes(&self) {
        self.store.fail_writes.store(true, Ordering::SeqCst);
    }

    fn allow_writes(&self) {
        self.store.fail_writes.store(false, Ordering::SeqCst);
    }

    fn set_directive_limit(&self, allowed: u32) {
        locked(&self.limits.0).directive = allowed;
    }

    fn advance(&self, millis: i64) {
        self.clock.wall.fetch_add(millis, Ordering::SeqCst);
        self.clock.steady.fetch_add(millis, Ordering::SeqCst);
    }

    /// A system clock step, or a suspend that the steady clock did not see.
    fn step_wall_clock(&self, millis: i64) {
        self.clock.wall.fetch_add(millis, Ordering::SeqCst);
    }

    fn directive(&self, caller: u128, target: u128) -> Result<(), GuardRefusal> {
        self.service.guard(
            id(caller),
            AgentAction::Directive { target: id(target) },
            Some(id(target)),
            &rows(),
        )
    }

    fn lifecycle(&self, caller: u128) -> Result<(), GuardRefusal> {
        self.service
            .guard(id(caller), AgentAction::Lifecycle, None, &rows())
    }

    /// Spends the lifecycle allowance, then returns the refusals after it.
    fn exhaust_lifecycle(&self, caller: u128) {
        for _ in 0..RateLimits::default().lifecycle {
            self.lifecycle(caller).expect("within the limit");
        }
    }
}

fn is_notification(event: &Event) -> bool {
    matches!(event, Event::Notified(_))
}

fn is_held(event: &Event) -> bool {
    matches!(event, Event::Held(..))
}

fn is_storage_failure(event: &Event) -> bool {
    matches!(event, Event::StorageFailed)
}

fn conflict_text(error: HierarchyApplicationError) -> String {
    match error {
        HierarchyApplicationError::Conflict(text) => text,
        other => panic!("expected a conflict, got {other:?}"),
    }
}

#[test]
fn an_office_hold_for_a_failed_resume_stores_the_reason_journals_and_notifies_once() {
    let fixture = fixture();

    let hold = fixture
        .service
        .hold_by_office(id(MEMBER), "the new session ended too")
        .expect("hold")
        .expect("a new hold");

    assert_eq!(hold.scope, HoldScope::Agent(id(MEMBER)));
    assert_eq!(hold.set_by, HoldSetter::Office);
    assert_eq!(hold.since, Timestamp::from_unix_millis(START_MILLIS));
    assert_eq!(hold.reason.as_deref(), Some("the new session ended too"));
    assert_eq!(fixture.service.list().agents, std::slice::from_ref(&hold));
    assert_eq!(*locked(&fixture.store.holds), [hold]);
    assert_eq!(
        fixture.recorder.events(),
        [
            Event::Held(HoldScope::Agent(id(MEMBER)), HoldSetter::Office),
            Event::ResumeNotified(id(MEMBER), "the new session ended too".to_owned()),
        ]
    );
}

#[test]
fn an_agent_that_is_already_held_gets_no_second_hold_and_no_notification() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("user hold");
    let events_before = fixture.recorder.events();

    let held = fixture
        .service
        .hold_by_office(id(MEMBER), "the new session ended too")
        .expect("no error");

    assert_eq!(held, None);
    assert_eq!(fixture.recorder.events(), events_before);
    assert_eq!(fixture.service.list().agents[0].set_by, HoldSetter::User);
}

#[test]
fn a_failed_write_of_an_office_hold_leaves_memory_and_the_ports_untouched() {
    let fixture = fixture();
    fixture.fail_writes();

    let error = fixture
        .service
        .hold_by_office(id(MEMBER), "reason")
        .expect_err("storage failure");

    assert!(matches!(error, HierarchyApplicationError::Storage(_)));
    assert_eq!(fixture.service.list(), HoldsView::default());
    assert_eq!(fixture.recorder.events(), []);
}

#[test]
fn a_hold_of_the_office_is_released_and_journaled_once() {
    let fixture = fixture();
    fixture
        .service
        .hold_by_office(id(MEMBER), "reason")
        .expect("hold");

    let view = fixture
        .service
        .release_hold_of_office(id(MEMBER))
        .expect("release");
    let again = fixture
        .service
        .release_hold_of_office(id(MEMBER))
        .expect("no error");

    assert_eq!(view, Some(HoldsView::default()));
    assert_eq!(again, None);
    assert_eq!(*locked(&fixture.store.holds), []);
    let released = Event::Released(HoldScope::Agent(id(MEMBER)));
    let events = fixture.recorder.events();
    assert_eq!(events.iter().filter(|event| **event == released).count(), 1);
}

#[test]
fn a_hold_of_the_user_is_no_hold_of_the_office() {
    let fixture = fixture();
    for scope in [HoldScope::Agent(id(MEMBER)), HoldScope::Office] {
        fixture.service.set_hold(scope).expect("user hold");
    }
    let before = fixture.service.list();

    let view = fixture
        .service
        .release_hold_of_office(id(MEMBER))
        .expect("no error");

    assert_eq!(view, None);
    assert_eq!(fixture.service.list(), before);
}

#[test]
fn a_failed_delete_keeps_the_hold_of_the_office() {
    let fixture = fixture();
    fixture
        .service
        .hold_by_office(id(MEMBER), "reason")
        .expect("hold");
    let before = fixture.service.list();
    fixture.fail_writes();

    let error = fixture
        .service
        .release_hold_of_office(id(MEMBER))
        .expect_err("storage failure");

    assert!(matches!(error, HierarchyApplicationError::Storage(_)));
    assert_eq!(fixture.service.list(), before);
}

#[test]
fn setting_and_releasing_the_office_hold_journals_each_change() {
    let fixture = fixture();
    let view = fixture.service.set_hold(HoldScope::Office).expect("set");
    assert!(view.office.is_some());
    assert_eq!(locked(&fixture.store.holds).len(), 1);
    let view = fixture
        .service
        .release_hold(HoldScope::Office)
        .expect("release");
    assert_eq!(view, HoldsView::default());
    assert_eq!(locked(&fixture.store.holds).len(), 0);
    assert_eq!(
        fixture.recorder.events(),
        [
            Event::Held(HoldScope::Office, HoldSetter::User),
            Event::Released(HoldScope::Office)
        ]
    );
}

#[test]
fn holding_twice_is_a_conflict_with_the_scope_message() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("set");
    let agent = HoldScope::Agent(id(MEMBER));
    fixture.service.set_hold(agent).expect("set agent");
    assert_eq!(
        conflict_text(fixture.service.set_hold(HoldScope::Office).unwrap_err()),
        "the office is already on hold"
    );
    assert_eq!(
        conflict_text(fixture.service.set_hold(agent).unwrap_err()),
        "the agent is already on hold"
    );
}

#[test]
fn releasing_what_is_not_held_is_a_conflict() {
    let fixture = fixture();
    assert_eq!(
        conflict_text(fixture.service.release_hold(HoldScope::Office).unwrap_err()),
        "the office is not on hold"
    );
    assert_eq!(
        conflict_text(
            fixture
                .service
                .release_hold(HoldScope::Agent(id(MEMBER)))
                .unwrap_err()
        ),
        "the agent is not on hold"
    );
    assert_eq!(fixture.recorder.events().len(), 0);
}

#[test]
fn a_failed_write_leaves_the_holds_and_the_journal_unchanged() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("set");
    fixture.fail_writes();
    assert!(matches!(
        fixture.service.set_hold(HoldScope::Agent(id(MEMBER))),
        Err(HierarchyApplicationError::Storage(_))
    ));
    assert!(matches!(
        fixture.service.release_hold(HoldScope::Office),
        Err(HierarchyApplicationError::Storage(_))
    ));
    let view = fixture.service.list();
    assert!(view.office.is_some());
    assert_eq!(view.agents.len(), 0);
    assert_eq!(fixture.recorder.events().len(), 1);
}

#[test]
fn releasing_the_office_keeps_an_automatic_agent_hold() {
    let fixture = fixture();
    fixture.exhaust_lifecycle(MEMBER);
    for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
        let _ = fixture.lifecycle(MEMBER);
    }
    fixture.service.set_hold(HoldScope::Office).expect("set");
    let view = fixture
        .service
        .release_hold(HoldScope::Office)
        .expect("release");
    assert_eq!(view.agents.len(), 1);
    assert_eq!(view.agents[0].set_by, HoldSetter::Office);
}

#[test]
fn an_office_hold_refusal_beats_the_limit_and_journals_nothing_itself() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("set");
    let refusal = fixture.lifecycle(MEMBER).unwrap_err();
    assert_eq!(refusal.reason, "the office is on hold");
    // The caller of `guard` journals a refusal, with its action and text;
    // only the user's own hold is in the journal.
    assert_eq!(
        fixture.recorder.events(),
        [Event::Held(HoldScope::Office, HoldSetter::User)]
    );
}

#[test]
fn an_agent_hold_covers_a_held_target_and_a_held_ancestor() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("set");
    assert!(fixture.directive(LEAD, MEMBER).is_err());
    assert!(fixture.lifecycle(MEMBER).is_err());
    assert!(fixture.lifecycle(LEAD).is_ok());
}

#[test]
fn a_view_without_the_archived_agents_keeps_the_holds_of_the_other_agents() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("set");
    let view = fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("set");

    let shown = view.without_agents(&HashSet::from([id(MEMBER)]));

    let held: Vec<HoldScope> = shown.agents.iter().map(|hold| hold.scope).collect();
    assert_eq!(held, [HoldScope::Agent(id(LEAD))]);
}

#[test]
fn hold_refusals_neither_count_in_windows_nor_feed_the_tracker() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("set");
    for _ in 0..RateLimits::default().lifecycle * 2 {
        assert!(fixture.lifecycle(MEMBER).is_err());
    }
    fixture
        .service
        .release_hold(HoldScope::Agent(id(MEMBER)))
        .expect("release");
    // A full allowance is still free, and no automatic hold happened.
    fixture.exhaust_lifecycle(MEMBER);
    assert_eq!(fixture.recorder.count(is_notification), 0);
}

#[test]
fn the_exact_limit_passes_and_the_next_action_is_refused() {
    let fixture = fixture();
    fixture.exhaust_lifecycle(MEMBER);
    let refusal = fixture.lifecycle(MEMBER).unwrap_err();
    assert!(refusal.reason.contains("allows 10 per 60 seconds"));
    assert_eq!(fixture.recorder.count(is_held), 0);
}

fn set_board_limit(fixture: &Fixture, allowed: u32) {
    locked(&fixture.limits.0).board_change = allowed;
}

fn set_create_limit(fixture: &Fixture, allowed: u32) {
    locked(&fixture.limits.0).create = allowed;
}

#[test]
fn a_released_definition_slot_is_free_again_and_counts_with_the_creates() {
    let fixture = fixture();
    set_create_limit(&fixture, 1);
    let slot = fixture
        .service
        .reserve_definition_change(id(LEAD), id(MEMBER), &rows())
        .expect("first");
    let refusal = fixture
        .service
        .reserve_definition_change(id(LEAD), id(MEMBER), &rows())
        .unwrap_err();
    assert!(refusal.reason.contains("allows 1 per 60 seconds"));
    fixture.service.release_definition_change(slot);
    fixture
        .service
        .reserve_definition_change(id(LEAD), id(MEMBER), &rows())
        .expect("the released slot is free");
}

#[test]
fn a_hold_on_the_target_refuses_a_definition_change_and_counts_nothing() {
    let fixture = fixture();
    set_create_limit(&fixture, 1);
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("hold");
    let refusal = fixture
        .service
        .reserve_definition_change(id(LEAD), id(MEMBER), &rows())
        .unwrap_err();
    assert!(refusal.reason.contains("on hold"));
    fixture
        .service
        .release_hold(HoldScope::Agent(id(MEMBER)))
        .expect("release");
    fixture
        .service
        .reserve_definition_change(id(LEAD), id(MEMBER), &rows())
        .expect("the refused change took no slot");
}

#[test]
fn a_board_change_passes_up_to_the_limit_and_the_next_is_refused_with_its_value() {
    let fixture = fixture();
    for _ in 0..RateLimits::default().board_change {
        fixture
            .service
            .reserve_board_change(id(LEAD), &rows())
            .expect("within the limit");
    }
    let refusal = fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .unwrap_err();
    assert!(refusal.reason.contains("board changes by one agent"));
    assert!(refusal.reason.contains("allows 20 per 60 seconds"));
}

#[test]
fn a_released_slot_is_free_again_and_a_read_takes_none() {
    let fixture = fixture();
    set_board_limit(&fixture, 1);
    for _ in 0..5 {
        assert_eq!(fixture.service.read_refusal(id(LEAD), &rows()), None);
    }
    let slot = fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("first");
    assert!(
        fixture
            .service
            .reserve_board_change(id(LEAD), &rows())
            .is_err()
    );
    fixture.service.release_board_change(slot);
    fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("the released slot is free");
}

#[test]
fn releasing_the_first_of_two_reservations_in_flight_keeps_the_second() {
    let fixture = fixture();
    set_board_limit(&fixture, 2);
    let first = fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("first");
    fixture.advance(1);
    fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("second");
    fixture.service.release_board_change(first);
    fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("one slot is free");
    assert!(
        fixture
            .service
            .reserve_board_change(id(LEAD), &rows())
            .is_err()
    );
}

#[test]
fn a_hold_refuses_a_board_change_and_a_read_first_and_counts_nothing() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("hold");
    for _ in 0..10 {
        assert!(
            fixture
                .service
                .reserve_board_change(id(LEAD), &rows())
                .unwrap_err()
                .reason
                .contains("on hold")
        );
        assert!(
            fixture
                .service
                .read_refusal(id(LEAD), &rows())
                .is_some_and(|reason| reason.contains("on hold"))
        );
    }
    fixture
        .service
        .release_hold(HoldScope::Agent(id(LEAD)))
        .expect("release");
    for _ in 0..RateLimits::default().board_change {
        fixture
            .service
            .reserve_board_change(id(LEAD), &rows())
            .expect("the whole allowance is free");
    }
    assert_eq!(fixture.recorder.count(is_notification), 0);
}

#[test]
fn an_office_hold_refuses_the_board_for_every_agent() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("hold");
    assert!(fixture.service.read_refusal(id(MEMBER), &rows()).is_some());
    assert!(
        fixture
            .service
            .reserve_board_change(id(MEMBER), &rows())
            .is_err()
    );
}

#[test]
fn the_third_board_limit_refusal_holds_the_caller() {
    let fixture = fixture();
    set_board_limit(&fixture, 1);
    fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("first");
    for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
        fixture
            .service
            .reserve_board_change(id(LEAD), &rows())
            .unwrap_err();
    }
    assert_eq!(fixture.recorder.count(is_held), 1);
    assert_eq!(fixture.recorder.count(is_notification), 1);
}

#[test]
fn a_changed_board_limit_applies_to_the_next_change() {
    let fixture = fixture();
    set_board_limit(&fixture, 1);
    fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("first");
    assert!(
        fixture
            .service
            .reserve_board_change(id(LEAD), &rows())
            .is_err()
    );
    set_board_limit(&fixture, 5);
    fixture
        .service
        .reserve_board_change(id(LEAD), &rows())
        .expect("the new limit applies");
}

fn set_schedule_limit(fixture: &Fixture, allowed: u32) {
    locked(&fixture.limits.0).schedule_change = allowed;
}

#[test]
fn the_eleventh_schedule_change_within_sixty_seconds_is_refused_with_the_limit_and_its_value() {
    let fixture = fixture();
    for _ in 0..10 {
        fixture
            .service
            .reserve_schedule_change(id(LEAD), &rows())
            .expect("within the limit");
    }
    let refusal = fixture
        .service
        .reserve_schedule_change(id(LEAD), &rows())
        .unwrap_err();
    assert!(refusal.reason.contains("schedule changes by one agent"));
    assert!(refusal.reason.contains("allows 10 per 60 seconds"));
}

#[test]
fn a_released_schedule_slot_is_free_again_and_a_read_takes_none() {
    let fixture = fixture();
    set_schedule_limit(&fixture, 1);
    for _ in 0..5 {
        assert_eq!(fixture.service.read_refusal(id(LEAD), &rows()), None);
    }
    let slot = fixture
        .service
        .reserve_schedule_change(id(LEAD), &rows())
        .expect("first");
    assert!(
        fixture
            .service
            .reserve_schedule_change(id(LEAD), &rows())
            .is_err()
    );
    fixture.service.release_schedule_change(slot);
    fixture
        .service
        .reserve_schedule_change(id(LEAD), &rows())
        .expect("the released slot is free");
}

#[test]
fn a_hold_refuses_a_schedule_change_and_counts_nothing() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("hold");
    for _ in 0..10 {
        assert!(
            fixture
                .service
                .reserve_schedule_change(id(LEAD), &rows())
                .unwrap_err()
                .reason
                .contains("on hold")
        );
    }
    fixture
        .service
        .release_hold(HoldScope::Agent(id(LEAD)))
        .expect("release");
    for _ in 0..RateLimits::default().schedule_change {
        fixture
            .service
            .reserve_schedule_change(id(LEAD), &rows())
            .expect("the whole allowance is free");
    }
    assert_eq!(fixture.recorder.count(is_notification), 0);
}

#[test]
fn an_office_hold_refuses_a_schedule_change_for_every_agent() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("hold");
    assert!(
        fixture
            .service
            .reserve_schedule_change(id(MEMBER), &rows())
            .is_err()
    );
}

#[test]
fn a_changed_schedule_limit_applies_to_the_next_change() {
    let fixture = fixture();
    set_schedule_limit(&fixture, 1);
    fixture
        .service
        .reserve_schedule_change(id(LEAD), &rows())
        .expect("first");
    assert!(
        fixture
            .service
            .reserve_schedule_change(id(LEAD), &rows())
            .is_err()
    );
    set_schedule_limit(&fixture, 5);
    fixture
        .service
        .reserve_schedule_change(id(LEAD), &rows())
        .expect("the new limit applies");
}

/// Refuses every create the way the agent module refuses one at the
/// temporary-agent cap (0020/FR-003).
struct CapRefusingCreator;

impl AgentCreator for CapRefusingCreator {
    fn create(&self, _seed: AgentSeed) -> Result<AgentId, CreatorError> {
        Err(CreatorError {
            kind: CreatorErrorKind::Conflict,
            message: "the temporary agent cap is reached".to_owned(),
        })
    }

    fn remove(&self, _agent_id: AgentId) -> Result<(), CreatorError> {
        Ok(())
    }
}

fn temp_seed() -> AgentSeed {
    AgentSeed {
        name: "scratch".to_owned(),
        command: "claude".to_owned(),
        working_folder: None,
        project_id: None,
        additions: None,
        worktree: None,
        temp: Some(TempSeed {
            objective: "try it".to_owned(),
        }),
        persona: None,
    }
}

#[test]
fn a_create_refused_at_the_temp_cap_adds_no_count_toward_the_automatic_hold() {
    let fixture = fixture();
    for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
        fixture.lifecycle(MEMBER).expect("within the limit");
        let refusal = CapRefusingCreator.create(temp_seed()).unwrap_err();
        assert_eq!(refusal.kind, CreatorErrorKind::Conflict);
    }
    // Only the slots the creates took are gone; the first limit refusal
    // would reach the hold if the cap refusals had counted with it.
    for _ in
        AUTO_HOLD_REFUSAL_COUNT..usize::try_from(RateLimits::default().lifecycle).expect("small")
    {
        fixture.lifecycle(MEMBER).expect("within the limit");
    }

    let refusal = fixture.lifecycle(MEMBER).unwrap_err();

    assert!(refusal.reason.contains("allows 10 per 60 seconds"));
    assert_eq!(fixture.recorder.count(is_held), 0);
    assert_eq!(fixture.recorder.count(is_notification), 0);
}

#[test]
fn the_third_limit_refusal_holds_the_caller_once_and_notifies_once() {
    let fixture = fixture();
    fixture.exhaust_lifecycle(MEMBER);
    for _ in 1..AUTO_HOLD_REFUSAL_COUNT {
        fixture.lifecycle(MEMBER).unwrap_err();
    }
    let third = fixture.lifecycle(MEMBER).unwrap_err();
    assert_eq!(fixture.recorder.count(is_held), 1);
    assert!(third.reason.contains("allows 10 per 60 seconds"));
    let held = fixture.service.list().agents;
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].scope, HoldScope::Agent(id(MEMBER)));
    assert_eq!(held[0].set_by, HoldSetter::Office);
    assert_eq!(held[0].reason.as_deref(), Some(third.reason.as_str()));
    let events = fixture.recorder.events();
    assert_eq!(
        events[events.len() - 2..],
        [
            Event::Held(HoldScope::Agent(id(MEMBER)), HoldSetter::Office),
            Event::Notified(id(MEMBER)),
        ]
    );

    for _ in 0..2 {
        let later = fixture.lifecycle(MEMBER).unwrap_err();
        assert!(later.reason.contains("on hold"));
    }
    assert_eq!(fixture.recorder.count(is_notification), 1);
    assert_eq!(fixture.recorder.count(is_held), 1);
    assert_eq!(fixture.service.list().agents.len(), 1);
}

#[test]
fn a_failed_automatic_hold_write_is_reported_and_retried_on_the_next_refusal() {
    let fixture = fixture();
    fixture.exhaust_lifecycle(MEMBER);
    fixture.fail_writes();
    let mut last = None;
    for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
        last = Some(fixture.lifecycle(MEMBER).unwrap_err());
    }
    let last = last.expect("refusals");
    assert!(last.reason.contains("allows"));
    assert_eq!(fixture.service.list().agents.len(), 0);
    assert_eq!(fixture.recorder.count(is_notification), 0);
    assert_eq!(fixture.recorder.count(is_held), 0);
    assert_eq!(fixture.recorder.count(is_storage_failure), 1);

    // The tracker kept its history, so the very next limit refusal tries
    // the hold again, and it succeeds once the disk works.
    fixture.allow_writes();
    fixture.lifecycle(MEMBER).unwrap_err();
    assert_eq!(fixture.service.list().agents.len(), 1);
    assert_eq!(fixture.recorder.count(is_notification), 1);
    assert_eq!(fixture.recorder.count(is_held), 1);
}

#[test]
fn an_agent_already_held_gets_no_second_hold_or_notification() {
    let fixture = fixture();
    fixture.exhaust_lifecycle(LEAD);
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("set");
    for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
        assert!(fixture.lifecycle(LEAD).is_err());
    }
    assert_eq!(fixture.service.list().agents.len(), 1);
    assert_eq!(fixture.recorder.count(is_notification), 0);
}

#[test]
fn limit_refusals_spread_past_the_window_do_not_hold_the_caller() {
    let fixture = fixture();
    fixture.exhaust_lifecycle(MEMBER);
    for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
        // Fresh allowance each round: the old takes age out with the clock.
        fixture.advance(RATE_WINDOW_STEP_MILLIS);
        fixture.exhaust_lifecycle(MEMBER);
        fixture.lifecycle(MEMBER).unwrap_err();
    }
    assert_eq!(fixture.service.list().agents.len(), 0);
}

const RATE_WINDOW_STEP_MILLIS: i64 = 61 * SPREAD_MILLIS;

#[test]
fn limits_are_read_on_every_call() {
    let fixture = fixture();
    for _ in 0..=SMALL_DIRECTIVE_LIMIT {
        fixture
            .directive(LEAD, MEMBER)
            .expect("default limit allows it");
    }
    fixture.advance(RATE_WINDOW_STEP_MILLIS);
    fixture.set_directive_limit(SMALL_DIRECTIVE_LIMIT);
    fixture.directive(LEAD, MEMBER).expect("first");
    fixture.directive(LEAD, MEMBER).expect("second");
    assert!(fixture.directive(LEAD, MEMBER).is_err());
}

#[test]
fn forget_agents_drops_only_those_agents_holds() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("office");
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("lead");
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("member");
    fixture
        .service
        .forget_agents(&[id(LEAD)])
        .expect("forgotten");
    let view = fixture.service.list();
    assert!(view.office.is_some());
    assert_eq!(view.agents.len(), 1);
    assert_eq!(view.agents[0].scope, HoldScope::Agent(id(MEMBER)));
    assert_eq!(locked(&fixture.store.holds).len(), 2);
}

#[test]
fn a_failed_forget_keeps_the_holds() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("lead");
    fixture.fail_writes();
    assert!(fixture.service.forget_agents(&[id(LEAD)]).is_err());
    assert_eq!(fixture.service.list().agents.len(), 1);
}

#[test]
fn prune_drops_holds_of_agents_that_no_longer_exist() {
    let stored = vec![
        Hold {
            scope: HoldScope::Agent(id(LEAD)),
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(START_MILLIS),
            reason: None,
        },
        Hold {
            scope: HoldScope::Agent(id(MEMBER)),
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(START_MILLIS),
            reason: None,
        },
    ];
    let fixture = fixture_with(stored);
    fixture
        .service
        .prune(&HashSet::from([id(MEMBER)]))
        .expect("pruned");
    let view = fixture.service.list();
    assert_eq!(view.agents.len(), 1);
    assert_eq!(view.agents[0].scope, HoldScope::Agent(id(MEMBER)));
    assert_eq!(locked(&fixture.store.holds).len(), 1);
}

#[test]
fn a_wall_clock_step_stamps_the_hold_but_never_moves_a_rate_window() {
    const HOUR_MILLIS: i64 = 3_600_000;
    let fixture = fixture();
    fixture.exhaust_lifecycle(MEMBER);
    fixture.step_wall_clock(HOUR_MILLIS);
    assert!(
        fixture.lifecycle(MEMBER).is_err(),
        "a step forward frees no slot"
    );

    fixture.step_wall_clock(-2 * HOUR_MILLIS);
    fixture.advance(RATE_WINDOW_STEP_MILLIS);
    assert!(
        fixture.lifecycle(MEMBER).is_ok(),
        "a step back keeps no old take"
    );

    let view = fixture.service.set_hold(HoldScope::Office).expect("set");
    let since = view.office.expect("office hold").since;
    assert_eq!(
        since.as_unix_millis(),
        START_MILLIS - HOUR_MILLIS + RATE_WINDOW_STEP_MILLIS
    );
}

fn scheduled_directive(fixture: &Fixture, target: u128) -> Result<(), GuardRefusal> {
    fixture.service.guard_scheduled(
        AgentAction::Directive { target: id(target) },
        id(target),
        &rows(),
    )
}

fn scheduled_refusal_reason(fixture: &Fixture, target: u128) -> String {
    scheduled_directive(fixture, target)
        .expect_err("refused")
        .reason
}

#[test]
fn a_scheduled_directive_is_refused_under_an_office_hold_with_the_office_reason() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("hold");

    assert_eq!(
        scheduled_refusal_reason(&fixture, MEMBER),
        "the office is on hold"
    );
}

#[test]
fn a_scheduled_directive_is_refused_for_a_held_target_and_for_a_held_ancestor() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("hold");
    assert_eq!(
        scheduled_refusal_reason(&fixture, MEMBER),
        format!("the agent {MEMBER} is on hold")
    );

    let fixture = self::fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("hold");
    assert_eq!(
        scheduled_refusal_reason(&fixture, MEMBER),
        format!("the agent {LEAD} is on hold")
    );
    assert_eq!(scheduled_directive(&fixture, CEO), Ok(()));
}

#[test]
fn the_fourth_scheduled_directive_to_a_target_is_refused_naming_the_limit_and_its_value() {
    let fixture = fixture();
    for _ in 0..3 {
        assert_eq!(scheduled_directive(&fixture, MEMBER), Ok(()));
    }

    assert_eq!(
        scheduled_refusal_reason(&fixture, MEMBER),
        "the limit \"directives sent to one target agent\" allows 3 per 60 seconds"
    );
    fixture.advance(60 * SPREAD_MILLIS);
    assert_eq!(scheduled_directive(&fixture, MEMBER), Ok(()));
}

#[test]
fn scheduled_refusals_never_count_toward_an_automatic_hold_or_a_notification() {
    let fixture = fixture();
    for _ in 0..3 {
        scheduled_directive(&fixture, MEMBER).expect("within the limit");
    }
    for _ in 0..=AUTO_HOLD_REFUSAL_COUNT {
        assert!(scheduled_directive(&fixture, MEMBER).is_err());
    }

    assert_eq!(fixture.service.list(), HoldsView::default());
    assert_eq!(fixture.recorder.events(), []);
    // The tracker saw nothing: the first agent refusal is still only a refusal.
    for _ in 0..3 {
        fixture
            .directive(LEAD, MEMBER)
            .expect("agent window is empty");
    }
    assert!(fixture.directive(LEAD, MEMBER).is_err());
    assert_eq!(fixture.recorder.count(is_held), 0);
}

#[test]
fn a_full_schedule_window_never_refuses_a_parent_directive_to_the_same_target() {
    let fixture = fixture();
    for _ in 0..3 {
        scheduled_directive(&fixture, MEMBER).expect("within the limit");
    }
    assert!(scheduled_directive(&fixture, MEMBER).is_err());

    for _ in 0..3 {
        assert!(fixture.directive(LEAD, MEMBER).is_ok());
    }
}

#[test]
fn a_scheduled_directive_adds_nothing_to_the_windows_of_agents() {
    let fixture = fixture();
    for _ in 0..3 {
        scheduled_directive(&fixture, MEMBER).expect("within the limit");
    }

    for _ in 0..3 {
        assert!(fixture.directive(LEAD, MEMBER).is_ok());
    }
    assert!(fixture.directive(LEAD, MEMBER).is_err());
}

#[test]
fn a_scheduled_refusal_check_counts_nothing_and_a_hold_refusal_takes_no_slot() {
    let fixture = fixture();
    fixture.service.set_hold(HoldScope::Office).expect("hold");
    for _ in 0..4 {
        assert!(scheduled_directive(&fixture, MEMBER).is_err());
    }
    assert_eq!(
        fixture.service.scheduled_refusal(id(MEMBER), &rows()),
        Some("the office is on hold".to_owned())
    );
    fixture
        .service
        .release_hold(HoldScope::Office)
        .expect("release");

    for _ in 0..3 {
        assert_eq!(scheduled_directive(&fixture, MEMBER), Ok(()));
    }
}

#[test]
fn reload_shows_a_hold_that_another_writer_stored_and_refuses_the_agent() {
    let fixture = fixture();
    let stored = Hold {
        scope: HoldScope::Agent(id(MEMBER)),
        set_by: HoldSetter::User,
        since: Timestamp::from_unix_millis(START_MILLIS),
        reason: Some("imported".to_owned()),
    };
    locked(&fixture.store.holds).push(stored.clone());
    assert!(
        fixture.lifecycle(MEMBER).is_ok(),
        "the stored hold is not read yet"
    );

    fixture.service.reload().expect("reload");

    assert_eq!(fixture.service.list().agents, [stored]);
    assert!(
        fixture.lifecycle(MEMBER).is_err(),
        "the held agent is refused"
    );
}

#[test]
fn structure_changes_pass_up_to_twenty_and_the_next_is_refused_with_the_limit_name() {
    let fixture = fixture();
    assert_eq!(RateLimits::default().structure_change, 20);
    for _ in 0..20 {
        fixture
            .service
            .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
            .expect("within the limit");
    }
    let refusal = fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .unwrap_err();
    assert_eq!(
        refusal.reason,
        "the limit \"structure changes by one agent\" allows 20 per 60 seconds"
    );
}

#[test]
fn a_released_structure_slot_is_free_again() {
    let fixture = fixture();
    locked(&fixture.limits.0).structure_change = 1;
    let slot = fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .expect("first");
    fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .unwrap_err();
    fixture.service.release_structure_change(slot);
    fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .expect("the released slot is free");
}

#[test]
fn a_structure_change_does_not_use_up_the_creates() {
    let fixture = fixture();
    locked(&fixture.limits.0).create = 1;
    fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .expect("structure");
    fixture
        .service
        .reserve_definition_change(id(LEAD), id(MEMBER), &rows())
        .expect("the creates are untouched");
}

#[test]
fn a_hold_on_the_target_refuses_a_structure_change_before_the_window_and_counts_nothing() {
    let fixture = fixture();
    locked(&fixture.limits.0).structure_change = 1;
    fixture
        .service
        .set_hold(HoldScope::Agent(id(MEMBER)))
        .expect("hold");
    let refusal = fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .unwrap_err();
    assert!(refusal.reason.contains("on hold"));
    fixture
        .service
        .release_hold(HoldScope::Agent(id(MEMBER)))
        .expect("release");
    fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .expect("the refused change took no slot");
}

#[test]
fn a_hold_on_the_caller_refuses_a_structure_change() {
    let fixture = fixture();
    fixture
        .service
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("hold");
    let refusal = fixture
        .service
        .reserve_structure_change(id(LEAD), id(MEMBER), &rows())
        .unwrap_err();
    assert!(refusal.reason.contains("on hold"));
}
