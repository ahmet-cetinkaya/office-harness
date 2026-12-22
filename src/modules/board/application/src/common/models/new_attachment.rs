// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{AttachmentAuthor, AttachmentId, AttachmentKind, AttachmentName, CardId};

/// An attachment to keep. The store gives it the time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAttachment {
    pub id: AttachmentId,
    pub card_id: CardId,
    pub name: AttachmentName,
    pub kind: AttachmentKind,
    pub size: u64,
    pub author: AttachmentAuthor,
}
