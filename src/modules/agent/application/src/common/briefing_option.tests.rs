// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

use super::BriefingOption;

const NAMES: &[&str] = &["a-setting"];

#[test]
fn a_delete_forgets_both_records_of_the_missing_agent_only() {
    let option = BriefingOption::default();
    let (kept, deleted) = (AgentId::generate(), AgentId::generate());
    let session = SessionId::generate();
    for agent in [kept, deleted] {
        option.record_passed(agent, session, NAMES);
        option.mark_refused(agent);
    }

    option.forget_deleted_agents(|agent_id| agent_id == kept);

    assert_eq!(option.setting_names_of(kept, session), Some(NAMES));
    assert!(option.is_refused(kept));
    assert_eq!(option.setting_names_of(deleted, session), None);
    assert!(!option.is_refused(deleted));
}

#[test]
fn the_setting_names_are_those_of_the_latest_start_only() {
    let option = BriefingOption::default();
    let agent = AgentId::generate();
    let (first, second) = (SessionId::generate(), SessionId::generate());
    option.record_passed(agent, first, NAMES);
    option.record_passed(agent, second, NAMES);

    assert_eq!(option.setting_names_of(agent, first), None);
    assert_eq!(option.setting_names_of(agent, second), Some(NAMES));
}
