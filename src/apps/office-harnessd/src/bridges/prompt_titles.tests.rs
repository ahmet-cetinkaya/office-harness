// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

struct Waiting {
    titles: PromptTitles,
    agent_id: AgentId,
    run_id: SessionId,
    actor: Actor,
}

fn waiting() -> Waiting {
    let waiting = Waiting {
        titles: PromptTitles::default(),
        agent_id: AgentId::generate(),
        run_id: SessionId::generate(),
        actor: Actor::Agent(AgentId::generate()),
    };
    waiting
        .titles
        .wait(waiting.agent_id, waiting.run_id, waiting.actor);
    waiting
}

impl Waiting {
    fn run_of_report(&self) -> Option<SessionId> {
        self.titles.run_of(self.agent_id, &self.run_id.to_string())
    }
}

#[test]
fn only_the_report_of_the_renamed_run_finds_the_name() {
    let waiting = waiting();
    let other_run = SessionId::generate().to_string();
    assert_eq!(waiting.run_of_report(), Some(waiting.run_id));
    assert_eq!(waiting.titles.run_of(waiting.agent_id, &other_run), None);
    assert_eq!(
        waiting
            .titles
            .run_of(AgentId::generate(), &waiting.run_id.to_string()),
        None
    );
}

#[test]
fn a_name_is_answered_twice_and_then_waits_no_more() {
    let waiting = waiting();
    let answer = |is_last| {
        Some(TitleAnswer {
            actor: waiting.actor,
            is_last,
        })
    };
    let answered = || waiting.titles.answered(waiting.agent_id, waiting.run_id);
    assert_eq!(answered(), answer(false));
    assert_eq!(answered(), answer(true));
    assert_eq!(answered(), None);
    assert_eq!(waiting.run_of_report(), None);
}

#[test]
fn a_shown_or_forgotten_name_waits_no_more() {
    let shown = waiting();
    shown.titles.shown(shown.agent_id, SessionId::generate());
    assert!(shown.run_of_report().is_some());
    shown.titles.shown(shown.agent_id, shown.run_id);
    assert_eq!(shown.run_of_report(), None);

    let forgotten = waiting();
    forgotten.titles.forget(forgotten.agent_id);
    assert_eq!(forgotten.run_of_report(), None);
}
