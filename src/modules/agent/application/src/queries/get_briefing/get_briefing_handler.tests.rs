// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use agent_domain::enums::AgentStatus;
use tempfile::TempDir;

use super::*;
use crate::common::interfaces::LateBriefingViews;
use crate::common::models::BriefingState;
use crate::test_support::Office;

/// Answers a never-briefed view and keeps what it was asked.
#[derive(Default)]
struct AskedViews {
    asked: Mutex<Vec<(AgentId, bool)>>,
}

impl BriefingViews for AskedViews {
    fn view(&self, agent_id: AgentId, is_running: bool) -> Result<BriefingView, ApplicationError> {
        self.asked
            .lock()
            .expect("asked")
            .push((agent_id, is_running));
        Ok(BriefingView {
            state: BriefingState::NeverBriefed,
            text: "text".to_owned(),
            way: None,
            given_at: None,
            reason: None,
            cut_parts: Vec::new(),
            current_text: None,
            delivery: None,
        })
    }
}

fn handler(office: &Office, views: &Arc<AskedViews>) -> GetBriefingHandler {
    GetBriefingHandler::new(
        office.agents.clone(),
        Arc::clone(views) as Arc<dyn BriefingViews>,
    )
}

#[test]
fn a_running_agent_is_asked_as_running_and_a_stopped_or_asleep_one_is_not() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let views = Arc::new(AskedViews::default());
    let cases = [
        (AgentStatus::Working, true),
        (AgentStatus::WaitingForInput, true),
        (AgentStatus::Stopped, false),
        (AgentStatus::Asleep, false),
    ];

    for (status, is_running) in cases {
        let name = format!("Ana {status:?}");
        let agent = office.add_agent(&name, "claude", folder.path(), status);
        handler(&office, &views).handle(agent.id).expect("view");
        let asked = views.asked.lock().expect("asked").pop().expect("one ask");
        assert_eq!(asked, (agent.id, is_running), "{status:?}");
    }
}

#[test]
fn an_unknown_agent_is_not_found_and_the_views_are_not_asked() {
    let office = Office::new();
    let views = Arc::new(AskedViews::default());

    let error = handler(&office, &views)
        .handle(AgentId::generate())
        .expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)));
    assert!(views.asked.lock().expect("asked").is_empty());
}

#[test]
fn views_not_yet_connected_answer_an_internal_error() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    let late = Arc::new(LateBriefingViews::default());
    let get = GetBriefingHandler::new(
        office.agents.clone(),
        Arc::clone(&late) as Arc<dyn BriefingViews>,
    );

    let error = get.handle(agent.id).expect_err("not connected");
    assert!(matches!(error, ApplicationError::Internal(_)));

    late.connect(Arc::new(AskedViews::default()));
    assert!(get.handle(agent.id).is_ok());
}
