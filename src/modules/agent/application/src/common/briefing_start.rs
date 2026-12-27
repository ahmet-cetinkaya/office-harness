// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::Agent;
use agent_domain::services::{
    Briefing, BriefingKind, BriefingPart, BriefingWay, CutPart, Telling, WayChoice,
    briefing_arguments, briefing_kind, choose_way, passes_snapshot_option, snapshot_off_arguments,
    start_setting_names, telling,
};
use kernel::Timestamp;

use crate::common::interfaces::Briefings;
use crate::common::models::{ChangeNote, CliVersion, GivenBriefing, SessionHolds};

/// Why a continued session gets its changed briefing through the queue.
const FIRST_START_ONLY: &str = "The CLI keeps the instructions of its first start";
const EARLIER_TEXT_TYPED: &str = "The session holds an earlier typed text of the office";
/// The first version of `claude` that takes `--system-prompt-snapshot`
/// (0106/FR-003).
pub const CLAUDE_SNAPSHOT_VERSION: CliVersion = CliVersion::new(2, 1, 257);
/// Why a `claude` start leaves out the option that makes a continued session
/// take new instructions.
const SNAPSHOT_VERSION_TOO_OLD: &str = "claude did not answer version 2.1.257 or later, so a continued session keeps the \
     instructions of its first start";
const OWN_SNAPSHOT_OPTION: &str =
    "The agent's command already says what a continued session does with its instructions";
const CODEX_REFUSED: &str = "codex did not accept the start instructions";
const CLAUDE_REFUSED: &str = "claude did not accept the start instructions";
const PI_REFUSED: &str = "pi did not accept the start instructions";
const OPENCODE_REFUSED: &str = "opencode did not accept the start instructions";

/// What a session start does about the briefing (0068 D2, D3), decided
/// before the spawn and carried out after it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BriefingStart {
    /// The arguments that give the briefing at the start.
    pub arguments: Vec<String>,
    /// The text that the start passes in the instructions file of its session,
    /// for a CLI that takes start instructions from a file.
    pub instructions: Option<String>,
    /// The row to keep once the spawn worked: an argument way, or the way
    /// `none` of a program that is not a known CLI.
    pub to_keep: Option<PlannedBriefing>,
    /// The briefing that the start does not pass: the caller puts its text
    /// into the queue after the spawn and keeps the row when the writer
    /// confirms it. Its way is `typed`: the way `typed` itself, and a
    /// continued session of a CLI that keeps the instructions of its first
    /// start.
    pub to_queue: Option<PlannedBriefing>,
    /// What the session holds of the briefing until a queued text reaches it.
    pub holds: SessionHolds,
    /// The briefing could not be built, so the session starts without it and
    /// gets it when a later build works.
    pub is_unbuilt: bool,
    /// How the CLI names the settings that carry the briefing; empty for a
    /// start that passes no start instructions, or passes them in a file.
    pub setting_names: &'static [&'static str],
}

impl BriefingStart {
    /// The start submits the briefing as the first prompt, so the CLI writes
    /// its session at the spawn.
    #[must_use]
    pub fn passes_first_prompt(&self) -> bool {
        !self.arguments.is_empty()
            && self
                .to_keep
                .as_ref()
                .is_some_and(|kept| kept.way == BriefingWay::FirstPrompt)
    }
}

/// A given briefing before its time is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedBriefing {
    pub text: String,
    pub compared_text: String,
    pub way: BriefingWay,
    pub reason: Option<String>,
    pub cut_parts: Vec<CutPart>,
    pub parts: Vec<BriefingPart>,
    /// The change note that this start passes in place of the text
    /// (0106/FR-001).
    pub note: Option<String>,
    /// The note of an earlier run of the session, which the row keeps.
    pub earlier_note: Option<ChangeNote>,
    /// For a queued briefing: what the session holds when it is typed.
    pub holds: SessionHolds,
    /// The session already holds a typed text of the office.
    pub has_typed_text: bool,
}

/// What the start knows about the program and the session.
pub struct StartFacts<'a> {
    pub agent: &'a Agent,
    pub program: &'a str,
    /// The fixed arguments and the flags of the additions, which the
    /// briefing may not contradict.
    pub user_arguments: &'a [String],
    pub is_batch_script: bool,
    /// The CLI ended an earlier start of the agent because of its start
    /// instructions.
    pub are_start_instructions_refused: bool,
    /// Why the CLI cannot take start instructions at this start.
    pub adapter_refusal: Option<&'static str>,
    /// The version of `claude` takes the option that makes a continued
    /// session take new start instructions.
    pub takes_snapshot_option: bool,
    /// The session that the start continues, when it continues one.
    pub continued: Option<ContinuedSession>,
}

/// What a continued session needs to be compared with the given briefing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContinuedSession {
    pub started_at: Timestamp,
    /// The agent has started no session after it. An older session, such as
    /// a task session that is reopened or a session the person picked, may
    /// have been briefed with a text that is not the given one.
    pub is_latest: bool,
}

/// Plans the briefing of one start. A program that is not a known CLI gets
/// the way `none` and its reason. A build that fails starts the session
/// without a briefing and keeps the reason for the Briefing section.
pub fn plan_briefing(briefings: &dyn Briefings, facts: &StartFacts<'_>) -> BriefingStart {
    let kind = briefing_kind(facts.program);
    let choice = choose_accepted_way(kind, facts);
    let Some(kind) = kind else {
        return BriefingStart {
            to_keep: Some(PlannedBriefing {
                text: String::new(),
                compared_text: String::new(),
                way: choice.way,
                reason: choice.reason.map(str::to_owned),
                cut_parts: Vec::new(),
                parts: Vec::new(),
                note: None,
                earlier_note: None,
                holds: SessionHolds::Nothing,
                has_typed_text: false,
            }),
            ..BriefingStart::default()
        };
    };
    match current_and_given(briefings, facts) {
        Ok((current, given)) => plan_way(kind, facts, choice, current, given.as_ref()),
        Err(reason) => {
            briefings.record_failure(facts.agent.id, reason);
            BriefingStart {
                holds: holds_without_instructions(
                    kind,
                    facts.continued,
                    given_before(briefings, facts).as_ref(),
                ),
                is_unbuilt: true,
                ..BriefingStart::default()
            }
        }
    }
}

/// The way of `choose_way`, or the queue when the CLI refused the start
/// instructions of an earlier start.
fn choose_accepted_way(kind: Option<BriefingKind>, facts: &StartFacts<'_>) -> WayChoice {
    let choice = choose_way(
        kind,
        facts.user_arguments,
        facts.is_batch_script,
        // The refusal of the CLI itself is the reason that counts.
        facts
            .adapter_refusal
            .filter(|_| !facts.are_start_instructions_refused),
    );
    if choice.way != BriefingWay::StartInstructions {
        return choice;
    }
    let refused = facts.are_start_instructions_refused.then_some(match kind {
        Some(BriefingKind::Claude) => CLAUDE_REFUSED,
        Some(BriefingKind::Pi) => PI_REFUSED,
        Some(BriefingKind::Opencode) => OPENCODE_REFUSED,
        _ => CODEX_REFUSED,
    });
    refused.map_or(choice, |reason| WayChoice {
        way: BriefingWay::Typed,
        reason: Some(reason),
    })
}

/// The current briefing and, for a continued session, the given one.
fn current_and_given(
    briefings: &dyn Briefings,
    facts: &StartFacts<'_>,
) -> Result<(Briefing, Option<GivenBriefing>), String> {
    let current = briefings
        .current(facts.agent.id)
        .map_err(|error| error.to_string())?;
    Ok((current, given_before(briefings, facts)))
}

/// The given briefing, for a continued session. A row that cannot be read
/// counts as not given, so the next start writes a fresh one.
fn given_before(briefings: &dyn Briefings, facts: &StartFacts<'_>) -> Option<GivenBriefing> {
    facts
        .continued
        .and_then(|_| briefings.given(facts.agent.id).ok().flatten())
}

/// What the session that the start continues holds. The given row is its own
/// when it is the latest session of the agent and the row was told at or after
/// its start; any other session may hold a text that the office does not know.
fn session_holds(
    continued: Option<ContinuedSession>,
    given: Option<&GivenBriefing>,
) -> SessionHolds {
    let (Some(continued), Some(given)) = (continued, given) else {
        return SessionHolds::Nothing;
    };
    if given.way == BriefingWay::None {
        SessionHolds::Nothing
    } else if continued.is_latest && given.last_told_at() >= continued.started_at {
        SessionHolds::Given
    } else {
        SessionHolds::Other
    }
}

/// As [`session_holds`], for a start that passes no start instructions. `pi`
/// and `opencode` store none of them in their session, so what an earlier run
/// passed is gone.
fn holds_without_instructions(
    kind: BriefingKind,
    continued: Option<ContinuedSession>,
    given: Option<&GivenBriefing>,
) -> SessionHolds {
    let holds = session_holds(continued, given);
    let is_lost = matches!(kind, BriefingKind::Pi | BriefingKind::Opencode)
        && holds == SessionHolds::Given
        && given.is_some_and(|given| given.way == BriefingWay::StartInstructions);
    match (is_lost, holds_typed_text(continued, given)) {
        (false, _) => holds,
        (true, true) => SessionHolds::Other,
        (true, false) => SessionHolds::Nothing,
    }
}

/// Whether the session that the start continues got a text of the office by
/// typing. Only the row of the agent's latest session tells.
fn holds_typed_text(continued: Option<ContinuedSession>, given: Option<&GivenBriefing>) -> bool {
    continued.is_some_and(|continued| continued.is_latest)
        && given.is_some_and(|given| given.has_typed_text)
}

/// Why the session that the start continues keeps an earlier text, although
/// the start passes the current one; `None` when it takes the current one.
fn reason_to_keep_earlier_text(kind: BriefingKind, facts: &StartFacts<'_>) -> Option<&'static str> {
    match kind {
        BriefingKind::Pi | BriefingKind::Opencode => None,
        BriefingKind::Claude if passes_snapshot_option(facts.user_arguments) => {
            Some(OWN_SNAPSHOT_OPTION)
        }
        BriefingKind::Claude if facts.takes_snapshot_option => None,
        BriefingKind::Claude => Some(SNAPSHOT_VERSION_TOO_OLD),
        _ => Some(FIRST_START_ONLY),
    }
}

fn plan_way(
    kind: BriefingKind,
    facts: &StartFacts<'_>,
    choice: WayChoice,
    current: Briefing,
    given: Option<&GivenBriefing>,
) -> BriefingStart {
    let holds = if choice.way == BriefingWay::StartInstructions {
        session_holds(facts.continued, given)
    } else {
        holds_without_instructions(kind, facts.continued, given)
    };
    let told = telling(&current, holds.holding(given));
    let is_given = told == Telling::Nothing;
    // A continued session that the briefing already reached needs nothing
    // new, and a program with no way gets no text.
    let is_nothing_new = is_given && choice.way != BriefingWay::StartInstructions;
    if is_nothing_new || choice.way == BriefingWay::None {
        return BriefingStart {
            holds,
            ..BriefingStart::default()
        };
    }
    let (passed, note) = match told {
        Telling::Note(note) => (note.clone(), Some(note)),
        Telling::Whole(whole) => (whole, None),
        Telling::Nothing => (current.text.clone(), None),
    };
    let planned = PlannedBriefing {
        text: current.text,
        compared_text: current.compared_text,
        way: choice.way,
        reason: choice.reason.map(str::to_owned),
        cut_parts: current.cut_parts,
        parts: current.parts,
        note,
        earlier_note: given
            .filter(|_| is_given)
            .and_then(|given| given.note.clone()),
        holds,
        has_typed_text: holds_typed_text(facts.continued, given),
    };
    match choice.way {
        BriefingWay::StartInstructions => start_instructions(kind, facts, planned, is_given),
        BriefingWay::FirstPrompt => argument_start(kind, planned, Some(&passed)),
        BriefingWay::Typed | BriefingWay::None => BriefingStart {
            holds,
            to_queue: Some(planned),
            ..BriefingStart::default()
        },
    }
}

/// Passes the briefing at every start, which costs no turn. A continued
/// session also gets a changed briefing through the queue when it keeps the
/// instructions of its first start (0068, Deviation 1), or when a text typed
/// before would contradict the new ones (0106/FR-001). The queued briefing
/// keeps no row at the spawn: the row follows when the writer confirms it.
fn start_instructions(
    kind: BriefingKind,
    facts: &StartFacts<'_>,
    planned: PlannedBriefing,
    is_given: bool,
) -> BriefingStart {
    let kept_reason = reason_to_keep_earlier_text(kind, facts);
    let stale = kept_reason.or(planned.has_typed_text.then_some(EARLIER_TEXT_TYPED));
    let to_queue = stale
        .filter(|_| facts.continued.is_some() && !is_given)
        .map(|reason| PlannedBriefing {
            way: BriefingWay::Typed,
            reason: Some(reason.to_owned()),
            ..planned.clone()
        });
    let planned = PlannedBriefing {
        note: None,
        reason: kept_reason
            .filter(|_| kind == BriefingKind::Claude)
            .map(str::to_owned),
        ..planned
    };
    let mut start = argument_start(kind, planned, None);
    if kind == BriefingKind::Claude && kept_reason.is_none() {
        start.arguments.extend(snapshot_off_arguments());
    }
    if kind == BriefingKind::Opencode {
        start.instructions = start.to_keep.as_ref().map(|kept| kept.text.clone());
    }
    start.setting_names = start_setting_names(kind);
    if let Some(queued) = &to_queue {
        start.to_keep = None;
        start.holds = queued.holds;
    }
    BriefingStart { to_queue, ..start }
}

/// `passed` is the text of the argument when it is not the whole briefing.
fn argument_start(
    kind: BriefingKind,
    planned: PlannedBriefing,
    passed: Option<&str>,
) -> BriefingStart {
    let text = passed.unwrap_or(&planned.text);
    BriefingStart {
        arguments: briefing_arguments(kind, planned.way, text),
        to_keep: Some(planned),
        holds: SessionHolds::Given,
        ..BriefingStart::default()
    }
}

#[cfg(test)]
#[path = "briefing_start.tests.rs"]
mod tests;
