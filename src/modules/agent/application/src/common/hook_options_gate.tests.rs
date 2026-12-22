// SPDX-License-Identifier: AGPL-3.0-or-later

//! The gate of the status options of a start (0057 D4): the fake program
//! `optioned` takes run options.

use std::sync::Mutex;

use agent_domain::enums::AgentStatus;
use tempfile::TempDir;

use super::*;
use crate::common::errors::PortError;
use crate::common::interfaces::{FailureReporter, SettingsStore, StatusCommandRunner};
use crate::common::models::StatusHooksRequest;
use crate::common::session_launcher::LaunchKind;
use crate::test_support::{
    FAKE_OWN_HOOK_REASON, FAKE_STATUS_OPTION_VALUE, FakeAdapters, FakeStatusCommands,
    IgnoredFailures, Office,
};

const OLDER_REASON: &str = "codex 0.165.9 is older than 0.166.0, so it runs without status hooks";
const PRE_RELEASE_REASON: &str =
    "codex 0.166.0-alpha.2 is older than 0.166.0, so it runs without status hooks";
const NEWER_REASON: &str = "codex 0.166.1 is newer than the versions the office has checked, so \
     it runs without status hooks";
const NO_VERSION_REASON_TEXT: &str = "codex gave no version, so it runs without status hooks";
const TIMED_OUT_REASON_TEXT: &str = "codex did not answer the status check within 5 seconds";
const NOT_ACCEPTED_REASON_TEXT: &str = "codex did not accept the status options";
const UNSAFE_REASON_TEXT: &str = "the status options cannot be passed to this command safely";
const SYSTEM_REASON: &str = "the hook shell of codex is PowerShell on this system";

fn ended(exit_code: i32, output: &str) -> StatusRunResult {
    StatusRunResult::Ended {
        exit_code: Some(exit_code),
        output: output.to_owned(),
    }
}

/// Runs the fake and moves the test clock as a slow question does: a
/// question that timed out took the whole time of the check, and the
/// version question takes `version_takes` when it answers.
struct SlowRunner {
    inner: Arc<FakeStatusCommands>,
    elapsed: Arc<Mutex<Duration>>,
    version_takes: Mutex<Duration>,
}

impl StatusCommandRunner for SlowRunner {
    fn run(&self, run: &StatusRun) -> StatusRunResult {
        let result = self.inner.run(run);
        let took = match &result {
            StatusRunResult::TimedOut => run.timeout,
            _ if run.arguments == ["--version"] => *self.version_takes.lock().expect("took"),
            _ => Duration::ZERO,
        };
        *self.elapsed.lock().expect("clock") += took;
        result
    }
}

/// An office with one `optioned` agent, a gate over its fakes, and a clock
/// that only the test moves.
struct Rig {
    office: Office,
    gate: HookOptionsGate,
    agent: Agent,
    folder: std::path::PathBuf,
    elapsed: Arc<Mutex<Duration>>,
    runner: Arc<SlowRunner>,
}

impl Rig {
    fn new() -> Self {
        Self::with_command(
            "optioned",
            StatusOptionsOffer::Value(FAKE_STATUS_OPTION_VALUE.to_owned()),
        )
    }

    fn with_command(command: &str, offer: StatusOptionsOffer) -> Self {
        let office = Office::new();
        office
            .status_commands
            .answer_version_with(ended(0, "codex-cli 0.166.0\n"));
        let folder = TempDir::new().expect("folder").keep();
        let agent = office.add_agent("Ana", command, &folder, AgentStatus::Stopped);
        let base = Instant::now();
        let elapsed = Arc::new(Mutex::new(Duration::ZERO));
        let clock_elapsed = Arc::clone(&elapsed);
        let runner = Arc::new(SlowRunner {
            inner: office.status_commands.clone(),
            elapsed: Arc::clone(&elapsed),
            version_takes: Mutex::default(),
        });
        let gate = HookOptionsGate::new(
            Arc::new(FakeAdapters),
            office.settings.clone(),
            Arc::new(IgnoredFailures),
            runner.clone(),
            offer,
        )
        .with_clock(Arc::new(move || {
            base + *clock_elapsed.lock().expect("clock")
        }));
        Self {
            office,
            gate,
            agent,
            folder,
            elapsed,
            runner,
        }
    }

    /// The version question answers after `time`.
    fn version_takes(&self, time: Duration) {
        *self.runner.version_takes.lock().expect("took") = time;
    }

    /// A gate over the same fakes that takes `version` as the newest
    /// checked release.
    fn checked_up_to(mut self, version: CliVersion) -> Self {
        self.gate = self.gate.with_checked_up_to(version);
        self
    }

    fn advance(&self, by: Duration) {
        *self.elapsed.lock().expect("clock") += by;
    }

    fn decide(&self) -> HookOptionsDecision {
        self.gate.decision_for_start(
            self.agent.id,
            "optioned",
            &self.folder,
            &OfficeAdditions::default(),
        )
    }

    fn version_now(&self, output: &str) {
        self.office
            .status_commands
            .answer_version_with(ended(0, output));
    }

    fn switch_hook_status_off(&self) {
        let mut settings = self.office.settings.current();
        settings.hook_status = false;
        self.office.settings.save(&settings).expect("settings");
    }

    fn features_runs(&self) -> Vec<StatusRun> {
        self.office
            .status_commands
            .runs()
            .into_iter()
            .filter(|run| run.arguments.first().is_some_and(|word| word == "features"))
            .collect()
    }

    fn run_count(&self) -> usize {
        self.office.status_commands.runs().len()
    }
}

fn refused(reason: &str) -> HookOptionsDecision {
    HookOptionsDecision::Refused(reason.to_owned())
}

fn is_accepted(decision: &HookOptionsDecision) -> bool {
    matches!(decision, HookOptionsDecision::Accepted(_))
}

#[test]
fn a_checked_version_that_loads_the_options_is_accepted() {
    let rig = Rig::new();

    let decision = rig.decide();

    let HookOptionsDecision::Accepted(key) = decision else {
        panic!("not accepted: {decision:?}");
    };
    assert_eq!(key.program, "optioned");
    let runs = rig.office.status_commands.runs();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].arguments, ["--version"]);
    assert_eq!(
        runs[1].arguments,
        ["features", "list", "-c", FAKE_STATUS_OPTION_VALUE]
    );
    assert_eq!(runs[1].key_variables.len(), 0);
    assert_eq!(runs[1].timeout, OPTIONS_CHECK_TIMEOUT);
    assert_eq!(runs[1].working_folder, rig.folder);
}

#[test]
fn a_version_below_the_oldest_checked_gives_the_older_reason_and_no_second_run() {
    let rig = Rig::new();
    rig.version_now("codex-cli 0.165.9");

    assert_eq!(rig.decide(), refused(OLDER_REASON));
    assert_eq!(rig.features_runs().len(), 0);
}

#[test]
fn a_pre_release_of_the_oldest_checked_counts_as_below_it() {
    let rig = Rig::new();
    rig.version_now("codex-cli 0.166.0-alpha.2");

    assert_eq!(rig.decide(), refused(PRE_RELEASE_REASON));
    assert_eq!(rig.features_runs().len(), 0);
}

#[test]
fn a_version_above_the_newest_checked_gives_the_newer_reason_and_no_second_run() {
    let rig = Rig::new().checked_up_to(CliVersion::new(0, 166, 0));
    rig.version_now("codex-cli 0.166.1");

    assert_eq!(rig.decide(), refused(NEWER_REASON));
    assert_eq!(rig.features_runs().len(), 0);
}

#[test]
fn a_pre_release_of_the_next_release_is_above_the_newest_checked() {
    let rig = Rig::new().checked_up_to(CliVersion::new(0, 166, 0));
    rig.version_now("codex-cli 0.166.1-alpha.1");

    assert!(
        matches!(rig.decide(), HookOptionsDecision::Refused(reason) if reason.contains("newer"))
    );
}

#[test]
fn no_version_gives_the_no_version_reason_and_no_second_run() {
    for result in [
        ended(0, ""),
        StatusRunResult::CouldNotRun("not found".to_owned()),
        StatusRunResult::UnsafeBatch,
    ] {
        let rig = Rig::new();
        rig.office.status_commands.answer_version_with(result);

        assert_eq!(rig.decide(), refused(NO_VERSION_REASON_TEXT));
        assert_eq!(rig.features_runs().len(), 0);
    }
}

#[test]
fn a_cli_that_does_not_load_the_options_gives_the_not_accepted_reason() {
    for result in [
        ended(1, "unknown field"),
        StatusRunResult::CouldNotRun("not found".to_owned()),
        StatusRunResult::Skipped,
    ] {
        let rig = Rig::new();
        rig.office.status_commands.answer_with(result);

        assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
    }
}

#[test]
fn a_failure_that_the_plain_question_shares_is_not_kept_for_other_agents() {
    let rig = Rig::new();
    rig.office
        .status_commands
        .answer_with(ended(1, "bad CODEX_HOME"));
    rig.office
        .status_commands
        .answer_plain_features_with(ended(1, "bad CODEX_HOME"));

    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
    rig.office.status_commands.answer_with(ended(0, ""));

    assert!(is_accepted(&rig.decide()), "another setup is not poisoned");
}

#[test]
fn a_start_that_could_not_spawn_or_ran_not_is_not_kept() {
    for result in [
        StatusRunResult::CouldNotRun("resource temporarily unavailable".to_owned()),
        StatusRunResult::Skipped,
    ] {
        let rig = Rig::new();
        rig.office.status_commands.answer_with(result);

        assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
        rig.office.status_commands.answer_with(ended(0, ""));

        assert!(is_accepted(&rig.decide()));
    }
}

#[test]
fn a_run_without_the_options_that_lived_on_keeps_not_accepted_for_the_release() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    let session = SessionId::generate();
    rig.gate.mark_skip(
        rig.agent.id,
        HookOptionsSkip {
            check_key,
            run: SessionId::generate(),
        },
    );
    rig.gate.claim_skip(rig.agent.id, session);
    let window = Duration::from_secs(5);

    rig.gate
        .settle_claimed_skip(rig.agent.id, session, Instant::now() + window, window);

    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
}

#[test]
fn a_run_without_the_options_that_ended_early_keeps_nothing() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    let session = SessionId::generate();
    rig.gate.mark_skip(
        rig.agent.id,
        HookOptionsSkip {
            check_key,
            run: SessionId::generate(),
        },
    );
    rig.gate.claim_skip(rig.agent.id, session);

    rig.gate.settle_claimed_skip(
        rig.agent.id,
        session,
        Instant::now(),
        Duration::from_secs(5),
    );

    assert!(is_accepted(&rig.decide()));
}

#[test]
fn a_start_that_replaces_a_long_lived_run_without_the_options_keeps_not_accepted() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    let skip = HookOptionsSkip {
        check_key,
        run: SessionId::generate(),
    };
    rig.gate.mark_skip(rig.agent.id, skip.clone());
    rig.gate.claim_skip(rig.agent.id, SessionId::generate());
    rig.advance(OPTIONS_RETRY_WINDOW);
    rig.gate.mark_skip(rig.agent.id, skip);

    rig.gate.claim_skip(rig.agent.id, SessionId::generate());

    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
}

#[test]
fn a_start_that_replaces_a_short_lived_run_without_the_options_keeps_nothing() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    let skip = HookOptionsSkip {
        check_key,
        run: SessionId::generate(),
    };
    rig.gate.mark_skip(rig.agent.id, skip.clone());
    rig.gate.claim_skip(rig.agent.id, SessionId::generate());
    rig.gate.mark_skip(rig.agent.id, skip);

    rig.gate.claim_skip(rig.agent.id, SessionId::generate());

    assert!(is_accepted(&rig.decide()));
}

#[test]
fn the_end_of_another_session_does_not_settle_a_claimed_mark() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    rig.gate.mark_skip(
        rig.agent.id,
        HookOptionsSkip {
            check_key,
            run: SessionId::generate(),
        },
    );
    rig.gate.claim_skip(rig.agent.id, SessionId::generate());
    let window = Duration::from_secs(5);

    rig.gate.settle_claimed_skip(
        rig.agent.id,
        SessionId::generate(),
        Instant::now() + window,
        window,
    );

    assert!(is_accepted(&rig.decide()));
}

#[test]
fn an_unsafe_batch_start_gives_its_reason_and_is_not_kept() {
    let rig = Rig::new();
    rig.office
        .status_commands
        .answer_with(StatusRunResult::UnsafeBatch);

    assert_eq!(rig.decide(), refused(UNSAFE_REASON_TEXT));
    assert_eq!(rig.decide(), refused(UNSAFE_REASON_TEXT));

    assert_eq!(
        rig.features_runs().len(),
        2,
        "nothing was spawned, so nothing is kept"
    );
}

#[test]
fn an_accepted_verdict_is_kept_per_program() {
    let rig = Rig::new();

    assert!(is_accepted(&rig.decide()));
    assert!(is_accepted(&rig.decide()));
    assert_eq!(
        rig.features_runs().len(),
        1,
        "the second start asks only the version"
    );
    assert_eq!(rig.run_count(), 3);
}

#[test]
fn a_new_version_of_the_program_checks_again() {
    let rig = Rig::new().checked_up_to(CliVersion::new(0, 166, 1));
    assert!(is_accepted(&rig.decide()));
    assert_eq!(rig.features_runs().len(), 1);

    rig.version_now("codex-cli 0.166.1");

    assert!(is_accepted(&rig.decide()));
    assert_eq!(rig.features_runs().len(), 2, "the new version asks again");
}

#[test]
fn the_reason_of_a_pre_release_shows_what_the_cli_printed() {
    let rig = Rig::new().checked_up_to(CliVersion::new(0, 166, 1));
    rig.version_now("codex-cli 0.165.0-rc.1");

    assert!(
        matches!(rig.decide(), HookOptionsDecision::Refused(reason) if reason.contains("0.165.0-rc.1"))
    );
}

#[test]
fn a_verdict_is_not_shared_between_programs() {
    let rig = Rig::new();
    rig.decide();

    let other = rig.gate.decision_for_start(
        rig.agent.id,
        "other-optioned",
        &rig.folder,
        &OfficeAdditions::default(),
    );

    assert!(is_accepted(&other));
    assert_eq!(rig.features_runs().len(), 2);
}

#[test]
fn a_rejection_is_kept_and_a_new_version_checks_again() {
    let rig = Rig::new();
    rig.office.status_commands.answer_with(ended(1, ""));

    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
    let asked = rig.features_runs().len();
    assert_eq!(asked, 2, "the question with the options, then without");
    rig.office.status_commands.answer_with(ended(0, ""));
    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
    assert_eq!(rig.features_runs().len(), asked, "the rejection is kept");
}

#[test]
fn a_time_out_of_the_second_question_is_kept_per_program_and_version() {
    let rig = Rig::new();
    rig.office
        .status_commands
        .answer_with(StatusRunResult::TimedOut);

    assert_eq!(rig.decide(), refused(TIMED_OUT_REASON_TEXT));
    assert_eq!(rig.decide(), refused(TIMED_OUT_REASON_TEXT));

    assert_eq!(rig.features_runs().len(), 1);
}

#[test]
fn a_time_out_of_the_version_question_pauses_the_program_for_a_minute() {
    let rig = Rig::new();
    rig.office
        .status_commands
        .answer_version_with(StatusRunResult::TimedOut);

    assert_eq!(rig.decide(), refused(TIMED_OUT_REASON_TEXT));
    assert_eq!(rig.run_count(), 1);

    rig.version_now("codex-cli 0.166.0");
    // The question took its five seconds, and the pause counts from its end.
    rig.advance(Duration::from_secs(59));
    assert_eq!(rig.decide(), refused(TIMED_OUT_REASON_TEXT));
    assert_eq!(rig.run_count(), 1, "a start in the pause runs nothing");

    rig.advance(Duration::from_secs(1));
    assert!(is_accepted(&rig.decide()));
    assert_eq!(rig.run_count(), 3);
}

#[test]
fn a_check_with_no_time_left_asks_nothing_and_keeps_nothing() {
    let rig = Rig::new();
    rig.version_takes(OPTIONS_CHECK_TIMEOUT);

    assert_eq!(rig.decide(), refused(TIMED_OUT_REASON_TEXT));
    assert_eq!(rig.features_runs().len(), 0, "no time, no question");

    rig.version_takes(Duration::ZERO);
    assert!(is_accepted(&rig.decide()));
    assert_eq!(
        rig.features_runs().len(),
        1,
        "the lack of time was not kept"
    );
}

#[test]
fn the_pause_of_one_program_leaves_another_alone() {
    let rig = Rig::new();
    rig.office
        .status_commands
        .answer_version_with(StatusRunResult::TimedOut);
    rig.decide();
    rig.version_now("codex-cli 0.166.0");

    let other = rig.gate.decision_for_start(
        rig.agent.id,
        "other-optioned",
        &rig.folder,
        &OfficeAdditions::default(),
    );

    assert!(is_accepted(&other));
}

#[test]
fn hook_status_off_gives_its_reason_and_runs_nothing() {
    let rig = Rig::new();
    rig.switch_hook_status_off();

    assert_eq!(rig.decide(), refused(HOOK_STATUS_OFF_REASON));
    assert_eq!(rig.run_count(), 0);
}

#[test]
fn a_system_without_the_options_gives_its_reason_and_runs_nothing() {
    let rig = Rig::with_command(
        "optioned",
        StatusOptionsOffer::Unavailable(SYSTEM_REASON.to_owned()),
    );

    assert_eq!(rig.decide(), refused(SYSTEM_REASON));
    assert_eq!(rig.run_count(), 0);
}

#[test]
fn the_setting_comes_before_the_system_reason() {
    let rig = Rig::with_command(
        "optioned",
        StatusOptionsOffer::Unavailable(SYSTEM_REASON.to_owned()),
    );
    rig.switch_hook_status_off();

    assert_eq!(rig.decide(), refused(HOOK_STATUS_OFF_REASON));
}

#[test]
fn a_marked_agent_gets_the_not_accepted_reason_and_no_check_until_the_mark_is_cleared() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    let runs_before = rig.run_count();
    let skip = HookOptionsSkip {
        check_key,
        run: SessionId::generate(),
    };

    rig.gate.mark_skip(rig.agent.id, skip.clone());

    assert_eq!(rig.gate.skip_of(rig.agent.id), Some(skip));
    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
    assert_eq!(
        rig.decide(),
        refused(NOT_ACCEPTED_REASON_TEXT),
        "a second prepare of the same start keeps the choice"
    );
    assert_eq!(
        rig.run_count(),
        runs_before,
        "no check runs for a marked agent"
    );

    rig.gate.clear_skip(rig.agent.id);

    assert_eq!(rig.gate.skip_of(rig.agent.id), None);
    assert!(is_accepted(&rig.decide()));
}

#[test]
fn a_mark_belongs_to_one_agent() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };
    let other_agent = rig
        .office
        .add_agent("Bo", "optioned", &rig.folder, AgentStatus::Stopped);
    rig.gate.mark_skip(
        other_agent.id,
        HookOptionsSkip {
            check_key,
            run: SessionId::generate(),
        },
    );

    assert!(is_accepted(&rig.decide()));
}

#[test]
fn a_kept_rejection_replaces_an_accepted_verdict() {
    let rig = Rig::new();
    let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
        panic!("accepted first");
    };

    rig.gate.keep_rejection(&check_key);

    assert_eq!(rig.decide(), refused(NOT_ACCEPTED_REASON_TEXT));
}

#[test]
fn a_check_ahead_answers_the_start_without_a_second_check() {
    let rig = Rig::new();

    let scope = rig
        .gate
        .check_ahead(&rig.agent, &rig.folder, &OfficeAdditions::default())
        .expect("checked");
    rig.version_now("codex-cli 0.165.9");
    let decision = rig.decide();
    drop(scope);

    assert!(is_accepted(&decision));
    assert_eq!(rig.run_count(), 2);
}

#[test]
fn the_answer_of_a_check_ahead_is_gone_with_its_scope() {
    let rig = Rig::new();
    drop(
        rig.gate
            .check_ahead(&rig.agent, &rig.folder, &OfficeAdditions::default()),
    );
    rig.version_now("codex-cli 0.165.9");

    assert_eq!(rig.decide(), refused(OLDER_REASON));
}

#[test]
fn no_check_runs_ahead_for_a_command_with_its_own_hook_options() {
    let rig = Rig::with_command(
        "optioned --own-hook",
        StatusOptionsOffer::Value(FAKE_STATUS_OPTION_VALUE.to_owned()),
    );

    let scope = rig
        .gate
        .check_ahead(&rig.agent, &rig.folder, &OfficeAdditions::default());

    assert!(scope.is_none());
    assert_eq!(rig.run_count(), 0);
}

#[test]
fn no_check_runs_ahead_when_a_rule_decides_or_the_program_takes_no_run_options() {
    let off = Rig::new();
    off.switch_hook_status_off();
    let marked = Rig::new();
    marked.gate.mark_skip(
        marked.agent.id,
        HookOptionsSkip {
            check_key: HookCheckKey {
                program: "optioned".to_owned(),
                release: CheckedRelease {
                    version: CHECKED_UP_TO,
                    pre_release_suffix: None,
                },
            },
            run: SessionId::generate(),
        },
    );
    let plain = Rig::with_command("claude", StatusOptionsOffer::Value("v".to_owned()));
    for rig in [&off, &marked, &plain] {
        let scope = rig
            .gate
            .check_ahead(&rig.agent, &rig.folder, &OfficeAdditions::default());

        assert!(scope.is_none());
        assert_eq!(rig.run_count(), 0);
    }
}

struct UnreadableSettings;

impl SettingsStore for UnreadableSettings {
    fn load(&self) -> Result<agent_domain::value_objects::Settings, PortError> {
        Err(PortError::Storage {
            message: "the settings are locked".to_owned(),
            is_disk_failure: false,
        })
    }

    fn save(&self, _settings: &agent_domain::value_objects::Settings) -> Result<(), PortError> {
        Ok(())
    }
}

#[derive(Default)]
struct CountingFailures(Mutex<usize>);

impl FailureReporter for CountingFailures {
    fn report(&self, _error: &PortError) {
        *self.0.lock().expect("count") += 1;
    }

    fn note(&self, _message: &str) {}
}

#[test]
fn settings_that_cannot_be_read_are_reported_once_for_a_start() {
    let rig = Rig::new();
    let failures = Arc::new(CountingFailures::default());
    let gate = HookOptionsGate::new(
        Arc::new(FakeAdapters),
        Arc::new(UnreadableSettings),
        failures.clone(),
        rig.office.status_commands.clone(),
        StatusOptionsOffer::Value(FAKE_STATUS_OPTION_VALUE.to_owned()),
    );

    let ahead = gate.check_ahead(&rig.agent, &rig.folder, &OfficeAdditions::default());
    let decision = gate.decision_for_start(
        rig.agent.id,
        "optioned",
        &rig.folder,
        &OfficeAdditions::default(),
    );

    assert!(ahead.is_none());
    assert_eq!(decision, refused(SETTINGS_UNREADABLE_REASON));
    assert_eq!(*failures.0.lock().expect("count"), 1);
    assert_eq!(rig.run_count(), 0);
}

mod order_in_the_launcher {
    use super::*;

    fn request_of(
        rig: &Rig,
        launcher: &crate::common::session_launcher::SessionLauncher,
    ) -> StatusHooksRequest {
        launcher
            .prepare(&rig.agent, &LaunchKind::NewTask)
            .expect("prepare");
        rig.office
            .terminals
            .prepared()
            .pop()
            .expect("a prepare request")
            .status_hooks
    }

    #[test]
    fn a_command_with_its_own_hook_options_shows_that_reason_even_with_hook_status_off() {
        let rig = Rig::with_command(
            "optioned --own-hook",
            StatusOptionsOffer::Value(FAKE_STATUS_OPTION_VALUE.to_owned()),
        );
        rig.switch_hook_status_off();

        assert_eq!(
            request_of(&rig, &rig.office.launcher()),
            StatusHooksRequest::Refused(FAKE_OWN_HOOK_REASON.to_owned())
        );
        assert_eq!(rig.run_count(), 0);
    }

    #[test]
    fn hook_status_off_runs_no_check() {
        let rig = Rig::new();
        rig.switch_hook_status_off();

        assert_eq!(
            request_of(&rig, &rig.office.launcher()),
            StatusHooksRequest::Refused(HOOK_STATUS_OFF_REASON.to_owned())
        );
        assert_eq!(rig.run_count(), 0);
    }

    #[test]
    fn a_checked_start_wants_the_run_options() {
        let rig = Rig::new();

        assert_eq!(
            request_of(&rig, &rig.office.launcher()),
            StatusHooksRequest::Wanted(crate::common::models::StatusHookStyle::RunOptions)
        );
    }

    #[test]
    fn a_version_outside_the_range_refuses_with_its_reason() {
        let rig = Rig::new();
        rig.version_now("codex-cli 0.165.9");

        assert_eq!(
            request_of(&rig, &rig.office.launcher()),
            StatusHooksRequest::Refused(OLDER_REASON.to_owned())
        );
    }

    #[test]
    fn the_scope_taken_ahead_answers_the_start_of_the_same_launcher() {
        let rig = Rig::new();
        let launcher = rig.office.launcher();

        let scope = launcher.check_starts_ahead(rig.agent.id).expect("checked");
        rig.version_now("codex-cli 0.165.9");
        let request = request_of(&rig, &launcher);
        drop(scope);

        assert_eq!(
            request,
            StatusHooksRequest::Wanted(crate::common::models::StatusHookStyle::RunOptions)
        );
        assert_eq!(rig.features_runs().len(), 1);
    }

    #[test]
    fn the_check_ahead_of_a_retry_runs_no_options_check() {
        let rig = Rig::new();
        let launcher = rig.office.launcher();

        let scope = launcher.check_retry_ahead(rig.agent.id);
        drop(scope);

        assert_eq!(rig.features_runs().len(), 0);
    }

    #[test]
    fn a_start_that_never_spawned_leaves_the_mark_for_the_next_start() {
        let rig = Rig::new();
        let launcher = rig.office.launcher();
        let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
            panic!("accepted first");
        };
        let skip = HookOptionsSkip {
            check_key,
            run: SessionId::generate(),
        };
        launcher
            .hook_options()
            .mark_skip(rig.agent.id, skip.clone());
        rig.office.terminals.make_unstartable("optioned");
        let mut agent = rig.agent.clone();

        let outcome = launcher
            .launch(&mut agent, &LaunchKind::NewTask)
            .expect("outcome");

        assert!(outcome.failure.is_some());
        assert_eq!(launcher.hook_options().skip_of(rig.agent.id), Some(skip));
    }

    #[test]
    fn a_start_that_spawned_spends_the_mark() {
        let rig = Rig::new();
        let launcher = rig.office.launcher();
        let HookOptionsDecision::Accepted(check_key) = rig.decide() else {
            panic!("accepted first");
        };
        launcher.hook_options().mark_skip(
            rig.agent.id,
            HookOptionsSkip {
                check_key,
                run: SessionId::generate(),
            },
        );
        let mut agent = rig.agent.clone();

        let outcome = launcher
            .launch(&mut agent, &LaunchKind::NewTask)
            .expect("outcome");

        assert!(outcome.failure.is_none());
        assert_eq!(launcher.hook_options().skip_of(rig.agent.id), None);
    }
}
