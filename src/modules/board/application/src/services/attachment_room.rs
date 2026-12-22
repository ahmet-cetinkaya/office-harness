// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{
    ATTACHMENT_CAP, ATTACHMENT_MAX_BYTES, AttachmentRule, CardId, OFFICE_ATTACHMENT_MAX_BYTES,
};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;

/// Checks that a file of `size` bytes still fits the card and the office. The
/// caller holds the board lock, so the counts cannot change under the check.
pub(super) fn ensure_room(
    store: &dyn BoardStore,
    card_id: CardId,
    size: u64,
) -> Result<(), BoardApplicationError> {
    if size > ATTACHMENT_MAX_BYTES {
        return Err(refused(AttachmentRule::TooLarge {
            max: ATTACHMENT_MAX_BYTES,
        }));
    }
    if store.attachments(card_id)?.len() >= ATTACHMENT_CAP as usize {
        return Err(refused(AttachmentRule::CardFull {
            cap: ATTACHMENT_CAP,
        }));
    }
    if store.attachment_bytes()?.saturating_add(size) > OFFICE_ATTACHMENT_MAX_BYTES {
        return Err(refused(AttachmentRule::OfficeFull {
            max: OFFICE_ATTACHMENT_MAX_BYTES,
        }));
    }
    Ok(())
}

pub(super) fn refused(rule: AttachmentRule) -> BoardApplicationError {
    BoardApplicationError::AttachmentRefused(rule)
}
