// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};
use notification_domain::{ConfirmationAction, ConfirmationItem, ConfirmationTargetKind};

use super::request_detail;

fn item_for(action: ConfirmationAction, target_name: &str) -> ConfirmationItem {
    ConfirmationItem::request(
        AgentId::from_u128(1),
        "ceo".to_owned(),
        action,
        ConfirmationTargetKind::Agent,
        AgentId::from_u128(2).to_string(),
        target_name.to_owned(),
        Timestamp::from_unix_millis(1),
    )
}

/// The detail goes into the record and the notification, so a target name
/// shows no control character, as the grant and own-change texts already do.
#[test]
fn the_detail_shows_the_target_name_as_visible_text() {
    for action in [
        ConfirmationAction::ArchiveAgent,
        ConfirmationAction::RestoreAgent,
        ConfirmationAction::DeleteAgent,
        ConfirmationAction::DeleteTeam,
        ConfirmationAction::DeleteProject,
        ConfirmationAction::GrantSecret,
    ] {
        let detail = request_detail(&item_for(action, "Ana\u{1b}[31m\nBob"));

        assert!(
            !detail.chars().any(char::is_control),
            "{action:?}: {detail:?}"
        );
    }
}
