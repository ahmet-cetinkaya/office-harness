// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn each_task_session_action_maps_to_its_kind() {
    let mapped = [
        (AgentAction::TaskSessionOpened, "task_session_opened"),
        (AgentAction::TaskSessionNamed, "task_session_named"),
        (AgentAction::TaskNameInOffice, "task_name_in_office"),
        (AgentAction::TaskSessionReopened, "task_session_reopened"),
        (AgentAction::TaskCutOff, "task_cut_off"),
        (AgentAction::EntryWithdrawn, "entry_withdrawn"),
    ];
    for (action, wire) in mapped {
        assert_eq!(action_kind(action).as_str(), wire);
    }
}
