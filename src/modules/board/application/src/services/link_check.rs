// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{ASSIGNEE_FIELD, BoardRule, PROJECT_FIELD, TextRule};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::OfficeDirectory;

/// The rules that a project or an assignee breaks when the office has no such
/// project or agent. Only a link that a save sets is checked; a link that the
/// save leaves alone or clears needs no check.
pub(super) fn missing_links(
    directory: &dyn OfficeDirectory,
    project_id: Option<&str>,
    assignee_id: Option<&str>,
) -> Result<Vec<BoardRule>, BoardApplicationError> {
    let mut rules = Vec::new();
    if let Some(id) = project_id
        && !directory.project_exists(id)?
    {
        rules.push(missing(PROJECT_FIELD));
    }
    if let Some(id) = assignee_id
        && !directory.agent_exists(id)?
    {
        rules.push(missing(ASSIGNEE_FIELD));
    }
    Ok(rules)
}

fn missing(field: &'static str) -> BoardRule {
    BoardRule {
        field,
        rule: TextRule::DoesNotExist,
    }
}
