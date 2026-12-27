// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use agent_domain::services::PartName;
use kernel::Timestamp;
use tempfile::TempDir;

use super::*;
use crate::common::models::{BriefingSource, GivenBriefing};
use crate::test_support::Office;

const TEXT: &str = "You are Ana.\nUse the office channel.";

struct Case {
    office: Office,
    agent: Agent,
    _folder: TempDir,
}

fn case() -> Case {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    office.briefings.say(TEXT);
    Case {
        office,
        agent,
        _folder: folder,
    }
}

const SESSION_STARTED_MILLIS: i64 = 100;

/// A start that continues a session: the latest one of the agent, or an
/// older one.
fn continuing(is_latest: bool) -> ContinuedSession {
    ContinuedSession {
        started_at: Timestamp::from_unix_millis(SESSION_STARTED_MILLIS),
        is_latest,
    }
}

fn plan(
    case: &Case,
    program: &str,
    user: &[&str],
    is_batch: bool,
    continued: Option<ContinuedSession>,
) -> BriefingStart {
    plan_with(case, program, user, |facts| {
        facts.is_batch_script = is_batch;
        facts.continued = continued;
    })
}

fn plan_with(
    case: &Case,
    program: &str,
    user: &[&str],
    change: impl FnOnce(&mut StartFacts<'_>),
) -> BriefingStart {
    let user_arguments: Vec<String> = user.iter().map(|word| (*word).to_owned()).collect();
    let mut facts = StartFacts {
        agent: &case.agent,
        program,
        user_arguments: &user_arguments,
        is_batch_script: false,
        are_start_instructions_refused: false,
        adapter_refusal: None,
        takes_snapshot_option: true,
        continued: None,
    };
    change(&mut facts);
    plan_briefing(&*case.office.briefings, &facts)
}

fn given_before(case: &Case, text: &str, way: BriefingWay) {
    case.office.briefings.put_given(given_row(case, text, way));
}

fn given_row(case: &Case, text: &str, way: BriefingWay) -> GivenBriefing {
    GivenBriefing {
        agent_id: case.agent.id,
        text: text.to_owned(),
        compared_text: Some(text.to_owned()),
        given_at: Timestamp::from_unix_millis(SESSION_STARTED_MILLIS),
        way,
        source: BriefingSource::SessionStart,
        reason: None,
        cut_parts: Vec::new(),
        parts: Vec::new(),
        note: None,
        has_typed_text: false,
    }
}

fn kept_way(start: &BriefingStart) -> Option<BriefingWay> {
    start.to_keep.as_ref().map(|planned| planned.way)
}

#[test]
fn a_program_that_is_not_a_known_cli_gets_the_way_none_with_its_reason_and_no_text() {
    let case = case();

    let start = plan(&case, "./run.sh", &[], false, None);

    assert!(start.arguments.is_empty() && start.to_queue.is_none());
    let kept = start.to_keep.expect("a none row");
    assert_eq!(kept.way, BriefingWay::None);
    assert_eq!(kept.text, "");
    assert_eq!(
        kept.reason.as_deref(),
        Some("The program is not a CLI that the office knows")
    );
    assert_eq!(case.office.briefings.failures(), []);
}

#[test]
fn a_new_claude_session_gets_the_briefing_as_one_start_instructions_argument() {
    let case = case();

    let start = plan(&case, "claude", &[], false, None);

    assert_eq!(
        start.arguments,
        [
            "--append-system-prompt",
            TEXT,
            "--system-prompt-snapshot",
            "off"
        ]
    );
    assert_eq!(kept_way(&start), Some(BriefingWay::StartInstructions));
    assert_eq!(start.to_queue, None);
}

/// The queued briefing of a continued `claude` whose briefing changed.
fn plan_changed_claude(
    case: &Case,
    user: &[&str],
    has_typed_text: bool,
    change: impl FnOnce(&mut StartFacts<'_>),
) -> BriefingStart {
    let mut row = given_row(case, "an older text", BriefingWay::StartInstructions);
    row.has_typed_text = has_typed_text;
    case.office.briefings.put_given(row);
    plan_with(case, "claude", user, |facts| {
        facts.continued = Some(continuing(true));
        change(facts);
    })
}

#[test]
fn a_continued_claude_session_takes_a_changed_briefing_and_gets_nothing_typed() {
    let case = case();

    let changed = plan_changed_claude(&case, &[], false, |_| {});
    let older = plan(&case, "claude", &[], false, Some(continuing(false)));

    for start in [changed, older] {
        assert_eq!(start.arguments[2..], ["--system-prompt-snapshot", "off"]);
        assert_eq!(start.to_queue, None);
        let kept = start.to_keep.expect("kept");
        assert_eq!((kept.text.as_str(), kept.note), (TEXT, None));
    }
}

#[test]
fn a_claude_session_that_holds_a_typed_text_also_gets_a_changed_briefing_typed() {
    let case = case();

    let start = plan_changed_claude(&case, &[], true, |_| {});

    assert_eq!(start.arguments[2..], ["--system-prompt-snapshot", "off"]);
    assert_eq!(start.to_keep, None);
    assert_eq!(
        start.to_queue.expect("queued").reason.as_deref(),
        Some("The session holds an earlier typed text of the office")
    );
}

#[test]
fn an_unchanged_briefing_keeps_that_the_session_holds_a_typed_text() {
    let case = case();
    let mut row = given_row(&case, TEXT, BriefingWay::Typed);
    row.has_typed_text = true;
    case.office.briefings.put_given(row);

    let continued = plan(&case, "claude", &[], false, Some(continuing(true)));
    let new = plan(&case, "claude", &[], false, None);

    assert!(continued.to_keep.expect("kept").has_typed_text);
    assert!(!new.to_keep.expect("kept").has_typed_text);
}

#[test]
fn a_claude_without_the_snapshot_option_gets_a_changed_briefing_typed_and_says_why() {
    let case = case();
    let too_old = "claude did not answer version 2.1.257 or later, so a continued session keeps \
                   the instructions of its first start";
    let own = "The agent's command already says what a continued session does with its \
               instructions";
    let own_option = ["--system-prompt-snapshot", "on"];

    for (user, takes, reason) in [(&[][..], false, too_old), (&own_option[..], true, own)] {
        let changed = plan_changed_claude(&case, user, false, |facts| {
            facts.takes_snapshot_option = takes;
        });
        let new = plan_with(&case, "claude", user, |facts| {
            facts.takes_snapshot_option = takes;
        });

        assert_eq!(changed.arguments, ["--append-system-prompt", TEXT]);
        assert_eq!(changed.to_keep, None);
        let queued = changed.to_queue.expect("queued");
        assert_eq!(
            (queued.text.as_str(), queued.way),
            (TEXT, BriefingWay::Typed)
        );
        assert_eq!(queued.reason.as_deref(), Some(reason));
        assert_eq!(new.arguments, ["--append-system-prompt", TEXT]);
        assert_eq!(new.to_queue, None);
        assert_eq!(new.to_keep.expect("kept").reason.as_deref(), Some(reason));
    }
}

#[test]
fn a_session_that_is_not_the_latest_or_started_after_the_row_gets_the_briefing_again() {
    let case = case();
    given_before(&case, TEXT, BriefingWay::FirstPrompt);

    let older = plan(&case, "gemini", &[], false, Some(continuing(false)));
    let newer = plan(
        &case,
        "gemini",
        &[],
        false,
        Some(ContinuedSession {
            started_at: Timestamp::from_unix_millis(SESSION_STARTED_MILLIS + 1),
            is_latest: true,
        }),
    );

    for start in [older, newer] {
        assert_replaces_all(&start.arguments[1]);
    }
}

// `codex resume` keeps the developer instructions of its first start, as a
// hands-on run with 0.177.4 showed.
#[test]
fn a_continued_codex_session_gets_the_option_again_and_a_changed_briefing_also_goes_to_the_queue() {
    let case = case();
    given_before(&case, TEXT, BriefingWay::StartInstructions);
    let same = plan(&case, "codex", &[], false, Some(continuing(true)));
    given_before(&case, "an older text", BriefingWay::StartInstructions);
    let changed = plan(&case, "codex", &[], false, Some(continuing(true)));

    for start in [&same, &changed] {
        assert_eq!(start.arguments.len(), 2);
        assert_eq!(start.arguments[0], "-c");
        assert!(start.arguments[1].starts_with("developer_instructions=\""));
        assert!(start.arguments[1].contains("\\u000A"));
    }
    assert_eq!(kept_way(&same), Some(BriefingWay::StartInstructions));
    assert_eq!(same.to_queue, None);
    assert_eq!(changed.to_keep, None);
    let queued = changed.to_queue.expect("queued");
    assert_eq!(
        (queued.text.as_str(), queued.way),
        (TEXT, BriefingWay::Typed)
    );
    assert_eq!(
        queued.reason.as_deref(),
        Some("The CLI keeps the instructions of its first start")
    );
}

#[test]
fn a_cli_that_refused_the_start_instructions_gets_the_briefing_through_the_queue() {
    let case = case();
    given_before(&case, "an older text", BriefingWay::StartInstructions);

    for (program, setting) in [
        ("codex", "developer_instructions"),
        ("claude", "append-system-prompt"),
        ("pi", "append-system-prompt"),
    ] {
        for continued in [None, Some(continuing(true))] {
            let passed = plan(&case, program, &[], false, continued);
            let refused = plan_with(&case, program, &[], |facts| {
                facts.are_start_instructions_refused = true;
                facts.continued = continued;
            });

            assert!(passed.setting_names.contains(&setting), "{program}");
            assert!(refused.setting_names.is_empty(), "{program}");
            assert!(refused.arguments.is_empty(), "{program}: {continued:?}");
            assert_eq!(refused.to_keep, None, "{program}: {continued:?}");
            let queued = refused.to_queue.expect("queued");
            assert_eq!(queued.way, BriefingWay::Typed);
            assert_eq!(
                queued.reason,
                Some(format!("{program} did not accept the start instructions"))
            );
        }
    }
}

#[test]
fn a_first_prompt_kind_passes_the_prompt_at_a_new_session_and_only_a_change_at_a_continued_one() {
    let case = case();
    let new = plan(&case, "gemini", &[], false, None);
    given_before(&case, TEXT, BriefingWay::FirstPrompt);
    let same = plan(&case, "gemini", &[], false, Some(continuing(true)));
    given_before(&case, "an older text", BriefingWay::FirstPrompt);
    let changed = plan(&case, "gemini", &[], false, Some(continuing(true)));

    assert_eq!(new.arguments, ["-i", TEXT]);
    assert_eq!(kept_way(&new), Some(BriefingWay::FirstPrompt));
    assert!(same.arguments.is_empty() && same.to_keep.is_none() && same.to_queue.is_none());
    assert_eq!(same.holds, SessionHolds::Given);
    assert_replaces_all(&changed.arguments[1]);
}

/// The session may hold another text, so the whole briefing says that it
/// replaces it (0106/FR-001).
fn assert_replaces_all(passed: &str) {
    assert!(
        passed.starts_with("The office changed what you were told."),
        "{passed}"
    );
    assert!(passed.ends_with(TEXT), "{passed}");
}

#[test]
fn a_launch_through_a_batch_file_queues_the_briefing_and_passes_no_argument() {
    let case = case();

    let start = plan(&case, "claude", &[], true, None);

    assert!(start.arguments.is_empty() && start.to_keep.is_none());
    let queued = start.to_queue.expect("queued");
    assert_eq!(
        (queued.text.as_str(), queued.way),
        (TEXT, BriefingWay::Typed)
    );
    assert_eq!(
        queued.reason.as_deref(),
        Some("The CLI starts through a batch file on this machine")
    );
}

#[test]
fn a_continued_typed_session_queues_nothing_when_the_briefing_is_the_one_given() {
    let case = case();
    given_before(&case, TEXT, BriefingWay::Typed);

    let same = plan(&case, "claude", &[], true, Some(continuing(true)));
    given_before(&case, "an older text", BriefingWay::Typed);
    let changed = plan(&case, "claude", &[], true, Some(continuing(true)));

    assert!(same.arguments.is_empty() && same.to_keep.is_none() && same.to_queue.is_none());
    assert_eq!(same.holds, SessionHolds::Given);
    assert_eq!(changed.to_queue.expect("queued").text, TEXT);
}

#[test]
fn an_option_of_the_user_moves_the_briefing_to_the_next_way_and_keeps_the_reason() {
    let case = case();

    let start = plan(&case, "gemini", &["-i", "hello"], false, None);

    assert_eq!(start.arguments, [] as [String; 0]);
    let queued = start.to_queue.expect("queued");
    assert_eq!(queued.way, BriefingWay::Typed);
    assert_eq!(
        queued.reason.as_deref(),
        Some("The agent's command already passes its own first prompt")
    );
}

#[test]
fn a_build_that_fails_starts_without_a_briefing_and_keeps_the_reason() {
    let case = case();
    let broken = Case {
        office: Office::new(),
        agent: case.agent.clone(),
        _folder: TempDir::new().expect("folder"),
    };

    let start = plan(&broken, "claude", &[], false, None);

    assert!(start.arguments.is_empty() && start.to_keep.is_none() && start.to_queue.is_none());
    assert!(start.is_unbuilt);
    assert_eq!(start.holds, SessionHolds::Nothing);
    let failures = broken.office.briefings.failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].0, case.agent.id);
}

#[test]
fn a_continued_first_prompt_session_gets_only_what_changed_and_the_row_keeps_the_whole_text() {
    let case = case();
    let lead = |text: &str| BriefingPart {
        name: PartName::Lead,
        text: text.to_owned(),
    };
    let current = TEXT.repeat(10);
    case.office.briefings.say(&current);
    let mut row = given_row(&case, "an older text", BriefingWay::FirstPrompt);
    row.parts = vec![lead("Your lead is the person.")];
    case.office.briefings.put_given(row);

    let start = plan(&case, "gemini", &[], false, Some(continuing(true)));

    // The stand-in briefing names no part, so every given part is gone.
    assert_eq!(
        start.arguments[1],
        "The office changed what you were told (lead). What follows replaces what you were told \
         before about these.\nlead: none any more."
    );
    let kept = start.to_keep.expect("kept");
    assert_eq!(kept.text, current);
    assert_eq!(kept.note.as_deref(), Some(start.arguments[1].as_str()));
}

#[test]
fn a_continued_pi_session_takes_a_changed_briefing_and_gets_it_typed_only_after_a_typed_text() {
    for has_typed_text in [false, true] {
        let case = case();
        let mut row = given_row(&case, "an older text", BriefingWay::StartInstructions);
        row.has_typed_text = has_typed_text;
        case.office.briefings.put_given(row);

        let start = plan(&case, "pi", &[], false, Some(continuing(true)));

        assert_eq!(start.arguments, ["--append-system-prompt", TEXT]);
        assert_eq!(start.to_queue.is_some(), has_typed_text);
        assert_eq!(start.to_keep.is_none(), has_typed_text);
    }
}

#[test]
fn a_start_that_the_adapter_refuses_the_instructions_for_types_the_briefing_and_says_why() {
    let case = case();

    let start = plan_with(&case, "pi", &[], |facts| {
        facts.adapter_refusal = Some("a reason of the adapter");
    });

    assert!(start.arguments.is_empty() && start.to_keep.is_none());
    assert!(start.setting_names.is_empty(), "no setting was passed");
    let queued = start.to_queue.expect("queued");
    assert_eq!(queued.way, BriefingWay::Typed);
    assert_eq!(queued.reason.as_deref(), Some("a reason of the adapter"));
}

/// `pi` keeps nothing of the option in its session, so a continued session
/// without the option has lost what the option gave.
#[test]
fn a_continued_pi_that_no_longer_takes_the_option_gets_an_unchanged_briefing_typed() {
    for (has_typed_text, holds) in [(false, SessionHolds::Nothing), (true, SessionHolds::Other)] {
        let case = case();
        let mut row = given_row(&case, TEXT, BriefingWay::StartInstructions);
        row.has_typed_text = has_typed_text;
        case.office.briefings.put_given(row);
        let without_option = |facts: &mut StartFacts<'_>| {
            facts.adapter_refusal = Some("a reason of the adapter");
            facts.continued = Some(continuing(true));
        };

        let lost = plan_with(&case, "pi", &[], without_option);
        assert_eq!(lost.to_queue.expect("queued").text, TEXT);
        assert_eq!(lost.holds, holds);

        given_before(&case, TEXT, BriefingWay::Typed);
        let typed_before = plan_with(&case, "pi", &[], without_option);
        assert_eq!(typed_before.to_queue, None);
    }
}

#[test]
fn a_continued_pi_whose_briefing_cannot_be_built_holds_none_of_the_earlier_instructions() {
    let case = case();
    let broken = Case {
        office: Office::new(),
        agent: case.agent.clone(),
        _folder: TempDir::new().expect("folder"),
    };
    given_before(&broken, TEXT, BriefingWay::StartInstructions);

    let start = plan(&broken, "pi", &[], false, Some(continuing(true)));

    assert!(start.is_unbuilt);
    assert_eq!(start.holds, SessionHolds::Nothing);
}

/// 0106/FR-002: the text goes into the file of the session, and nothing of it
/// onto the command line.
#[test]
fn an_opencode_gets_the_whole_current_text_in_its_file_at_every_start() {
    let case = case();
    given_before(&case, "an older text", BriefingWay::StartInstructions);

    for continued in [None, Some(continuing(true)), Some(continuing(false))] {
        let start = plan(&case, "opencode", &[], true, continued);

        assert_eq!(start.instructions.as_deref(), Some(TEXT));
        assert!(start.arguments.is_empty(), "{:?}", start.arguments);
        assert_eq!(kept_way(&start), Some(BriefingWay::StartInstructions));
        assert_eq!(start.to_queue, None);
    }
}

#[test]
fn an_opencode_whose_session_holds_an_older_note_gets_the_change_typed_too() {
    let case = case();
    let mut row = given_row(&case, "an older text", BriefingWay::StartInstructions);
    row.has_typed_text = true;
    case.office.briefings.put_given(row);

    let start = plan(&case, "opencode", &[], false, Some(continuing(true)));

    assert_eq!(start.instructions.as_deref(), Some(TEXT));
    assert_eq!(start.to_queue.expect("queued").way, BriefingWay::Typed);
}

#[test]
fn an_opencode_that_cannot_take_or_refused_the_file_gets_the_text_typed_with_the_reason() {
    let case = case();

    let cannot_take = plan_with(&case, "opencode", &[], |facts| {
        facts.adapter_refusal = Some("a reason of the adapter");
    });
    // The start after a refusal asks for no version, so the adapter refuses too.
    let refused = plan_with(&case, "opencode", &[], |facts| {
        facts.are_start_instructions_refused = true;
        facts.adapter_refusal = Some("a reason of the adapter");
    });

    for (start, reason) in [
        (cannot_take, "a reason of the adapter"),
        (refused, "opencode did not accept the start instructions"),
    ] {
        assert_eq!(start.instructions, None);
        assert!(start.arguments.is_empty(), "{:?}", start.arguments);
        let queued = start.to_queue.expect("queued");
        assert_eq!(queued.way, BriefingWay::Typed);
        assert_eq!(queued.reason.as_deref(), Some(reason));
    }
}
