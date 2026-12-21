// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{NoRedaction, TextRedactor};

use super::*;

/// A redactor that replaces one word, as the secret store replaces a value.
struct HidesWord;

impl TextRedactor for HidesWord {
    fn redact_text(&self, text: &str) -> String {
        text.replace("hunter2", "[secret]")
    }

    fn stream(&self) -> Box<dyn kernel::StreamRedactor> {
        NoRedaction.stream()
    }
}

fn agent(number: usize) -> ReportedAgent {
    ReportedAgent {
        name: format!("Agent {number}"),
        role: Role::Member,
        status: AgentStatus::Interrupted,
        task_name: None,
        last_session_started: Some(Timestamp::from_unix_millis(1_700_000_000_000)),
        can_continue: true,
        is_held: false,
        waiting_entries: 2,
    }
}

#[test]
fn a_line_names_every_field_of_the_agent() {
    let text = report_text(&[agent(1)], &NoRedaction);

    let expected = "- Agent 1 (member), interrupted, task: no task, last session started 2023-11-14T22:13:20Z, can continue: yes, on hold: no, waiting directives and reports: 2";
    assert_eq!(text, format!("{REPORT_HEAD}\n{expected}"));
}

#[test]
fn an_agent_without_a_session_says_never() {
    let mut never = agent(1);
    never.last_session_started = None;

    let text = report_text(&[never], &NoRedaction);

    assert!(text.contains("last session started never"), "{text}");
}

#[test]
fn fifty_one_agents_give_fifty_lines_and_one_more() {
    let agents: Vec<ReportedAgent> = (0..=MAX_LISTED_AGENTS).map(agent).collect();

    let text = report_text(&agents, &NoRedaction);

    let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("- ")).collect();
    assert_eq!(lines.len(), MAX_LISTED_AGENTS + 1);
    assert_eq!(lines.last(), Some(&"- and 1 more"));
}

#[test]
fn a_name_and_a_task_name_pass_the_redactor() {
    let mut secret = agent(1);
    secret.name = "hunter2 Ana".to_owned();
    secret.task_name = Some("deploy hunter2".to_owned());

    let text = report_text(&[secret], &HidesWord);

    assert!(!text.contains("hunter2"), "{text}");
    assert!(text.contains("- [secret] Ana (member)"), "{text}");
    assert!(text.contains("task: deploy [secret]"), "{text}");
}
