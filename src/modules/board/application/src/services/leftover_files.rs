// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::AttachmentId;

use crate::common::interfaces::AttachmentFiles;

/// Removes the files of the ids after the change that made them useless, and
/// answers the ids whose files could not be removed. Such a file stays
/// without a row, which nothing reads, and the sweep at the next start
/// removes it; the change itself must not fail for it, because it is already
/// kept or already refused, so the caller reports the ids to the host.
#[must_use]
pub(super) fn remove_leftover_files(
    files: &dyn AttachmentFiles,
    ids: &[AttachmentId],
) -> Vec<AttachmentId> {
    ids.iter()
        .filter(|id| files.remove(**id).is_err())
        .copied()
        .collect()
}

/// Removes the part file of an upload that failed before its file took its
/// place. The error that ends the upload is the one to report; a part file
/// that stays is removed by the sweep at the next start.
pub(super) fn discard_part_file(files: &dyn AttachmentFiles, id: AttachmentId) {
    let _ = files.discard_part(id);
}
