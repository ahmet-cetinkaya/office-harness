// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_command_check_applies_the_rules_of_the_create_of_an_agent() {
    let check = AgentCommandCheck;

    assert_eq!(check.check("claude --model fast"), Ok(()));
    assert_eq!(check.check("   "), Err(BLANK_COMMAND));
    assert_eq!(check.check("claude \"unclosed"), Err(UNREADABLE_COMMAND));
}
