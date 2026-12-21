// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{Activity, Attachment};

/// An attachment that was added or removed, and the entry that the change
/// kept in the activity of its card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentChange {
    pub attachment: Attachment,
    pub entry: Activity,
}
