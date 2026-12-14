// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/// A blank kept name would be refused at import as an agent name, so the
/// link shows the deleted-agent text instead.
#[test]
fn a_blank_kept_name_shows_the_deleted_agent_text() {
    let refs = ExportRefs::default();

    let link = refs.agent_link(Some("gone-id"), Some("  "));

    assert_eq!(link, Link::NotCarried(DELETED_AGENT_NAME.to_owned()));
}
