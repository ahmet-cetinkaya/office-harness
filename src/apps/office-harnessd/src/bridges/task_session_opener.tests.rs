// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::{Session, TaskSession};
use agent_domain::value_objects::OfficeAdditions;
use kernel::Timestamp;

use super::*;

const PROMPT: &str = "Read the board first.";

fn opened(opened_in: OpenedIn, prompt: Option<&str>) -> AgentOpened {
    let at = Timestamp::from_unix_millis(1);
    let additions =
        OfficeAdditions::new(Vec::new(), Vec::new(), prompt.map(str::to_owned)).expect("additions");
    let run = Session::begin(
        SessionId::generate(),
        AgentId::generate(),
        None,
        None,
        additions,
        at,
    );
    AgentOpened {
        task_session: TaskSession {
            id: TaskSessionId::generate(),
            agent_id: run.agent_id,
            task_id: "T-1".to_owned(),
            session_name: "Fix the login T-1".to_owned(),
            name_in_cli: false,
            cli_session_id: None,
            can_reopen: true,
            started_at: at,
            last_used_at: at,
            last_text: None,
            submitted_at: None,
        },
        run,
        opened_in,
        name_step: NameStep::None,
        has_hook_arguments: false,
    }
}

#[test]
fn a_new_run_types_the_startup_prompt_and_an_empty_line_before_the_task() {
    let input = input_before_task(&opened(OpenedIn::NewRun, Some(PROMPT)));

    assert_eq!(input, format!("{PROMPT}\n\n"));
}

#[test]
fn the_runs_own_session_adds_only_the_empty_line_after_its_waiting_prompt() {
    let input = input_before_task(&opened(OpenedIn::RunsOwnSession, Some(PROMPT)));

    assert_eq!(input, "\n\n");
}

#[test]
fn a_reopened_or_current_session_and_a_run_without_a_prompt_type_only_the_task() {
    for (opened_in, prompt) in [
        (OpenedIn::Reopened, Some(PROMPT)),
        (OpenedIn::CurrentRun, Some(PROMPT)),
        (OpenedIn::NewRun, None),
    ] {
        assert_eq!(input_before_task(&opened(opened_in, prompt)), "");
    }
}

#[test]
fn the_delivery_gets_the_ids_and_the_sender() {
    let agent_opened = opened(OpenedIn::NewRun, None);
    let sender = AgentId::generate();

    let for_delivery = opened_for_delivery(&agent_opened, sender);

    assert_eq!(
        for_delivery.task_session_id,
        agent_opened.task_session.id.as_uuid_text()
    );
    assert_eq!(for_delivery.run_id, agent_opened.run.id.as_uuid_text());
    assert_eq!(for_delivery.sender, sender);
}
