// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module protocol surface: the `board.*` requests, their JSON forms,
//! and the card, comment, and activity events. A card on the
//! wire never carries its note except in the answer of `board.get`.

pub mod contracts;
pub mod handlers;
pub mod mappings;

pub use contracts::{AttachmentAddFields, refuse_unknown_fields};
pub use handlers::{
    AgentFile, BoardHandlers, BoardUseCases, Cleared, CopyFile, CopyFolder, Handled, HandlerError,
    OpenUpload, OpenUploads, REQUEST_PREFIX, Requester, UploadsFull,
};
pub use mappings::{
    activity_added_event, activity_json, attachment_changed_event, attachment_json,
    attachment_removed_event, card_changed_event, card_deleted_event, card_json,
    card_summary_for_window_json, card_summary_json, changer_json, comment_changed_event,
    comment_deleted_event, comment_json, rules_json,
};
