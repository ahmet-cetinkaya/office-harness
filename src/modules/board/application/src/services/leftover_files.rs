// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::AttachmentId;

use crate::common::interfaces::AttachmentFiles;

/// Removes the files of the ids after the change that made them useless. A
/// file that cannot be removed now stays without a row, which nothing reads,
/// and the sweep at the next start removes it; the change itself must not
/// fail for it, because it is already kept or already refused.
pub(super) fn remove_leftover_files(files: &dyn AttachmentFiles, ids: &[AttachmentId]) {
    for id in ids {
        let _ = files.remove(*id);
    }
}
