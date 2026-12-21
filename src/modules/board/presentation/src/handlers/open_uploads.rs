// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::services::PendingUpload;
use board_domain::AttachmentId;

/// An upload that waits for its next part: what the finish must find again,
/// and the index of the part that must come next.
#[derive(Debug)]
pub struct OpenUpload {
    pub pending: PendingUpload,
    pub next_index: u64,
}

/// The connection already holds the most uploads that it may.
#[derive(Debug, PartialEq, Eq)]
pub struct UploadsFull {
    pub max: usize,
}

/// The uploads that one connection has open. The host owns them: it caps
/// them, drops one that waits too long, and drops all of them with the
/// connection. An id that this connection did not open is unknown to it.
pub trait OpenUploads: Send + Sync {
    /// # Errors
    /// `UploadsFull` when the connection holds its most.
    fn register(&self, upload: OpenUpload) -> Result<(), UploadsFull>;

    /// Takes the upload for one step; `None` when the connection has no such
    /// upload. The upload still counts toward the cap until `forget`.
    fn take(&self, id: AttachmentId) -> Option<OpenUpload>;

    /// Gives back an upload that `take` took, after a part was kept.
    fn put_back(&self, upload: OpenUpload);

    /// Ends the upload, which was taken, without a part file to remove.
    fn forget(&self, id: AttachmentId);
}
