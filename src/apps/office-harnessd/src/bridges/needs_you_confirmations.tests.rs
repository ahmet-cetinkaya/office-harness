// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use kernel::Timestamp;

fn item(action: ConfirmationAction) -> ConfirmationItem {
    ConfirmationItem::request(
        AgentId::generate(),
        "ceo".to_owned(),
        action,
        ConfirmationTargetKind::Agent,
        AgentId::generate().to_string(),
        "ann".to_owned(),
        Timestamp::from_unix_millis(0),
    )
}

#[test]
fn the_outcome_line_carries_the_reason_of_a_refusal() {
    let item = item(ConfirmationAction::RestoreAgent);

    let line = outcome_line(
        &item,
        ConfirmationState::Refused,
        Some("the office is on hold"),
    );

    assert_eq!(
        line,
        format!(
            "[office] request {} restore_agent: refused (the office is on hold)",
            item.id
        )
    );
}

#[test]
fn an_outcome_without_a_reason_ends_with_the_state() {
    let item = item(ConfirmationAction::ArchiveAgent);

    assert_eq!(
        outcome_line(&item, ConfirmationState::Declined, None),
        format!("[office] request {} archive_agent: declined", item.id)
    );
    assert_eq!(
        outcome_line(&item, ConfirmationState::Accepted, Some("")),
        format!("[office] request {} archive_agent: accepted", item.id)
    );
}

#[test]
fn a_line_break_in_the_reason_stays_on_one_line() {
    let item = item(ConfirmationAction::DeleteAgent);

    let line = outcome_line(&item, ConfirmationState::Stale, Some("first\nsecond"));

    assert!(!line.contains('\n'), "{line}");
    assert!(line.ends_with(')'), "{line}");
}
