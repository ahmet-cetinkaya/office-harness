// SPDX-License-Identifier: AGPL-3.0-or-later

//! The gate of the status options of a CLI that takes them on its command
//! line (0057 D4): the rules of the setting and the system, the one-time
//! mark of an agent, and one check within five seconds that the installed
//! version is in the range whose trust recipe was checked and that the CLI
//! loads the options. The check can run before the start takes its turn in
//! the status order, and the answer then waits in a thread scope for that
//! start.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use agent_domain::entities::Agent;
use agent_domain::value_objects::{OfficeAdditions, SessionId};
use kernel::AgentId;

use crate::common::cli_version_probe::{CliVersionProbe, ProbedVersion, VERSION_CHECK_TIMEOUT};
use crate::common::command_line::split_command;
use crate::common::continuation::adapter_of;
use crate::common::errors::ApplicationError;
use crate::common::errors::PortError;
use crate::common::interfaces::{CliAdapters, FailureReporter, SettingsStore, StatusCommandRunner};
use crate::common::models::{CliVersion, StatusHookStyle, StatusRun, StatusRunResult};
use crate::common::sign_in_checker::environment_pairs;

/// The oldest release whose status options were checked.
const OLDEST_CHECKED_VERSION: CliVersion = CliVersion::new(0, 166, 0);

/// The newest release whose status options were checked. A newer release
/// runs without them until an office release raises this constant, after
/// the check of the bump procedure passed on it.
pub const CHECKED_UP_TO: CliVersion = CliVersion::new(0, 177, 4);

/// How long the whole check may run: the version question and the question
/// whether the CLI loads the options.
pub const OPTIONS_CHECK_TIMEOUT: Duration = Duration::from_secs(5);

/// A run with the status options that `codex` ends with an error inside this
/// time did not accept them (0057 D11); a run without them that lives this
/// long shows that the options were the cause.
pub const OPTIONS_RETRY_WINDOW: Duration = Duration::from_secs(5);

const _: () = assert!(
    VERSION_CHECK_TIMEOUT.as_millis() <= OPTIONS_CHECK_TIMEOUT.as_millis(),
    "the version question must fit in the time of the whole check"
);

/// How long a program that did not answer the version question in time is
/// not asked again, so a hanging program delays one start, not every start.
const SLOW_PROGRAM_PAUSE: Duration = Duration::from_secs(60);

const CLI_NAME: &str = "codex";
const FEATURES_LIST_ARGUMENTS: [&str; 2] = ["features", "list"];
const CONFIG_OPTION: &str = "-c";

pub const HOOK_STATUS_OFF_REASON: &str = "hook status is off";
pub const SETTINGS_UNREADABLE_REASON: &str = "the office settings could not be read";
const NO_VERSION_REASON: &str = "codex gave no version, so it runs without status hooks";
const OPTIONS_NOT_ACCEPTED_REASON: &str = "codex did not accept the status options";
pub(crate) const OPTIONS_UNSAFE_REASON: &str =
    "the status options cannot be passed to this command safely";

fn older_reason(release: &CheckedRelease) -> String {
    format!(
        "{CLI_NAME} {release} is older than {OLDEST_CHECKED_VERSION}, so it runs without status \
         hooks"
    )
}

fn newer_reason(release: &CheckedRelease) -> String {
    format!(
        "{CLI_NAME} {release} is newer than the versions the office has checked, so it runs \
         without status hooks"
    )
}

fn timed_out_reason() -> String {
    format!(
        "{CLI_NAME} did not answer the status check within {} seconds",
        OPTIONS_CHECK_TIMEOUT.as_secs()
    )
}

/// What the host offers a start as status options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusOptionsOffer {
    /// The value of the option, the same for every start on this system.
    Value(String),
    /// This system cannot take the option; the text is the status reason.
    Unavailable(String),
}

/// An installed release, with the pre-release suffix as the CLI printed it.
/// A pre-release counts as just below its release.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CheckedRelease {
    version: CliVersion,
    pre_release_suffix: Option<String>,
}

impl CheckedRelease {
    #[must_use]
    pub fn new(version: CliVersion, pre_release_suffix: Option<String>) -> Self {
        Self {
            version,
            pre_release_suffix,
        }
    }

    fn rank(&self) -> (CliVersion, bool) {
        (self.version, self.pre_release_suffix.is_none())
    }
}

impl std::fmt::Display for CheckedRelease {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let suffix = self.pre_release_suffix.as_deref().unwrap_or_default();
        write!(formatter, "{}{suffix}", self.version)
    }
}

/// What a verdict is kept under: the program as the agent's command writes
/// it and the release that the version question found. The resolved path
/// stays in the host.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HookCheckKey {
    pub program: String,
    pub release: CheckedRelease,
}

/// What the gate decided for one start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookOptionsDecision {
    /// The start gets the options; the key names what was checked.
    Accepted(HookCheckKey),
    /// The start runs without them; the text is the status reason.
    Refused(String),
}

/// The agent's next start runs without the options (0057 D11 part 4): the
/// run named here ended early with them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookOptionsSkip {
    pub check_key: HookCheckKey,
    pub run: SessionId,
}

/// A start that spent a mark: the session it began and the moment it did.
struct ClaimedSkip {
    skip: HookOptionsSkip,
    session: SessionId,
    at: Instant,
}

/// Why a rule keeps the options off a start. `unreadable_setting` is the
/// error to report when the setting could not be read.
struct RuleRefusal {
    reason: String,
    unreadable_setting: Option<PortError>,
}

impl RuleRefusal {
    fn of(reason: &str) -> Self {
        Self {
            reason: reason.to_owned(),
            unreadable_setting: None,
        }
    }
}

/// A kept answer: accepted, or the reason why not.
type Verdict = Result<(), String>;

#[derive(Default)]
struct GateState {
    verdicts: HashMap<HookCheckKey, Verdict>,
    paused_until: HashMap<String, Instant>,
    skips: HashMap<AgentId, HookOptionsSkip>,
    /// The start without the options that spent each agent's mark, until
    /// its run ends.
    claimed: HashMap<AgentId, ClaimedSkip>,
    /// The key of each agent's latest start that got the options.
    accepted: HashMap<AgentId, HookCheckKey>,
}

struct Checked {
    agent_id: AgentId,
    program: String,
    decision: HookOptionsDecision,
}

thread_local! {
    static CHECKED: RefCell<Option<Checked>> = const { RefCell::new(None) };
}

/// Keeps one options check's answer until it drops at the end of the
/// request, so a later request on the same pooled thread never finds it.
#[must_use = "the answer is gone when the scope drops"]
pub struct HookOptionsScope {
    _private: (),
}

impl HookOptionsScope {
    fn enter(agent_id: AgentId, program: String, decision: HookOptionsDecision) -> Self {
        CHECKED.with(|checked| {
            *checked.borrow_mut() = Some(Checked {
                agent_id,
                program,
                decision,
            });
        });
        Self { _private: () }
    }

    fn kept(agent_id: AgentId, program: &str) -> Option<HookOptionsDecision> {
        CHECKED.with(|checked| {
            let checked = checked.borrow();
            let kept = checked.as_ref()?;
            (kept.agent_id == agent_id && kept.program == program).then(|| kept.decision.clone())
        })
    }
}

impl Drop for HookOptionsScope {
    fn drop(&mut self) {
        CHECKED.with(|checked| *checked.borrow_mut() = None);
    }
}

type Now = Arc<dyn Fn() -> Instant + Send + Sync>;

/// Decides, for a start of a CLI with run options, whether it gets them.
/// Clones share one record of verdicts, pauses, and marks.
#[derive(Clone)]
pub struct HookOptionsGate {
    adapters: Arc<dyn CliAdapters>,
    settings: Arc<dyn SettingsStore>,
    offer: StatusOptionsOffer,
    failures: Arc<dyn FailureReporter>,
    probe: CliVersionProbe,
    runner: Arc<dyn StatusCommandRunner>,
    now: Now,
    /// The newest release whose options were checked; a test moves it.
    checked_up_to: CliVersion,
    state: Arc<Mutex<GateState>>,
}

impl HookOptionsGate {
    #[must_use]
    pub fn new(
        adapters: Arc<dyn CliAdapters>,
        settings: Arc<dyn SettingsStore>,
        failures: Arc<dyn FailureReporter>,
        runner: Arc<dyn StatusCommandRunner>,
        offer: StatusOptionsOffer,
    ) -> Self {
        Self {
            adapters,
            settings,
            offer,
            failures,
            checked_up_to: CHECKED_UP_TO,
            probe: CliVersionProbe::new(Arc::clone(&runner)),
            runner,
            now: Arc::new(Instant::now),
            state: Arc::default(),
        }
    }

    /// The same gate over a clock that a test moves.
    #[cfg(test)]
    pub(crate) fn with_clock(mut self, now: Now) -> Self {
        self.now = now;
        self
    }

    /// The same gate with another newest checked release.
    #[cfg(test)]
    pub(crate) fn with_checked_up_to(mut self, checked_up_to: CliVersion) -> Self {
        self.checked_up_to = checked_up_to;
        self
    }

    /// The decision for a start that takes its turn now: the rules, then
    /// the answer that a check before the turn left for this agent and
    /// program, else a check run here. `program` is the program as the
    /// agent's command writes it.
    #[must_use]
    pub fn decision_for_start(
        &self,
        agent_id: AgentId,
        program: &str,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> HookOptionsDecision {
        let value = match self.value_after_rules(agent_id) {
            Ok(value) => value,
            Err(refusal) => {
                if let Some(error) = &refusal.unreadable_setting {
                    self.failures.report(error);
                }
                return HookOptionsDecision::Refused(refusal.reason);
            }
        };
        let decision = HookOptionsScope::kept(agent_id, program)
            .unwrap_or_else(|| self.check(value, program, folder, additions));
        if let HookOptionsDecision::Accepted(key) = &decision {
            self.state().accepted.insert(agent_id, key.clone());
        }
        decision
    }

    /// What the agent's latest start with the options was checked under.
    #[must_use]
    pub fn accepted_key_of(&self, agent_id: AgentId) -> Option<HookCheckKey> {
        self.state().accepted.get(&agent_id).cloned()
    }

    /// Runs the check before the start takes its turn, and keeps the answer
    /// for it on this thread. `None` when the start gets no check: the
    /// agent's adapter takes no run options, its command or flags set their
    /// own, or a rule already decides.
    #[must_use]
    pub fn check_ahead(
        &self,
        agent: &Agent,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> Option<HookOptionsScope> {
        let program = self.program_with_run_options(agent, additions).ok()??;
        let value = self.value_after_rules(agent.id).ok()?;
        let decision = self.check(value, &program, folder, additions);
        Some(HookOptionsScope::enter(agent.id, program, decision))
    }

    /// The agent's next start runs without the options, with no check.
    pub fn mark_skip(&self, agent_id: AgentId, skip: HookOptionsSkip) {
        self.state().skips.insert(agent_id, skip);
    }

    /// The mark of the agent, if it has one.
    #[must_use]
    pub fn skip_of(&self, agent_id: AgentId) -> Option<HookOptionsSkip> {
        self.state().skips.get(&agent_id).cloned()
    }

    /// Clears the mark of the agent, and what its spent mark left.
    pub fn clear_skip(&self, agent_id: AgentId) {
        let mut state = self.state();
        state.skips.remove(&agent_id);
        state.claimed.remove(&agent_id);
    }

    /// Spends the mark of the agent for the start of `session`, which runs
    /// without the options. The mark is remembered until that run ends, so
    /// [`Self::settle_claimed_skip`] can tell whether the run lived on.
    ///
    /// A run that this start replaces never reports its own end here, so its
    /// claim is settled now, as if it ended at this moment.
    pub fn claim_skip(&self, agent_id: AgentId, session: SessionId) {
        let at = (self.now)();
        let mut state = self.state();
        if let Some(replaced) = state.claimed.remove(&agent_id) {
            Self::keep_if_lived_on(&mut state, replaced, at, OPTIONS_RETRY_WINDOW);
        }
        if let Some(skip) = state.skips.remove(&agent_id) {
            state
                .claimed
                .insert(agent_id, ClaimedSkip { skip, session, at });
        }
    }

    /// The end, at `ended_at`, of the run of `session`. A run without the
    /// options that spent a mark and lived for `window` or more shows that
    /// the options were the cause, so "not accepted" is kept for the release
    /// that the mark names. Any other run changes nothing.
    pub fn settle_claimed_skip(
        &self,
        agent_id: AgentId,
        session: SessionId,
        ended_at: Instant,
        window: Duration,
    ) {
        let mut state = self.state();
        if state
            .claimed
            .get(&agent_id)
            .is_none_or(|claimed| claimed.session != session)
        {
            return;
        }
        let Some(claimed) = state.claimed.remove(&agent_id) else {
            return;
        };
        Self::keep_if_lived_on(&mut state, claimed, ended_at, window);
    }

    fn keep_if_lived_on(
        state: &mut GateState,
        claimed: ClaimedSkip,
        ended_at: Instant,
        window: Duration,
    ) {
        if ended_at.saturating_duration_since(claimed.at) >= window {
            state.verdicts.insert(
                claimed.skip.check_key,
                Err(OPTIONS_NOT_ACCEPTED_REASON.to_owned()),
            );
        }
    }

    /// Keeps "not accepted" for `key` in place of the verdict it had, after
    /// a start without the options lived on.
    pub fn keep_rejection(&self, key: &HookCheckKey) {
        self.state()
            .verdicts
            .insert(key.clone(), Err(OPTIONS_NOT_ACCEPTED_REASON.to_owned()));
    }

    /// The program of the agent's command when its adapter takes run options
    /// and nothing in the command or the flags keeps them off.
    fn program_with_run_options(
        &self,
        agent: &Agent,
        additions: &OfficeAdditions,
    ) -> Result<Option<String>, ApplicationError> {
        let adapter = adapter_of(&*self.adapters, &agent.command)?;
        if adapter.status_hook_style() != StatusHookStyle::RunOptions {
            return Ok(None);
        }
        let (program, fixed_arguments) = split_command(&agent.command)?;
        let is_refused = adapter
            .status_options_refusal(&fixed_arguments, additions.flags())
            .is_some();
        Ok((!is_refused).then_some(program))
    }

    /// The value of the option when no rule keeps it off, else the reason:
    /// the setting, the system, and the mark of the agent, in that order.
    fn value_after_rules(&self, agent_id: AgentId) -> Result<&str, RuleRefusal> {
        match self.settings.load() {
            Ok(settings) if !settings.hook_status => {
                return Err(RuleRefusal::of(HOOK_STATUS_OFF_REASON));
            }
            Ok(_) => {}
            Err(error) => {
                return Err(RuleRefusal {
                    reason: SETTINGS_UNREADABLE_REASON.to_owned(),
                    unreadable_setting: Some(error),
                });
            }
        }
        let value = match &self.offer {
            StatusOptionsOffer::Value(value) => value,
            StatusOptionsOffer::Unavailable(reason) => return Err(RuleRefusal::of(reason)),
        };
        if self.state().skips.contains_key(&agent_id) {
            return Err(RuleRefusal::of(OPTIONS_NOT_ACCEPTED_REASON));
        }
        Ok(value)
    }

    /// The check: the version question, then the question whether the CLI
    /// loads the options, all within [`OPTIONS_CHECK_TIMEOUT`].
    fn check(
        &self,
        value: &str,
        program: &str,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> HookOptionsDecision {
        let started = (self.now)();
        if self.is_paused(program, started) {
            return HookOptionsDecision::Refused(timed_out_reason());
        }
        let release = match self.probe.version(program, folder, additions) {
            ProbedVersion::Found(version) => CheckedRelease {
                version,
                pre_release_suffix: None,
            },
            ProbedVersion::FoundPreRelease(version, suffix) => CheckedRelease {
                version,
                pre_release_suffix: Some(suffix),
            },
            ProbedVersion::NoVersion(_) => {
                return HookOptionsDecision::Refused(NO_VERSION_REASON.to_owned());
            }
            ProbedVersion::TimedOut => {
                // From the end of the question, so the pause is a whole minute.
                let pause_ends = (self.now)() + SLOW_PROGRAM_PAUSE;
                self.state()
                    .paused_until
                    .insert(program.to_owned(), pause_ends);
                return HookOptionsDecision::Refused(timed_out_reason());
            }
        };
        let oldest = (OLDEST_CHECKED_VERSION, true);
        let newest = (self.checked_up_to, true);
        if release.rank() < oldest {
            return HookOptionsDecision::Refused(older_reason(&release));
        }
        if release.rank() > newest {
            return HookOptionsDecision::Refused(newer_reason(&release));
        }
        let key = HookCheckKey {
            program: program.to_owned(),
            release,
        };
        let kept = self.state().verdicts.get(&key).cloned();
        let verdict = kept.unwrap_or_else(|| {
            let remaining = OPTIONS_CHECK_TIMEOUT.saturating_sub((self.now)() - started);
            self.ask_to_load(&key, value, folder, additions, remaining)
        });
        match verdict {
            Ok(()) => HookOptionsDecision::Accepted(key),
            Err(reason) => HookOptionsDecision::Refused(reason),
        }
    }

    fn is_paused(&self, program: &str, now: Instant) -> bool {
        let mut state = self.state();
        match state.paused_until.get(program) {
            Some(&until) if now < until => true,
            Some(_) => {
                state.paused_until.remove(program);
                false
            }
            None => false,
        }
    }

    /// Asks the CLI to list its features with the options, which it does
    /// only when it loads them. A verdict is kept for the key when the
    /// options passed, the question timed out, or the options failed where
    /// the same question without them passes. A start that could not spawn,
    /// an unsafe batch start, a failure of the agent's own setup, and no
    /// time left are refused for this start only.
    fn ask_to_load(
        &self,
        key: &HookCheckKey,
        value: &str,
        folder: &Path,
        additions: &OfficeAdditions,
        timeout: Duration,
    ) -> Verdict {
        if timeout.is_zero() {
            return Err(timed_out_reason());
        }
        let asked = (self.now)();
        let verdict = match self.run_features_list(
            key,
            &[CONFIG_OPTION, value],
            folder,
            additions,
            timeout,
        ) {
            StatusRunResult::Ended {
                exit_code: Some(0), ..
            } => Ok(()),
            StatusRunResult::TimedOut => Err(timed_out_reason()),
            StatusRunResult::UnsafeBatch => return Err(OPTIONS_UNSAFE_REASON.to_owned()),
            StatusRunResult::Ended { .. } => {
                let remaining = timeout.saturating_sub((self.now)() - asked);
                if !self.lists_features_plain(key, folder, additions, remaining) {
                    // The agent's own folder or environment may be the cause,
                    // and the key is shared by every agent of the program, so
                    // only this start is refused.
                    return Err(OPTIONS_NOT_ACCEPTED_REASON.to_owned());
                }
                // The plain question passes, so the options are the cause and
                // the verdict is kept for the release.
                Err(OPTIONS_NOT_ACCEPTED_REASON.to_owned())
            }
            StatusRunResult::CouldNotRun(_) | StatusRunResult::Skipped => {
                // A spawn that failed says nothing about the options.
                return Err(OPTIONS_NOT_ACCEPTED_REASON.to_owned());
            }
        };
        // Two checks of one key may overlap: the first answer stays.
        self.state()
            .verdicts
            .entry(key.clone())
            .or_insert(verdict)
            .clone()
    }

    /// Whether the same question without the options passes, which shows
    /// that a refusal with them comes from the options and not from the
    /// agent's setup.
    fn lists_features_plain(
        &self,
        key: &HookCheckKey,
        folder: &Path,
        additions: &OfficeAdditions,
        timeout: Duration,
    ) -> bool {
        !timeout.is_zero()
            && matches!(
                self.run_features_list(key, &[], folder, additions, timeout),
                StatusRunResult::Ended {
                    exit_code: Some(0),
                    ..
                }
            )
    }

    fn run_features_list(
        &self,
        key: &HookCheckKey,
        options: &[&str],
        folder: &Path,
        additions: &OfficeAdditions,
        timeout: Duration,
    ) -> StatusRunResult {
        self.runner.run(&StatusRun {
            program: key.program.clone(),
            arguments: FEATURES_LIST_ARGUMENTS
                .iter()
                .chain(options)
                .copied()
                .map(str::to_owned)
                .collect(),
            working_folder: folder.to_path_buf(),
            environment_additions: environment_pairs(additions),
            key_variables: &[],
            timeout,
        })
    }

    fn state(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "hook_options_gate.tests.rs"]
mod tests;
