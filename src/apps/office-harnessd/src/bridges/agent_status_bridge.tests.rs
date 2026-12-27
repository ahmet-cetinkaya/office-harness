// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn terminal_events_map_to_status_events() {
    assert_eq!(
        status_event(TerminalEvent::FirstOutput),
        Some((StatusEvent::FirstOutput, None))
    );
    assert_eq!(
        status_event(TerminalEvent::QuietPeriod),
        Some((StatusEvent::QuietPeriodElapsed, None))
    );
    assert_eq!(
        status_event(TerminalEvent::OutputResumed),
        Some((StatusEvent::Output, None))
    );
    assert_eq!(
        status_event(TerminalEvent::Exited { exit_code: 0 }),
        Some((StatusEvent::ExitedWithCodeZero, None))
    );
}

#[test]
fn a_bell_and_a_storage_failure_are_no_status_change() {
    // The bell goes to the notification bridge (0003 T3), a storage failure
    // to the alerts; neither changes the status the panel shows.
    assert_eq!(status_event(TerminalEvent::Bell), None);
    assert_eq!(status_event(TerminalEvent::OutputStorageFailed), None);
}

#[test]
fn a_failed_exit_names_the_exit_code() {
    let (event, detail) = status_event(TerminalEvent::Exited { exit_code: 3 }).expect("event");

    assert_eq!(event, StatusEvent::ExitedWithFailure);
    assert!(detail.is_some_and(|text| text.contains('3')));
}

#[test]
fn a_failed_output_file_changes_no_status() {
    assert_eq!(status_event(TerminalEvent::OutputStorageFailed), None);
}

mod runs {
    use std::sync::Arc;
    use std::time::Duration;

    use agent_application::commands::change_agent_status::ChangeAgentStatusHandler;
    use agent_application::common::briefing_text_gate::BriefingTextGate;
    use agent_application::common::errors::PortError;
    use agent_application::common::interfaces::{AgentStore, SessionStore};
    use agent_application::common::models::StatusHookStyle;
    use agent_domain::entities::{Agent, Session};
    use agent_domain::enums::AgentStatus;
    use agent_domain::value_objects::{AgentCommand, DisplayName, MachineId, SessionId};
    use kernel::{AgentId, Timestamp};
    use terminal_application::common::errors::TerminalRuntimeError;
    use terminal_application::common::interfaces::{OutputSubscriber, TerminalRuntime};
    use terminal_application::common::models::{
        Attachment, RunId, SpawnTerminalRequest, SubscriptionId,
    };
    use terminal_domain::value_objects::{OutputKey, TerminalSize};

    use super::*;
    use std::sync::atomic::Ordering;

    /// The status bridge records only stops at a sign-in screen; this keeps
    /// them for the tests that have one.
    #[derive(Default)]
    struct StopRecords(Mutex<Vec<agent_application::common::models::AgentActionEntry>>);

    impl agent_application::common::interfaces::ActionRecorder for StopRecords {
        fn record(
            &self,
            entry: &agent_application::common::models::AgentActionEntry,
        ) -> Result<(), PortError> {
            self.0.lock().expect("lock").push(entry.clone());
            Ok(())
        }
    }

    struct OneAgent(Mutex<Agent>);

    impl AgentStore for OneAgent {
        fn insert(&self, _agent: &Agent) -> Result<(), PortError> {
            Ok(())
        }

        fn find(&self, _id: AgentId) -> Result<Option<Agent>, PortError> {
            Ok(Some(self.0.lock().expect("lock").clone()))
        }

        fn list(&self) -> Result<Vec<Agent>, PortError> {
            Ok(Vec::new())
        }

        fn update_status(&self, _id: AgentId, status: AgentStatus) -> Result<(), PortError> {
            self.0.lock().expect("lock").status = status;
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

        fn delete(&self, _id: AgentId) -> Result<(), PortError> {
            Ok(())
        }
    }

    /// A session store that keeps the results of the ends it is asked for.
    #[derive(Default)]
    struct EndsOnly(Mutex<Vec<ExitResult>>);

    impl SessionStore for EndsOnly {
        fn insert(&self, _session: &Session) -> Result<(), PortError> {
            Ok(())
        }

        fn find(&self, _id: SessionId) -> Result<Option<Session>, PortError> {
            Ok(None)
        }

        fn list_for_agent(&self, _agent_id: AgentId) -> Result<Vec<Session>, PortError> {
            Ok(Vec::new())
        }

        fn latest_for_agent(&self, _agent_id: AgentId) -> Result<Option<Session>, PortError> {
            Ok(None)
        }

        fn set_cli_session_id(&self, _id: SessionId, _text: &str) -> Result<(), PortError> {
            Ok(())
        }

        fn cli_session_id_exists(&self, _cli_session_id: &str) -> Result<bool, PortError> {
            Ok(false)
        }

        fn set_task_session_id(
            &self,
            _id: SessionId,
            _task_session_id: agent_domain::value_objects::TaskSessionId,
        ) -> Result<(), PortError> {
            Ok(())
        }

        fn running(&self) -> Result<Vec<Session>, PortError> {
            Ok(Vec::new())
        }

        fn end_running(
            &self,
            _agent_id: AgentId,
            result: &ExitResult,
            _at: Timestamp,
        ) -> Result<bool, PortError> {
            self.0.lock().expect("lock").push(result.clone());
            Ok(true)
        }
    }

    /// A runtime that only knows the current run and what the test sets.
    struct RunOnly {
        run: RunId,
        /// How long the CLI drew nothing, and whether a question stands on
        /// its screen.
        screen: Mutex<(Option<Duration>, Option<bool>)>,
        has_ended: AtomicBool,
    }

    impl RunOnly {
        fn of(run: RunId) -> Self {
            Self {
                run,
                screen: Mutex::default(),
                has_ended: AtomicBool::new(false),
            }
        }
    }

    impl TerminalRuntime for RunOnly {
        fn spawn(&self, _request: &SpawnTerminalRequest) -> Result<(), TerminalRuntimeError> {
            Ok(())
        }

        fn attach(
            &self,
            agent_id: AgentId,
            _saved_output: Option<&OutputKey>,
            _size: TerminalSize,
            _subscriber: Arc<dyn OutputSubscriber>,
        ) -> Result<Attachment, TerminalRuntimeError> {
            Err(TerminalRuntimeError::NoOutput(agent_id))
        }

        fn detach(&self, _agent_id: AgentId, _subscription: SubscriptionId) {}

        fn write_input(
            &self,
            agent_id: AgentId,
            _bytes: &[u8],
        ) -> Result<(), TerminalRuntimeError> {
            Err(TerminalRuntimeError::NotRunning(agent_id))
        }

        fn paste(&self, agent_id: AgentId, _text: &str) -> Result<(), TerminalRuntimeError> {
            Err(TerminalRuntimeError::NotRunning(agent_id))
        }

        fn resize(
            &self,
            agent_id: AgentId,
            _size: TerminalSize,
        ) -> Result<bool, TerminalRuntimeError> {
            Err(TerminalRuntimeError::NotRunning(agent_id))
        }

        fn stop(&self, agent_id: AgentId, _grace: Duration) -> Result<(), TerminalRuntimeError> {
            Err(TerminalRuntimeError::NotRunning(agent_id))
        }

        fn is_running(&self, _agent_id: AgentId) -> bool {
            !self.has_ended.load(Ordering::Relaxed)
        }

        fn current_run(&self, _agent_id: AgentId) -> Option<RunId> {
            Some(self.run)
        }

        fn quiet_for(&self, _agent_id: AgentId) -> Option<Duration> {
            self.screen.lock().expect("lock").0
        }

        fn question_stands(&self, _agent_id: AgentId) -> Option<bool> {
            self.screen.lock().expect("lock").1
        }
    }

    fn bridge_for(
        agent: &Agent,
        current: RunId,
    ) -> (AgentStatusBridge, Arc<OneAgent>, Arc<EndsOnly>) {
        let (bridge, store, ends, _records) = bridge_recording(agent, current);
        (bridge, store, ends)
    }

    fn bridge_recording(
        agent: &Agent,
        current: RunId,
    ) -> (
        AgentStatusBridge,
        Arc<OneAgent>,
        Arc<EndsOnly>,
        Arc<StopRecords>,
    ) {
        let store = Arc::new(OneAgent(Mutex::new(agent.clone())));
        let log_folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config::at(log_folder.path().join("office"));
        let log = crate::bootstrap::open_log(&config).expect("log");
        let ends = Arc::new(EndsOnly::default());
        let records = Arc::new(StopRecords::default());
        let runtime = Arc::new(RunOnly::of(current));
        let hub = EventHub::new();
        let alerts = StorageAlerts::new(log.clone());
        let waits = crate::bridges::WaitTracker::default();
        let hooks = crate::bridges::HookSessions::default();
        let bridge = AgentStatusBridge {
            screen_asks: ScreenAsks {
                change_status: ChangeAgentStatusHandler::new(store.clone()),
                runtime: runtime.clone(),
                hub: hub.clone(),
                alerts: alerts.clone(),
                hooks: hooks.clone(),
                waits: waits.clone(),
                notices: Arc::new(Notices::default()),
            },
            change_status: ChangeAgentStatusHandler::new(store.clone()),
            end_session: EndSessionHandler::new(
                ends.clone(),
                Arc::new(crate::bridges::SystemClock),
            ),
            runtime,
            hub,
            order: StatusOrder::default(),
            alerts,
            log: log.clone(),
            calls: Arc::new(access_infrastructure::services::MemoryAgentCallStore::new()),
            sign_in_ends: SignInEnds::default(),
            journal: ActionJournal::new(records.clone(), Arc::new(crate::bridges::SystemClock)),
            waits,
            hooks,
            hook_launch: crate::bridges::StatusHookLaunch::for_tests(
                log_folder.path().join("hooks"),
                log.clone(),
            ),
            instructions: crate::bridges::InstructionsFiles::new(
                log_folder.path().join("instructions"),
                BriefingTextGate::new(Arc::new(kernel::NoRedaction)),
                log,
            ),
            program_status: Arc::new(Followed::default()),
            options_retry: None,
            briefing_gifts: None,
        };
        (bridge, store, ends, records)
    }

    fn running_agent() -> Agent {
        let mut agent = Agent::new(
            AgentId::generate(),
            DisplayName::parse("name", "Ana").expect("name"),
            AgentCommand::parse("claude").expect("command"),
            Some(std::env::temp_dir()),
            None,
            MachineId::generate(),
            Timestamp::from_unix_millis(1),
        )
        .expect("agent");
        agent.status = AgentStatus::Working;
        agent
    }

    #[test]
    fn a_late_exit_of_an_earlier_run_does_not_end_the_current_run() {
        let agent = running_agent();
        let (bridge, store, ends) = bridge_for(&agent, RunId(2));

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(1),
            event: TerminalEvent::Exited { exit_code: 1 },
        });

        assert_eq!(store.0.lock().expect("lock").status, AgentStatus::Working);
        assert!(ends.0.lock().expect("lock").is_empty());
    }

    #[test]
    fn an_exit_of_the_current_run_ends_it() {
        let agent = running_agent();
        let (bridge, store, ends) = bridge_for(&agent, RunId(2));

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(2),
            event: TerminalEvent::Exited { exit_code: 0 },
        });

        assert_eq!(store.0.lock().expect("lock").status, AgentStatus::Exited);
        assert_eq!(*ends.0.lock().expect("lock"), [ExitResult::Code(0)]);
    }

    #[test]
    fn the_exit_code_of_a_failed_run_reaches_its_session() {
        let agent = running_agent();
        let (bridge, _store, ends) = bridge_for(&agent, RunId(2));

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(2),
            event: TerminalEvent::Exited { exit_code: 7 },
        });

        assert_eq!(*ends.0.lock().expect("lock"), [ExitResult::Code(7)]);
    }

    #[test]
    fn a_sign_in_stop_that_ends_a_working_run_records_one_office_stop() {
        let agent = running_agent();
        let (bridge, store, _ends, records) = bridge_recording(&agent, RunId(2));
        bridge
            .sign_in_ends
            .mark(agent.id, RunId(2), "not signed in".to_owned());

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(2),
            event: TerminalEvent::Exited { exit_code: 1 },
        });

        assert_eq!(store.0.lock().expect("lock").status, AgentStatus::Failed);
        let entries = records.0.lock().expect("lock");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].action, AgentAction::Stop);
        assert_eq!(entries[0].actor, Actor::Office);
        assert_eq!(entries[0].failure.as_deref(), Some("not signed in"));
    }

    #[test]
    fn a_persons_stop_between_the_mark_and_the_exit_keeps_stopped_and_adds_no_entry() {
        let mut agent = running_agent();
        agent.status = AgentStatus::Stopped;
        let (bridge, store, _ends, records) = bridge_recording(&agent, RunId(2));
        bridge
            .sign_in_ends
            .mark(agent.id, RunId(2), "not signed in".to_owned());

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(2),
            event: TerminalEvent::Exited { exit_code: 1 },
        });

        assert_eq!(store.0.lock().expect("lock").status, AgentStatus::Stopped);
        assert!(records.0.lock().expect("lock").is_empty());
    }

    /// What a bridge asked its follower to apply.
    #[derive(Debug, Default)]
    struct Followed(Mutex<Vec<String>>);

    impl crate::bridges::ProgramStatusFollower for Followed {
        fn report(
            &self,
            agent_id: AgentId,
            run: RunId,
            state: terminal_domain::events::ProgramState,
            _at: std::time::Instant,
        ) {
            self.0
                .lock()
                .expect("lock")
                .push(format!("{agent_id} {run:?} {state:?}"));
        }

        fn report_dropped(&self, agent_id: AgentId, run: RunId, _at: std::time::Instant) {
            self.0
                .lock()
                .expect("lock")
                .push(format!("{agent_id} {run:?} dropped"));
        }
    }

    /// What the person was told of a screen ask with no status frame.
    #[derive(Debug, Default)]
    struct Notices(Mutex<Vec<&'static str>>);

    impl crate::bridges::ScreenAskNotices for Notices {
        fn asks(&self, _agent_id: AgentId) {
            self.0.lock().expect("lock").push("asks");
        }

        fn waits_without_ask(&self, _agent_id: AgentId, _turn_end: Option<&'static str>) {
            self.0.lock().expect("lock").push("waits without ask");
        }
    }

    /// A bridge with one running session and a screen that the test sets.
    struct AskFixture {
        agent: AgentId,
        bridge: AgentStatusBridge,
        store: Arc<OneAgent>,
        runtime: Arc<RunOnly>,
        notices: Arc<Notices>,
    }

    impl AskFixture {
        fn with_status(status: AgentStatus) -> Self {
            let mut agent = running_agent();
            agent.status = status;
            let run = RunId(2);
            let (mut bridge, store, _ends) = bridge_for(&agent, run);
            let runtime = Arc::new(RunOnly::of(run));
            let notices = Arc::new(Notices::default());
            bridge.runtime = runtime.clone();
            bridge.screen_asks.runtime = runtime.clone();
            bridge.screen_asks.notices = notices.clone();
            bridge.hooks.session_started(agent.id, Some(run), None);
            Self {
                agent: agent.id,
                bridge,
                store,
                runtime,
                notices,
            }
        }

        fn sees(&self, event: TerminalEvent) -> &Self {
            self.bridge.apply(AgentTerminalEvent {
                at: std::time::Instant::now(),
                agent_id: self.agent,
                run: RunId(2),
                event,
            });
            self
        }

        fn is_quiet_for(&self, quiet: Duration) -> &Self {
            self.runtime.screen.lock().expect("lock").0 = Some(quiet);
            self
        }

        /// Events were lost, and this is what the terminal says now.
        fn reads_after_a_lag(&self, stands: bool) -> &Self {
            self.runtime.screen.lock().expect("lock").1 = Some(stands);
            self.bridge.read_screens_again();
            self
        }

        fn reports(&self, kind: crate::server::HookEventKind) {
            let report = crate::server::HookReport {
                agent_id: self.agent,
                session: String::new(),
                kind,
                from_helper: false,
                session_title: None,
            };
            let _ = self.bridge.hooks.apply_report(&report, RunId(2));
        }

        fn state(&self) -> (AgentStatus, bool) {
            (
                self.store.0.lock().expect("lock").status,
                self.bridge.hooks.ask_open(self.agent),
            )
        }

        fn told(&self) -> Vec<&'static str> {
            self.notices.0.lock().expect("lock").clone()
        }
    }

    const ASKS: (AgentStatus, bool) = (AgentStatus::WaitingForInput, true);
    const WORKS: (AgentStatus, bool) = (AgentStatus::Working, false);
    const WAITS: (AgentStatus, bool) = (AgentStatus::WaitingForInput, false);
    const STILL_DRAWS: Duration = Duration::from_millis(80);
    const LONG_QUIET: Duration = Duration::from_secs(60);

    #[test]
    fn a_question_on_the_screen_of_a_working_agent_opens_an_ask_that_output_does_not_end() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture.sees(TerminalEvent::QuestionShown);
        assert_eq!(fixture.state(), ASKS);
        // The frame tells the person, so nothing else does.
        assert_eq!(fixture.told(), Vec::<&str>::new());

        fixture
            .sees(TerminalEvent::QuietPeriod)
            .sees(TerminalEvent::OutputResumed)
            .sees(TerminalEvent::QuestionShown);
        assert_eq!(fixture.state(), ASKS);
        assert_eq!(fixture.told(), Vec::<&str>::new());
    }

    #[test]
    fn a_question_on_the_screen_of_a_waiting_agent_is_told_once() {
        let fixture = AskFixture::with_status(AgentStatus::WaitingForInput);
        fixture.sees(TerminalEvent::QuestionShown);
        fixture.sees(TerminalEvent::QuestionShown);
        assert_eq!(fixture.state(), ASKS);
        assert_eq!(fixture.told(), ["asks"]);
    }

    #[test]
    fn a_question_that_left_shows_work_when_the_cli_draws() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture
            .sees(TerminalEvent::QuestionShown)
            .is_quiet_for(STILL_DRAWS)
            .sees(TerminalEvent::QuestionGone);
        assert_eq!(fixture.state(), WORKS);
        assert_eq!(fixture.told(), Vec::<&str>::new());
        fixture.sees(TerminalEvent::QuietPeriod);
        assert_eq!(fixture.state(), WAITS);
    }

    #[test]
    fn a_question_that_left_a_quiet_cli_leaves_a_plain_wait() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture
            .sees(TerminalEvent::QuestionShown)
            .is_quiet_for(LONG_QUIET)
            .sees(TerminalEvent::QuestionGone);
        assert_eq!(fixture.state(), WAITS);
        assert_eq!(fixture.told(), ["waits without ask"]);
    }

    #[test]
    fn a_question_in_an_exact_session_changes_nothing_until_the_session_turns_late() {
        use crate::server::HookEventKind;
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture.reports(HookEventKind::TurnStarted);
        fixture.sees(TerminalEvent::QuestionShown);
        assert_eq!(fixture.state(), WORKS);

        // The turn is silent for a whole quiet period: 0024/FR-014.
        fixture.sees(TerminalEvent::QuietPeriod);
        assert_eq!(fixture.state(), ASKS);
    }

    #[test]
    fn the_first_report_ends_a_screen_ask() {
        use crate::server::HookEventKind;
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture.sees(TerminalEvent::QuestionShown);
        fixture.reports(HookEventKind::TurnStarted);
        assert!(!fixture.bridge.hooks.ask_open(fixture.agent));
        assert!(!fixture.bridge.hooks.screen_ask_open(fixture.agent));
        fixture.sees(TerminalEvent::QuestionGone);
        assert_eq!(fixture.told(), Vec::<&str>::new());
    }

    #[test]
    fn an_exit_during_a_screen_ask_ends_the_session_and_the_ask() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture
            .sees(TerminalEvent::QuestionShown)
            .sees(TerminalEvent::Exited { exit_code: 0 });
        assert_eq!(fixture.state(), (AgentStatus::Exited, false));
    }

    #[test]
    fn a_question_that_a_stop_overtook_calls_nobody() {
        let fixture = AskFixture::with_status(AgentStatus::Stopped);
        fixture.runtime.has_ended.store(true, Ordering::Relaxed);
        fixture.sees(TerminalEvent::QuestionShown);
        assert_eq!(fixture.state().0, AgentStatus::Stopped);
        assert_eq!(fixture.told(), Vec::<&str>::new());
    }

    #[test]
    fn a_redraw_after_an_ask_that_changed_no_status_is_no_new_wait() {
        use crate::bridges::{Change, StatusChange};
        let fixture = AskFixture::with_status(AgentStatus::WaitingForInput);
        let waits = &fixture.bridge.waits;
        let _first_wait = waits.classify(fixture.agent, StatusChange::ToWaitingForInput);
        fixture
            .sees(TerminalEvent::QuestionShown)
            .is_quiet_for(LONG_QUIET)
            .sees(TerminalEvent::QuestionGone);
        assert_eq!(
            waits.classify(fixture.agent, StatusChange::ToWorking),
            Change::Unprompted
        );
    }

    #[test]
    fn a_lost_end_of_a_question_is_read_from_the_terminal() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture
            .sees(TerminalEvent::QuestionShown)
            .is_quiet_for(STILL_DRAWS)
            .reads_after_a_lag(false);
        assert_eq!(fixture.state(), WORKS);
    }

    #[test]
    fn a_lost_start_of_a_question_is_read_from_the_terminal() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture.reads_after_a_lag(true);
        assert_eq!(fixture.state(), ASKS);
        fixture.reads_after_a_lag(true);
        assert_eq!(fixture.told(), Vec::<&str>::new());
    }

    fn followed_bridge(agent: &Agent) -> (AgentStatusBridge, Arc<Followed>) {
        let (mut bridge, _store, _ends) = bridge_for(agent, RunId(2));
        let followed = Arc::new(Followed::default());
        bridge.program_status = followed.clone();
        (bridge, followed)
    }

    #[test]
    fn a_program_status_event_goes_to_the_follower_and_changes_no_status() {
        use terminal_domain::events::ProgramState;
        let agent = running_agent();
        let (bridge, followed) = followed_bridge(&agent);

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(2),
            event: TerminalEvent::ProgramStatus {
                state: ProgramState::Blocked,
                at: std::time::Instant::now(),
            },
        });

        assert_eq!(
            *followed.0.lock().expect("lock"),
            [format!("{} RunId(2) Blocked", agent.id)]
        );
    }

    #[test]
    fn a_report_of_an_earlier_run_is_not_passed_on() {
        use terminal_domain::events::ProgramState;
        let agent = running_agent();
        let (bridge, followed) = followed_bridge(&agent);

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(1),
            event: TerminalEvent::ProgramStatus {
                state: ProgramState::Working,
                at: std::time::Instant::now(),
            },
        });

        assert!(followed.0.lock().expect("lock").is_empty());
    }

    #[test]
    fn a_dropped_blocked_report_is_passed_on_as_dropped() {
        let agent = running_agent();
        let (bridge, followed) = followed_bridge(&agent);

        bridge.apply(AgentTerminalEvent {
            at: std::time::Instant::now(),
            agent_id: agent.id,
            run: RunId(2),
            event: TerminalEvent::ProgramStatusDropped {
                at: std::time::Instant::now(),
            },
        });

        assert_eq!(
            *followed.0.lock().expect("lock"),
            [format!("{} RunId(2) dropped", agent.id)]
        );
    }

    #[tokio::test]
    async fn a_lagged_receiver_reads_whether_a_question_stands() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture.runtime.screen.lock().expect("lock").1 = Some(true);
        let hooks = fixture.bridge.hooks.clone();
        let agent = fixture.agent;
        let (sender, receiver) = broadcast::channel(2);
        for _ in 0..5 {
            sender
                .send(AgentTerminalEvent {
                    at: std::time::Instant::now(),
                    agent_id: agent,
                    run: RunId(2),
                    event: TerminalEvent::Bell,
                })
                .expect("receiver");
        }

        fixture.bridge.clone().spawn(receiver);

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !hooks.ask_open(agent) {
            assert!(std::time::Instant::now() < deadline, "no ask opened");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    #[tokio::test]
    async fn a_lagged_receiver_takes_back_the_access_of_a_session_that_ended() {
        let fixture = AskFixture::with_status(AgentStatus::Working);
        fixture.runtime.has_ended.store(true, Ordering::Relaxed);
        let agent = fixture.agent;
        let calls = Arc::clone(&fixture.bridge.calls);
        calls.issue(agent, "session").expect("credential");
        let hook_launch = fixture.bridge.hook_launch.clone();
        hook_launch.set_port(4321);
        let session = SessionId::generate().to_string();
        hook_launch
            .activate(agent, &session, StatusHookStyle::RunOptions)
            .expect("hook secret");
        let (sender, receiver) = broadcast::channel(2);
        for _ in 0..5 {
            sender
                .send(AgentTerminalEvent {
                    at: std::time::Instant::now(),
                    agent_id: agent,
                    run: RunId(2),
                    event: TerminalEvent::Bell,
                })
                .expect("receiver");
        }

        fixture.bridge.clone().spawn(receiver);

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while calls.current(agent).is_some() || hook_launch.session_of(agent).is_some() {
            assert!(std::time::Instant::now() < deadline, "the access stayed");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    #[tokio::test]
    async fn a_lagged_receiver_holds_typing_of_every_program_status_run() {
        use crate::bridges::{SessionStart, StatusChannel};
        let agent = running_agent();
        let (bridge, _followed) = followed_bridge(&agent);
        bridge.hooks.session_started_on(
            agent.id,
            Some(RunId(2)),
            SessionStart {
                channel: StatusChannel::ProgramStatus,
                reason: None,
                note: None,
            },
        );
        let hooks = bridge.hooks.clone();
        let (sender, receiver) = broadcast::channel(2);
        for _ in 0..5 {
            sender
                .send(AgentTerminalEvent {
                    at: std::time::Instant::now(),
                    agent_id: agent.id,
                    run: RunId(2),
                    event: TerminalEvent::Bell,
                })
                .expect("receiver");
        }

        bridge.spawn(receiver);

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !hooks.blocks_typing(agent.id) {
            assert!(std::time::Instant::now() < deadline, "typing never held");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(!hooks.ask_open(agent.id));
    }
}
