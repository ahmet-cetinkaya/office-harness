// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::Agent;
use agent_domain::services::{
    Briefing, BriefingKind, BriefingPart, BriefingWay, CODEX_INSTRUCTIONS_KEY, CutPart, Telling,
    WayChoice, briefing_arguments, briefing_kind, choose_way, telling,
};
use kernel::Timestamp;

use crate::common::interfaces::Briefings;
use crate::common::models::{ChangeNote, GivenBriefing, SessionHolds};

/// Why a continued `claude` or `codex` session gets its briefing through the queue.
const FIRST_START_ONLY: &str = "The CLI keeps the instructions of its first start";
const START_INSTRUCTIONS_REFUSED: &str = "codex did not accept the start instructions";

/// What a session start does about the briefing (0068 D2, D3), decided
/// before the spawn and carried out after it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BriefingStart {
    /// The arguments that give the briefing at the start.
    pub arguments: Vec<String>,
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
}

impl BriefingStart {
    /// The start passes the briefing as the start instructions of `codex`.
    /// The argument tells, because a changed briefing of a continued session
    /// keeps no row.
    #[must_use]
    pub fn passes_codex_instructions(&self) -> bool {
        self.arguments
            .iter()
            .any(|argument| argument.starts_with(CODEX_INSTRUCTIONS_KEY))
    }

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
                way: choice.way,
                reason: choice.reason.map(str::to_owned),
                cut_parts: Vec::new(),
                parts: Vec::new(),
                note: None,
                earlier_note: None,
                holds: SessionHolds::Nothing,
            }),
            ..BriefingStart::default()
        };
    };
    match current_and_given(briefings, facts) {
        Ok((current, given)) => plan_way(kind, facts, choice, current, given.as_ref()),
        Err(reason) => {
            briefings.record_failure(facts.agent.id, reason);
            BriefingStart {
                holds: session_holds(facts.continued, given_before(briefings, facts).as_ref()),
                is_unbuilt: true,
                ..BriefingStart::default()
            }
        }
    }
}

/// The way of `choose_way`, or the queue when the CLI refused the start
/// instructions.
fn choose_accepted_way(kind: Option<BriefingKind>, facts: &StartFacts<'_>) -> WayChoice {
    let choice = choose_way(kind, facts.user_arguments, facts.is_batch_script);
    if facts.are_start_instructions_refused && choice.way == BriefingWay::StartInstructions {
        return WayChoice {
            way: BriefingWay::Typed,
            reason: Some(START_INSTRUCTIONS_REFUSED),
        };
    }
    choice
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

fn plan_way(
    kind: BriefingKind,
    facts: &StartFacts<'_>,
    choice: WayChoice,
    current: Briefing,
    given: Option<&GivenBriefing>,
) -> BriefingStart {
    let is_continue = facts.continued.is_some();
    let holds = session_holds(facts.continued, given);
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
        way: choice.way,
        reason: choice.reason.map(str::to_owned),
        cut_parts: current.cut_parts,
        parts: current.parts,
        note,
        earlier_note: given
            .filter(|_| is_given)
            .and_then(|given| given.note.clone()),
        holds,
    };
    match choice.way {
        BriefingWay::StartInstructions if is_continue => {
            continued_start_instructions(kind, planned, is_given)
        }
        BriefingWay::StartInstructions => argument_start(kind, planned, None),
        BriefingWay::FirstPrompt => argument_start(kind, planned, Some(&passed)),
        BriefingWay::Typed | BriefingWay::None => BriefingStart {
            holds,
            to_queue: Some(planned),
            ..BriefingStart::default()
        },
    }
}

/// A resumed `claude` or `codex` session keeps the instructions of its first
/// start (0068, Deviation 1), so it gets the option again, which costs no turn, and a
/// changed briefing also goes through the queue. The queued briefing keeps
/// no row at the spawn: the row follows when the writer confirms it.
fn continued_start_instructions(
    kind: BriefingKind,
    planned: PlannedBriefing,
    is_given: bool,
) -> BriefingStart {
    if is_given {
        return argument_start(kind, planned, None);
    }
    let queued = PlannedBriefing {
        way: BriefingWay::Typed,
        reason: Some(FIRST_START_ONLY.to_owned()),
        ..planned.clone()
    };
    BriefingStart {
        to_keep: None,
        holds: queued.holds,
        to_queue: Some(queued),
        ..argument_start(kind, planned, None)
    }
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
