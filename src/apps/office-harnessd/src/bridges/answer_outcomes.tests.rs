// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{ActionRecorder, AgentStore};
use agent_application::common::models::AgentActionEntry;
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, Origin, QuotedAnswer, Sender,
};
use hierarchy_domain::{EntryId, ReportKind};
use kernel::Timestamp;
use notification_application::common::errors::NotificationApplicationError;
use notification_application::common::interfaces::NotificationStore;
use notification_domain::{
    AnswerState, ItemReport, NeedsYouItem, Notification, NotificationEvent, NotificationId,
    REASON_CUT_OFF, REASON_LOST_AT_START,
};
use notification_infrastructure::persistence::NotificationRepository;
use notification_presentation::NeedsYouUseCases;

use super::super::directive_bridges::REASON_MAX_CHARS;
use super::*;
use crate::bootstrap::StorageAlerts;
use crate::bridges::SystemClock;
use crate::server::EventHub;

const TARGET: u128 = 7;
const QUOTED_AT_MILLIS: i64 = 1_700_000_000_000;
const BEFORE_ACCEPT_MILLIS: i64 = QUOTED_AT_MILLIS - 10;
const AFTER_ACCEPT_MILLIS: i64 = QUOTED_AT_MILLIS + 10;

/// Records each entry, and the state that the item of the target showed at
/// that moment, so a test can see which of the two came first.
#[derive(Default)]
struct RecordingRecorder {
    entries: Mutex<Vec<AgentActionEntry>>,
    seen_states: Mutex<Vec<Option<AnswerState>>>,
    watched: std::sync::OnceLock<NeedsYouBridge>,
}

impl RecordingRecorder {
    fn entries(&self) -> Vec<AgentActionEntry> {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn seen_states(&self) -> Vec<Option<AnswerState>> {
        self.seen_states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl ActionRecorder for RecordingRecorder {
    fn record(&self, entry: &AgentActionEntry) -> Result<(), PortError> {
        if let Some(needs_you) = self.watched.get() {
            let state = needs_you
                .items()
                .first()
                .and_then(|item| item.answer.as_ref().map(|answer| answer.state));
            self.seen_states
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(state);
        }
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(entry.clone());
        Ok(())
    }
}

/// The notification rows, and the state that the item of the target showed
/// each time a row was marked read.
struct ObservedNotifications {
    rows: Arc<NotificationRepository>,
    watched: NeedsYouBridge,
    seen_states: Mutex<Vec<Option<AnswerState>>>,
}

impl NotificationStore for ObservedNotifications {
    fn insert(
        &self,
        notification: &Notification,
    ) -> Result<Notification, NotificationApplicationError> {
        NotificationStore::insert(&*self.rows, notification)
    }

    fn list(&self) -> Result<Vec<Notification>, NotificationApplicationError> {
        NotificationStore::list(&*self.rows)
    }

    fn list_unread(&self) -> Result<Vec<Notification>, NotificationApplicationError> {
        NotificationStore::list_unread(&*self.rows)
    }

    fn find(
        &self,
        id: NotificationId,
    ) -> Result<Option<Notification>, NotificationApplicationError> {
        NotificationStore::find(&*self.rows, id)
    }

    fn update(&self, notification: &Notification) -> Result<(), NotificationApplicationError> {
        let state = self
            .watched
            .items()
            .first()
            .and_then(|item| item.answer.as_ref().map(|answer| answer.state));
        self.seen_states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(state);
        NotificationStore::update(&*self.rows, notification)
    }

    fn list_unread_for_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<Vec<Notification>, NotificationApplicationError> {
        NotificationStore::list_unread_for_agent(&*self.rows, agent_id)
    }
}

/// An office without agent rows: the queue only needs names for its order.
struct NoAgents;

impl AgentStore for NoAgents {
    fn insert(&self, _agent: &Agent) -> Result<(), PortError> {
        Ok(())
    }

    fn find(&self, _id: AgentId) -> Result<Option<Agent>, PortError> {
        Ok(None)
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Ok(Vec::new())
    }

    fn update_status(&self, _id: AgentId, _status: AgentStatus) -> Result<(), PortError> {
        Ok(())
    }

    fn delete(&self, _id: AgentId) -> Result<(), PortError> {
        Ok(())
    }

    fn update_task(
        &self,
        _id: AgentId,
        _task: Option<&agent_domain::value_objects::TaskText>,
    ) -> Result<(), PortError> {
        Ok(())
    }

    fn update_temp_objective(
        &self,
        _id: AgentId,
        _objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        Ok(())
    }
}

/// The bridge over an in-memory queue and notification store.
struct World {
    recorder: Arc<RecordingRecorder>,
    bridge: AnswerOutcomesBridge,
    needs_you: NeedsYouBridge,
    notifications: Arc<NotificationRepository>,
    observed: Arc<ObservedNotifications>,
    hub: EventHub,
}

impl World {
    fn open() -> Self {
        Self::over(Arc::new(RecordingRecorder::default()))
    }

    fn over(recorder: Arc<RecordingRecorder>) -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config::at(folder.path().join("office"));
        let log = crate::bootstrap::open_log(&config).expect("log");
        let alerts = StorageAlerts::new(log.clone());
        let hub = EventHub::new();
        let needs_you =
            NeedsYouBridge::in_memory(Arc::new(NoAgents), hub.clone(), alerts.clone(), log);
        let _ = recorder.watched.set(needs_you.clone());
        let connection = rusqlite::Connection::open_in_memory().expect("open");
        for script in notification_infrastructure::persistence::SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        let notifications = Arc::new(NotificationRepository::new(Arc::new(Mutex::new(
            connection,
        ))));
        let observed = Arc::new(ObservedNotifications {
            rows: Arc::clone(&notifications),
            watched: needs_you.clone(),
            seen_states: Mutex::default(),
        });
        let read_agent = ReadAgentNotificationsHandler::new(
            Arc::clone(&observed) as Arc<dyn NotificationStore>,
            Arc::new(SystemClock),
        );
        let bridge = AnswerOutcomesBridge::new(
            DirectiveJournalBridge::new(
                ActionJournal::new(recorder.clone(), Arc::new(SystemClock)),
                alerts,
            ),
            needs_you.clone(),
            read_agent,
        );
        Self {
            recorder,
            bridge,
            needs_you,
            notifications,
            observed,
            hub,
        }
    }

    /// The agent has a question report, and `entry` waits as its answer.
    fn answer_waits(&self, entry: &WaitingDirective) {
        self.report_arrives();
        let turn = self.needs_you.begin_answer();
        let item = turn
            .item_of(entry.target)
            .expect("read")
            .expect("the item exists");
        let quoted = Some((
            "question".to_owned(),
            Timestamp::from_unix_millis(QUOTED_AT_MILLIS),
        ));
        turn.keep_waiting(item, entry.entry_id.as_uuid_text(), quoted)
            .expect("keep");
    }

    fn report_arrives(&self) {
        let report = ItemReport::new(
            "question".to_owned(),
            "Use option A or B?".to_owned(),
            Timestamp::from_unix_millis(QUOTED_AT_MILLIS),
        );
        self.needs_you
            .record_report(AgentId::from_u128(TARGET), report, None, || {});
    }

    fn item(&self) -> Option<NeedsYouItem> {
        self.needs_you.items().into_iter().next()
    }

    fn answer_of_item(&self) -> notification_domain::ItemAnswer {
        self.item()
            .expect("the item stays")
            .answer
            .expect("the item keeps its answer")
    }

    fn notify_at(&self, millis: i64) {
        self.notifications
            .insert(&Notification::new(
                NotificationId::generate(),
                Some(AgentId::from_u128(TARGET)),
                "Member".to_owned(),
                NotificationEvent::Exited,
                Timestamp::from_unix_millis(millis),
            ))
            .expect("insert");
    }

    /// The state of the item each time a notification was marked read.
    fn states_at_mark_read(&self) -> Vec<Option<AnswerState>> {
        self.observed
            .seen_states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn unread_created_at(&self) -> Vec<i64> {
        self.notifications
            .list_unread()
            .expect("unread")
            .iter()
            .map(|notification| notification.created_at.as_unix_millis())
            .collect()
    }
}

fn bridge_of(recorder: &Arc<RecordingRecorder>) -> AnswerOutcomesBridge {
    World::over(Arc::clone(recorder)).bridge
}

fn entry_with(text: &str, quoted: bool) -> WaitingDirective {
    let at = Timestamp::from_unix_millis(QUOTED_AT_MILLIS);
    WaitingDirective {
        entry_id: EntryId::generate(),
        version: 1,
        sender: Sender::Person,
        sender_name: String::new(),
        target: AgentId::from_u128(TARGET),
        text: text.to_owned(),
        counted: Duration::ZERO,
        count_from: Some(at),
        kept_since: None,
        accepted_wall: at,
        origin: Origin::Answer(AnswerEntry {
            quoted: quoted.then(|| QuotedAnswer {
                report_id: "report-1".to_owned(),
                kind: ReportKind::Question,
                at,
                quote: "Use option A or B?".to_owned(),
            }),
            session: "session-1".to_owned(),
            item_state: AnswerItemState {
                report_id: None,
                event_id: "event-1".to_owned(),
            },
        }),
        from_temp: false,
        typing_begun: false,
    }
}

fn only_entry(recorder: &RecordingRecorder) -> AgentActionEntry {
    let mut entries = recorder.entries();
    assert_eq!(entries.len(), 1, "{entries:?}");
    entries.remove(0)
}

#[test]
fn each_outcome_is_one_answer_record_by_the_person_at_the_target() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);
    let entry = entry_with("use option B", true);

    bridge.submitted(&entry);
    bridge.unsubmitted(&entry, "the text did not show");
    bridge.withdrawn(&entry, "the agent started a new session");
    bridge.cut_off(&entry);
    bridge.refused(entry.target, "the item changed");
    bridge.lost(entry.target, &entry.entry_id.as_uuid_text());

    let records: Vec<_> = recorder
        .entries()
        .into_iter()
        .map(|record| {
            assert_eq!(record.actor, Actor::User);
            assert_eq!(record.agent_id, entry.target);
            assert_eq!(record.failure, None);
            (record.action, record.detail.expect("detail"))
        })
        .collect();
    assert_eq!(
        records,
        [
            (
                AgentAction::Answer(AnswerEvent::Submitted),
                "answer submitted"
            ),
            (
                AgentAction::Answer(AnswerEvent::Unsubmitted),
                "answer typed but not sent: the text did not show"
            ),
            (
                AgentAction::Answer(AnswerEvent::Withdrawn),
                "answer withdrawn: the agent started a new session: use option B"
            ),
            (
                AgentAction::Answer(AnswerEvent::CutOff),
                "answer cut off, it may have reached the agent: use option B"
            ),
            (
                AgentAction::Answer(AnswerEvent::Refused),
                "answer refused: the item changed"
            ),
            (
                AgentAction::Answer(AnswerEvent::Lost),
                "answer lost at the start"
            ),
        ]
        .map(|(action, detail)| (action, detail.to_owned()))
    );
}

#[test]
fn the_accept_names_the_place_and_the_quoted_report_or_leaves_it_out() {
    let zone = TimeZone::UTC;
    let today = local_date_of(QUOTED_AT_MILLIS, &zone);
    let quoted = entry_with("use option B", true);
    let plain = entry_with("continue", false);

    assert_eq!(
        accepted_detail(&quoted, 3, today, &zone),
        "answer accepted at place 3, to the question report of 22:13: use option B"
    );
    assert_eq!(
        accepted_detail(&plain, 1, today, &zone),
        "answer accepted at place 1: continue"
    );
}

#[test]
fn a_quoted_report_of_another_day_names_the_date() {
    let zone = TimeZone::UTC;
    let next_day = local_date_of(QUOTED_AT_MILLIS + 86_400_000, &zone);

    assert_eq!(
        accepted_detail(&entry_with("go", true), 2, next_day, &zone),
        "answer accepted at place 2, to the question report of 22:13 on 2023-11-14: go"
    );
}

#[test]
fn the_accept_is_recorded_by_the_person() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);

    bridge.accepted(&entry_with("use option B", false), 1, None);

    let record = only_entry(&recorder);
    assert_eq!(record.action, AgentAction::Answer(AnswerEvent::Accepted));
    assert_eq!(record.actor, Actor::User);
    assert_eq!(
        record.detail.as_deref(),
        Some("answer accepted at place 1: use option B")
    );
}

#[test]
fn an_answer_text_of_8192_bidirectional_format_characters_stays_whole() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);
    let text = "\u{202E}".repeat(DIRECTIVE_MAX_CHARS);
    let entry = entry_with(&text, true);

    bridge.withdrawn(&entry, "withdrawn by the person");

    let detail = only_entry(&recorder).detail.expect("detail");
    let visible = "\\u202E".repeat(DIRECTIVE_MAX_CHARS);
    assert!(detail.ends_with(&visible), "the text is cut");
    assert!(!detail.contains('…'));
    assert!(detail.chars().count() <= ANSWER_DETAIL_MAX_CHARS);
    let frame = detail.chars().count() - visible.chars().count();
    assert!(frame <= ANSWER_FRAME_MAX_CHARS, "{frame}");
}

#[test]
fn a_long_reason_is_cut_and_the_whole_text_still_follows_it() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);
    let text = "\u{202E}".repeat(DIRECTIVE_MAX_CHARS);
    let entry = entry_with(&text, true);
    let long_reason = "x".repeat(4 * REASON_MAX_CHARS);

    bridge.withdrawn(&entry, &long_reason);

    let detail = only_entry(&recorder).detail.expect("detail");
    assert!(detail.ends_with(&"\\u202E".repeat(DIRECTIVE_MAX_CHARS)));
    assert!(!detail.contains(&long_reason), "the reason is cut");
}

#[test]
fn a_control_character_in_a_reason_reaches_the_record_as_an_escape() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);

    bridge.refused(AgentId::from_u128(TARGET), "a\u{7}b");

    assert_eq!(
        only_entry(&recorder).detail.as_deref(),
        Some("answer refused: a\\u0007b")
    );
}

const HOUR_MILLIS: i64 = 3_600_000;
const DAY_MILLIS: i64 = 24 * HOUR_MILLIS;

#[test]
fn the_typed_line_of_an_answer_names_the_quoted_report_and_its_time_of_day() {
    let entry = entry_with("use option B", true);

    let line = typed_line_of(&entry, QUOTED_AT_MILLIS + HOUR_MILLIS, &TimeZone::UTC);

    assert_eq!(
        line,
        "[answer from the person to your question report of 22:13: \"Use option A or B?\"] use option B"
    );
}

#[test]
fn the_typed_line_of_an_answer_to_an_earlier_day_names_that_day() {
    let entry = entry_with("use option B", true);

    let line = typed_line_of(&entry, QUOTED_AT_MILLIS + DAY_MILLIS, &TimeZone::UTC);

    assert!(line.contains("report of 22:13 on 2023-11-14:"), "{line}");
}

#[test]
fn the_typed_line_of_an_answer_without_a_report_has_the_short_heading() {
    let entry = entry_with("use option B", false);

    let line = typed_line_of(&entry, QUOTED_AT_MILLIS, &TimeZone::UTC);

    assert_eq!(line, "[answer from the person] use option B");
}

#[test]
fn the_typed_line_of_a_directive_is_its_text() {
    let mut entry = entry_with("deploy", false);
    entry.origin = Origin::Directive;

    assert_eq!(
        typed_line_of(&entry, QUOTED_AT_MILLIS, &TimeZone::UTC),
        "deploy"
    );
}

// What an outcome does to the item (0055/D9).

#[test]
fn a_submitted_answer_removes_its_item_and_marks_read_only_what_came_before_the_accept() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);
    world.notify_at(BEFORE_ACCEPT_MILLIS);
    world.notify_at(AFTER_ACCEPT_MILLIS);

    world.bridge.submitted(&entry);

    assert_eq!(world.item(), None);
    assert_eq!(world.unread_created_at(), [AFTER_ACCEPT_MILLIS]);
}

#[test]
fn a_submitted_answer_whose_item_was_dismissed_still_marks_read_and_changes_no_item() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);
    world.notify_at(BEFORE_ACCEPT_MILLIS);
    world
        .needs_you
        .dismiss(entry.target, None)
        .expect("dismiss");

    let mut heard = world.hub.subscribe();

    world.bridge.submitted(&entry);

    assert!(heard.try_recv().is_err());
    assert_eq!(world.unread_created_at(), Vec::<i64>::new());
}

#[test]
fn a_submitted_answer_marks_read_though_a_later_answer_is_the_current_one() {
    let world = World::open();
    let earlier = entry_with("use option B", true);
    let current = entry_with("use option C", true);
    world.answer_waits(&current);
    world.notify_at(BEFORE_ACCEPT_MILLIS);

    world.bridge.submitted(&earlier);

    assert_eq!(world.answer_of_item().state, AnswerState::Waits);
    assert_eq!(world.unread_created_at(), Vec::<i64>::new());
}

#[test]
fn a_submitted_answer_keeps_the_item_of_a_newer_report_and_settles_its_state() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);
    world.report_arrives();

    world.bridge.submitted(&entry);

    assert_eq!(world.answer_of_item().state, AnswerState::Settled);
    assert!(world.item().is_some_and(|item| item.report.is_some()));
}

#[test]
fn an_unsubmitted_answer_shows_typed_not_sent_with_its_reason() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);

    world.bridge.unsubmitted(&entry, "the text did not show");

    let answer = world.answer_of_item();
    assert_eq!(answer.state, AnswerState::TypedNotSent);
    assert_eq!(answer.reason.as_deref(), Some("the text did not show"));
}

#[test]
fn a_withdrawn_answer_shows_not_delivered_with_its_reason_and_text() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);

    world.bridge.withdrawn(&entry, "withdrawn by the person");

    let answer = world.answer_of_item();
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some("withdrawn by the person"));
    assert_eq!(answer.text.as_deref(), Some("use option B"));
}

#[test]
fn a_cut_off_answer_shows_not_delivered_with_the_cut_off_reason_and_text() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);

    world.bridge.cut_off(&entry);

    let answer = world.answer_of_item();
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some(REASON_CUT_OFF));
    assert_eq!(answer.text.as_deref(), Some("use option B"));
}

#[test]
fn a_lost_answer_shows_not_delivered_with_no_text() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);

    world
        .bridge
        .lost(entry.target, &entry.entry_id.as_uuid_text());

    let answer = world.answer_of_item();
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some(REASON_LOST_AT_START));
    assert_eq!(answer.text, None);
}

#[test]
fn an_outcome_of_an_earlier_answer_changes_no_item() {
    let world = World::open();
    let earlier = entry_with("use option B", true);
    let current = entry_with("use option C", true);
    world.answer_waits(&current);

    world.bridge.withdrawn(&earlier, "withdrawn by the person");
    world.bridge.unsubmitted(&earlier, "the text did not show");
    world.bridge.cut_off(&earlier);
    world
        .bridge
        .lost(earlier.target, &earlier.entry_id.as_uuid_text());

    assert_eq!(world.answer_of_item().state, AnswerState::Waits);
}

type Outcome = fn(&World, &WaitingDirective);

#[test]
fn the_record_is_written_before_the_item_changes() {
    let outcomes: [(Outcome, Option<AnswerState>); 5] = [
        (|world, entry| world.bridge.submitted(entry), None),
        (
            |world, entry| world.bridge.unsubmitted(entry, "the text did not show"),
            Some(AnswerState::TypedNotSent),
        ),
        (
            |world, entry| world.bridge.withdrawn(entry, "withdrawn by the person"),
            Some(AnswerState::NotDelivered),
        ),
        (
            |world, entry| world.bridge.cut_off(entry),
            Some(AnswerState::NotDelivered),
        ),
        (
            |world, entry| {
                world
                    .bridge
                    .lost(entry.target, &entry.entry_id.as_uuid_text());
            },
            Some(AnswerState::NotDelivered),
        ),
    ];

    for (settle, state_after) in outcomes {
        let world = World::open();
        let entry = entry_with("use option B", true);
        world.answer_waits(&entry);

        settle(&world, &entry);

        assert_eq!(world.recorder.seen_states(), [Some(AnswerState::Waits)]);
        assert_eq!(
            world.item().and_then(|item| item.answer).map(|a| a.state),
            state_after
        );
    }
}

#[test]
fn a_submitted_answer_marks_read_before_its_item_changes() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);
    world.notify_at(BEFORE_ACCEPT_MILLIS);

    world.bridge.submitted(&entry);

    assert_eq!(world.states_at_mark_read(), [Some(AnswerState::Waits)]);
}

#[test]
fn an_outcome_that_changed_the_item_publishes_the_list_with_the_answer_object() {
    let world = World::open();
    let entry = entry_with("use option B", true);
    world.answer_waits(&entry);
    let mut heard = world.hub.subscribe();

    world.bridge.withdrawn(&entry, "withdrawn by the person");

    let frame: serde_json::Value =
        serde_json::from_str(&heard.try_recv().expect("an event")).expect("json");
    assert_eq!(frame["type"], "needs_you.changed");
    let answer = &frame["items"][0]["answer"];
    assert_eq!(answer["state"], "not_delivered");
    assert_eq!(answer["reason"], "withdrawn by the person");
    assert_eq!(answer["undelivered_text"], "use option B");
}

#[test]
fn an_outcome_that_changed_no_item_publishes_nothing() {
    let world = World::open();
    let earlier = entry_with("use option B", true);
    let current = entry_with("use option C", true);
    world.answer_waits(&current);
    let mut heard = world.hub.subscribe();

    world.bridge.withdrawn(&earlier, "withdrawn by the person");

    assert!(heard.try_recv().is_err());
}
