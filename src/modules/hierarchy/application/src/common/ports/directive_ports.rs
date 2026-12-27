// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::EntryId;
use kernel::{Actor, AgentId, ScheduleId, Timestamp};

use crate::commands::send_directive::WaitingDirective;

/// Whether the office may type a directive into a target now (0012/FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// The target waits for input, no person is typing there, no office
    /// text waits for the person, and no open question shows.
    Ready,
    /// The target runs, but one of those conditions does not hold yet.
    Busy,
    /// The target's session is no longer running.
    Gone,
}

/// How a directive or a report reaches its receiver (0059/FR-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Receiving {
    /// The receiver runs: the entry is typed as it always was.
    Runs,
    /// Asleep or going to sleep, and its CLI can continue its last session.
    Wakes { going_to_sleep: bool },
    /// Asleep or going to sleep, and its CLI cannot continue (0001/FR-025).
    CannotContinue { reason: String },
    /// Stopped, exited, failed, interrupted, or missing.
    NotRunning,
}

/// What one delivery did (0012/FR-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// The text showed at the input line and the Enter followed.
    Submitted,
    /// The text was typed, but it did not show at the input line, so no
    /// Enter followed.
    Unsubmitted,
    /// The text was typed, but a person pressed Ctrl+C before the Enter, so
    /// none followed (0110/FR-002).
    Interrupted,
}

/// How far the wake of a receiver has come (0059/FR-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WakeStage {
    GoingToSleep,
    Waking,
    Checking,
}

/// Why the head of a target's queue waits, in the order the office checks
/// the conditions (0058/FR-002). The wait that a queue position causes
/// (`being_typed`, `behind`) is not a cause of the target and has no variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitCause {
    /// A wake of the agent runs or waits, or the agent is going to sleep:
    /// nothing is typed, claimed, or drained until the wake ends (0059/D6).
    BeingWoken(WakeStage),
    /// The agent is not in a state that takes input. `status_word` is the word
    /// the agent row shows. `drains` is true when the session is gone, so the
    /// queue is emptied; a starting agent only waits.
    NotRunning { status_word: String, drains: bool },
    /// The agent works on a turn.
    WorkingOnTurn,
    /// A person typed within the typing pause.
    PersonTyped,
    /// The person's typed text waits unsent at the input line.
    UnsentPersonText,
    /// Text that the office typed without Enter waits for the person.
    PendingOfficeText,
    /// A question shows on the screen, or the screen cannot be read.
    QuestionOnScreen,
    /// A permission ask is open.
    PermissionAskOpen,
    /// A compaction runs.
    CompactionRuns,
    /// The target runs, but a bulk resume still checks it, so its kept
    /// entries wait (0063/D5).
    ResumeCheck,
    /// No condition holds: the office may type.
    Ready,
}

impl WaitCause {
    /// The word that the wire carries for this cause.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::BeingWoken(_) => "being_woken",
            Self::NotRunning { .. } => "not_running",
            Self::WorkingOnTurn => "working_on_turn",
            Self::PersonTyped => "person_typed",
            Self::UnsentPersonText => "unsent_person_text",
            Self::PendingOfficeText => "pending_office_text",
            Self::QuestionOnScreen => "question_on_screen",
            Self::PermissionAskOpen => "permission_ask_open",
            Self::CompactionRuns => "compaction_runs",
            Self::ResumeCheck => "resume_check",
            Self::Ready => "ready",
        }
    }

    /// What the delivery loop does with this cause: only a session that is
    /// gone drains the queue.
    #[must_use]
    pub fn readiness(self) -> Readiness {
        match self {
            Self::Ready => Readiness::Ready,
            Self::NotRunning { drains: true, .. } => Readiness::Gone,
            _ => Readiness::Busy,
        }
    }
}

#[cfg(test)]
impl WaitCause {
    /// The cause that a fake target stands for when a test sets a readiness.
    pub(crate) fn standing_for(readiness: Readiness) -> Self {
        match readiness {
            Readiness::Ready => Self::Ready,
            Readiness::Busy => Self::WorkingOnTurn,
            Readiness::Gone => Self::NotRunning {
                status_word: "stopped".to_owned(),
                drains: true,
            },
        }
    }
}

/// Whether a target agent's session can take input right now. A store
/// failure is its own error: a silent "not running" would
/// dress a broken store as a stopped member.
pub trait DirectiveTarget: Send + Sync {
    /// # Errors
    /// The store's own failure when the target cannot be read.
    fn is_running(&self, agent_id: AgentId) -> Result<bool, String>;

    /// Whether the agent is asleep or going to sleep (0018), so a refusal can
    /// say "asleep" instead of "not running". A store failure reads as not
    /// asleep: the plain not-running reason is still true.
    #[must_use]
    fn is_asleep(&self, agent_id: AgentId) -> bool;

    /// Whether the agent no longer exists, so the entries waiting for it can
    /// say so (0063/D5). A store failure reads as not deleted: the caller
    /// then gives the plain not-running reason.
    #[must_use]
    fn is_deleted(&self, _agent_id: AgentId) -> bool {
        false
    }

    /// Whether the agent is archived, so nothing that waits for it or that
    /// it sent is typed (0044/FR-002). A store failure reads as not archived:
    /// the next recheck asks again. A host that keeps no archive answers no.
    #[must_use]
    fn is_archived(&self, _agent_id: AgentId) -> bool {
        false
    }

    /// The agent's name as the office shows it, so a refusal can name the
    /// agent instead of its id. `None` when the id cannot be resolved, for
    /// example when the agent is deleted between the tree snapshot and this
    /// lookup.
    #[must_use]
    fn name_of(&self, agent_id: AgentId) -> Option<String>;

    /// Whether the agent is a temporary agent (0020), so a report it sends
    /// outlives its removal in the queue. A host with no temps answers false.
    #[must_use]
    fn is_temp(&self, _agent_id: AgentId) -> bool {
        false
    }

    /// Whether the target keeps its waiting entries instead of typing or
    /// draining them: its stored status is `interrupted`, or a bulk resume
    /// guards it (the check period of a continue, the fallback start, and the
    /// check period of that start). `Ok(false)` for a missing agent (0063/D4).
    ///
    /// # Errors
    /// The store's own failure; the caller then skips the target in this
    /// round and never drains it.
    fn keeps_entries(&self, _agent_id: AgentId) -> Result<bool, String> {
        Ok(false)
    }

    /// Whether the stored status is `working` or `waiting for input` and
    /// `keeps_entries` is false, so the kept entries of the target may count
    /// again (0063/D5). A host without kept entries answers as `is_running`.
    ///
    /// # Errors
    /// As `is_running`.
    fn runs(&self, agent_id: AgentId) -> Result<bool, String> {
        self.is_running(agent_id)
    }

    /// Whether the kept entries of the target may count again: it runs, or it
    /// is asleep, where a wake or the 10 minutes decide each entry (0059/D6).
    /// A host that wakes nothing answers as `runs`.
    ///
    /// # Errors
    /// As `runs`.
    fn counts_on(&self, agent_id: AgentId) -> Result<bool, String> {
        self.runs(agent_id)
    }

    /// How a directive or a report reaches the agent: typed now, after a wake
    /// that the office starts, or not at all (0059/FR-001). Asked at sending,
    /// in the place of `is_running`.
    ///
    /// # Errors
    /// The store's own failure when the target cannot be read.
    fn receiving(&self, agent_id: AgentId) -> Result<Receiving, String>;

    /// The first condition that keeps the office from typing into the target
    /// now, or `Ready` when none does (0058/FR-002). With `for_task` the head
    /// is a task directive: the startup prompt that the office typed into a
    /// run that had no other typing does not hold it, because the task joins
    /// that prompt (0052 D5, D8).
    ///
    /// # Errors
    /// The store's own failure when the target cannot be read; the caller
    /// then keeps the directive waiting.
    fn wait_cause(&self, agent_id: AgentId, for_task: bool) -> Result<WaitCause, String>;

    /// Whether the office may type into the target now (0012/FR-002).
    ///
    /// # Errors
    /// As `wait_cause`.
    fn readiness(&self, agent_id: AgentId) -> Result<Readiness, String> {
        self.wait_cause(agent_id, false).map(WaitCause::readiness)
    }

    /// As `readiness`, for a task directive at the head of the queue.
    ///
    /// # Errors
    /// As `wait_cause`.
    fn readiness_for_task(&self, agent_id: AgentId) -> Result<Readiness, String> {
        self.wait_cause(agent_id, true).map(WaitCause::readiness)
    }
}

/// Why an entry asks for a wake, and which entry it is (0059/FR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryWakeCause {
    Directive { sender: AgentId, entry: EntryId },
    Report { sender: AgentId, entry: EntryId },
}

/// Wakes a receiver that is asleep or going to sleep. Called after the queue
/// lock is released, once per accepted entry of a `Receiving::Wakes`
/// receiver; the host decides whether a wake starts or joins one that runs.
pub trait ReceiverWakes: Send + Sync {
    fn wake_for(&self, receiver: AgentId, cause: EntryWakeCause);
}

/// What the host's wake book does for one wake. Every call runs inside the
/// queue lock, so the host takes no other lock behind it.
pub trait WakeMarks {
    /// Marks the wake as settling; false means the wake must remove nothing.
    fn settle(&mut self) -> bool;
    /// A person entry waits: the wake becomes the person's.
    fn person_entry(&mut self);
    /// Ends the wake in the book, for a wake that has no entry left.
    fn finish(&mut self);
}

/// Chosen by the kind of wake, not by how it ended (0059/D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleScope {
    /// A wake on directive that the person did not join: a waiting person
    /// entry makes the step remove nothing.
    DirectiveWake,
    /// The person's, an answer's, or a schedule's wake, or a wake on
    /// directive that the person joined: every entry of the wake goes.
    HeldWake,
}

/// Who the start of a wake is recorded for (0059/D7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WakeActor {
    Sender {
        id: AgentId,
        name: String,
        is_report: bool,
    },
    Schedule(ScheduleId),
    Person,
    Office,
}

/// How the sweep before a wake ended (0059/D7 step 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SweepEnd {
    /// Start with this actor; `person_joined` when a person entry waits.
    GoOn {
        actor: WakeActor,
        person_joined: bool,
    },
    /// Settled in the decision step: no entry is left, or a hold covers the
    /// receiver.
    Settled {
        reason: String,
        row_two_actor: WakeActor,
    },
}

/// The input line of a target that the office types into. What a person typed
/// there meanwhile follows, at the latest when this drops (0110/FR-001).
pub trait HeldLine: Send {}

impl HeldLine for () {}

/// Delivers one directive to a target agent's session: the text as one
/// paste, then the Enter only once the text shows at the input line
/// (0012/FR-003).
pub trait DirectiveWriter: Send + Sync {
    /// Looks once more whether the input line of `target` is free. While the
    /// answer lives, what a person types there waits; `None` means the line is
    /// in use (0110/FR-001). A task joins the startup prompt that waits at the
    /// line, so the prompt alone does not hold it.
    fn hold_line(&self, _target: AgentId, _is_for_task: bool) -> Option<Box<dyn HeldLine>> {
        Some(Box::new(()))
    }

    /// # Errors
    /// The host's message when the text could not be written.
    fn deliver(&self, agent_id: AgentId, text: &str) -> Result<Delivery, String>;

    /// Types an answer from the person as one line: its heading, then its
    /// text (0055/FR-004). The host builds the heading, because it knows the
    /// local time that the heading shows. The default types the text alone.
    ///
    /// # Errors
    /// The host's message when the line could not be written.
    fn deliver_answer(&self, answer: &WaitingDirective) -> Result<Delivery, String> {
        self.deliver(answer.target, &answer.text)
    }
}

/// The time the queue measures waits and gaps with: one that a step of the
/// system clock never moves (0012/FR-005, the 10-minute limit).
pub trait DirectiveClock: Send + Sync {
    #[must_use]
    fn steady_now(&self) -> Timestamp;

    /// The wall clock time, which an entry keeps as the time the person
    /// reads when it was accepted (0058/FR-001). No limit counts from it.
    #[must_use]
    fn wall_now(&self) -> Timestamp;
}

/// What the person did to a waiting entry (0058). An edit carries the text
/// before and after it, because the entry that the record is written for
/// holds the new text only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonChange {
    Withdrawn,
    Edited { old: String, new: String },
}

/// What happened to a kept entry that the office, not the person, ended
/// (0063/D11). The failure text is the one of contracts section 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptChange {
    /// The typing of the entry was cut off by the end of the server.
    CutOff,
    /// The entry was withdrawn before its typing, for this reason.
    Withdrawn(String),
    /// The CLI did not take a name command, for this reason (0102/FR-003).
    NameNotGiven(String),
    /// A scheduled entry whose run no longer exists was typed and submitted:
    /// no run settles for it, so this writes the record that the settle of a
    /// submitted run writes (0063/D10).
    Typed,
}

impl KeptChange {
    /// The failure text that the action record shows; a typed entry failed
    /// at nothing, so it has none.
    #[must_use]
    pub fn failure_text(&self) -> Option<String> {
        match self {
            Self::CutOff => Some("cut off: the background server ended during typing".to_owned()),
            Self::Withdrawn(reason) => Some(format!("withdrawn before typing: {reason}")),
            Self::NameNotGiven(reason) => {
                Some(format!("the CLI did not get the new name: {reason}"))
            }
            Self::Typed => None,
        }
    }
}

/// Keeps the directive attempts in the action record (FR-009, FR-011). It is
/// a port so this crate stays independent of the agent module's journal; the
/// bridge journals inside the sender's `ActorScope` and owns any record-write
/// failure.
pub trait DirectiveJournal: Send + Sync {
    /// Records one attempt together with the text as it was sent, refused or
    /// not: the audit must show what was attempted, not only that something
    /// was (FR-011). The bridge stores the full text and its hash as it does
    /// for the 0001 actions, and a refusal keeps the rejected text as sent.
    fn record(&self, sender: AgentId, target: AgentId, text: &str, failure: Option<&str>);

    /// Records the objective of a temporary agent once, in the temp's own
    /// record, with the creator as actor (0020/FR-001).
    fn record_objective(&self, creator: Actor, temp: AgentId);

    /// Records what went wrong with a scheduled directive once, in the
    /// target's record, with the schedule as actor: no record of a sender
    /// exists (0025/FR-012). `failure` is the unsubmitted text or the
    /// withdrawal with its reason. A host that keeps no schedule records
    /// keeps the default, which writes nothing.
    fn record_scheduled(
        &self,
        _schedule: ScheduleId,
        _target: AgentId,
        _text: &str,
        _failure: &str,
    ) {
    }

    /// Records what the person did to a waiting entry, with the person as
    /// actor, at the targets that the kind of the entry names (0058/D7). The
    /// entry has left the queue or changed already; the text is the one the
    /// person saw.
    fn record_by_person(&self, entry: &WaitingDirective, change: PersonChange);

    /// Records what the office did to a kept entry, with the office as actor
    /// at each target that the kind of the entry names; a scheduled entry is
    /// written once at its target with the schedule as actor (0063/D11).
    fn record_kept(&self, entry: &WaitingDirective, change: KeptChange);
}

/// Keeps the objective that a temp agent is stored with in step with the
/// waiting entry that holds it (0058/D8), so a temps view that reads the
/// stored objective shows what the person edited. The bridge owns a failed
/// store write, as the other ports do.
pub trait TempObjectives: Send + Sync {
    fn replace(&self, temp: AgentId, text: &str);
}

/// How the queue settled a scheduled directive that had waited (0025/FR-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduledOutcome {
    Submitted,
    Unsubmitted(String),
    Withdrawn(String),
    /// The entry could not be read at the server start, so it is never typed
    /// (0063/FR-003). The run result is `withdrawn`; no notification of its
    /// own goes out, because the start sends one for all lost entries.
    LostAtStart,
    /// The wake of the receiver ended without a continued session, so the
    /// entry was withdrawn with the wake's reason (0059/FR-004). The run result
    /// is `failed`.
    WakeFailed(String),
    /// The person withdrew the entry from the waiting list (0058/FR-003).
    /// `text` is the text of the entry, and `objective` says it was the
    /// objective of a temp that the run created.
    WithdrawnByPerson {
        text: String,
        objective: bool,
    },
}

/// Tells the schedule module what became of a scheduled directive that
/// waited in a queue, keyed by the run it belongs to. The handler calls it
/// once per entry, after the entry left the queue.
pub trait ScheduledOutcomes: Send + Sync {
    /// Says whether this call stored the run's result. For
    /// `WithdrawnByPerson` it has then written the entry of the person's
    /// action too; on `false` nothing was written and the caller records it
    /// (0058/D7).
    fn settled(&self, run_id: i64, outcome: ScheduledOutcome) -> bool;

    /// Why the directive of a run may no longer be typed, asked before each
    /// delivery: the schedule's maker lost standing while the directive
    /// waited. `None` lets it go on.
    fn refusal(&self, _run_id: i64) -> Option<String> {
        None
    }

    /// Whether the office fixes the text of the run, so that the person can
    /// only withdraw its directive (0101/FR-010).
    fn has_fixed_text(&self, _run_id: i64) -> bool {
        false
    }
}

/// Tells the office that a target received a directive: the text is in its
/// terminal. The office keeps it as the target's task text (0011). The
/// bridge stamps the time and owns any failure, so a failed store never
/// turns a delivered directive into an error.
pub trait DirectiveReceipt: Send + Sync {
    fn received(&self, target: AgentId, text: &str);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefingText {
    pub text: String,
    /// The text without what gives no briefing update when it changes
    /// (0100/FR-009). Two briefings with the same one need no update.
    pub compared_text: String,
    /// The words of the parts cut to keep the briefing within its limit.
    pub cut_parts: Vec<String>,
    /// Each part of `text` as its word and its text.
    pub parts: Vec<(String, String)>,
    /// What is typed of it: the text, or a change note (0106/FR-001). `None`
    /// when the session already holds it.
    pub typed: Option<String>,
    /// `typed` is a change note.
    pub is_note: bool,
}

/// A start that could not pass its briefing as an argument, so its briefing
/// is typed from the queue (0068 FR-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartBriefing {
    /// Why the start could not pass it, which the Briefing section shows.
    pub reason: Option<String>,
    /// What the session holds of what the office told the agent.
    pub holds: StartHolds,
}

/// What the session of an agent holds of what the office told the agent
/// (0106/FR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartHolds {
    Nothing,
    Given,
    Other,
}

/// The store of given briefings could not be read; the failure is already
/// reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnreadableBriefing;

/// The briefing of an agent for its briefing updates (0068/D8). The agent
/// module owns the briefing; the queue only types it.
pub trait BriefingTexts: Send + Sync {
    /// Whether the agent waits for input in a program that takes a typed
    /// briefing; a script or a shell would run the text as commands.
    fn takes_updates(&self, agent_id: AgentId) -> bool;
    /// The briefing the office would give the agent now, and what to type of
    /// it into its session, which holds `holds`; `None` when it cannot be
    /// built.
    fn current(&self, agent_id: AgentId, holds: StartHolds) -> Option<BriefingText>;
    /// Whether the briefing that reached the agent last needs no update to
    /// `briefing`.
    ///
    /// # Errors
    /// `UnreadableBriefing` when the store cannot be read.
    fn is_given(
        &self,
        agent_id: AgentId,
        briefing: &BriefingText,
    ) -> Result<bool, UnreadableBriefing>;
    /// Keeps a typed briefing as the given one and records it: the briefing
    /// of the start `start` when it is one, else a briefing update.
    fn record_given(
        &self,
        agent_id: AgentId,
        briefing: BriefingText,
        start: Option<&StartBriefing>,
    );
    /// Says why the briefing could not be given, until one is given.
    fn record_failure(&self, agent_id: AgentId, reason: String);
}
