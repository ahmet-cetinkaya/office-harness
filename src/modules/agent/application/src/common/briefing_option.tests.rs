// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

use super::BriefingOption;

#[test]
fn a_delete_forgets_both_records_of_the_missing_agent_only() {
    let option = BriefingOption::default();
    let (kept, deleted) = (AgentId::generate(), AgentId::generate());
    let session = SessionId::generate();
    for agent in [kept, deleted] {
        option.record_given(agent, session);
        option.mark_refused(agent);
    }

    option.forget_deleted_agents(|agent_id| agent_id == kept);

    assert!(option.was_given(kept, session) && option.is_refused(kept));
    assert!(!option.was_given(deleted, session));
    assert!(!option.is_refused(deleted));
}
