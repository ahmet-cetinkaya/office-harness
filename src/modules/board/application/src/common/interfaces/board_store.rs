// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use board_domain::{
    Activity, Attachment, AttachmentId, Card, CardActivity, CardId, CardPatch, Changer, Comment,
    CommentId, CommentText,
};

use crate::common::errors::BoardApplicationError;
use crate::common::models::{AttachmentChange, CardSummary, NewAttachment, NewCard, NewComment};

/// The kept cards of the board.
pub trait BoardStore: Send + Sync {
    /// Every card without its note, in `seq` order.
    ///
    /// # Errors
    /// `Storage`.
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError>;

    /// # Errors
    /// `Storage`.
    fn get(&self, id: CardId) -> Result<Option<Card>, BoardApplicationError>;

    /// The card kept under the request key, if any.
    ///
    /// # Errors
    /// `Storage`.
    fn find_by_key(&self, request_key: &str) -> Result<Option<Card>, BoardApplicationError>;

    /// Keeps a new card at version 1 and revision 1 with the next `seq`, the
    /// highest kept `seq` plus 1, and returns it as kept.
    ///
    /// # Errors
    /// `Storage`.
    fn insert(&self, card: &NewCard) -> Result<Card, BoardApplicationError>;

    /// Keeps the fields of the patch and the changer in one step, and raises
    /// the card's version and revision by 1. A new status also gives the card
    /// the next `seq`. `None` when the card is not there.
    ///
    /// # Errors
    /// `Storage`.
    fn update(
        &self,
        id: CardId,
        patch: &CardPatch,
        changer: &Changer,
    ) -> Result<Option<Card>, BoardApplicationError>;

    /// Removes the card; false when it is not there.
    ///
    /// # Errors
    /// `Storage`.
    fn delete(&self, id: CardId) -> Result<bool, BoardApplicationError>;

    /// Clears the project and the assignee of every card that names an id
    /// outside the given sets, in one step. A cleared card gets the office as
    /// its changer and a revision higher by 1; its version and `seq` stay.
    /// Returns the cards it changed.
    ///
    /// # Errors
    /// `Storage`.
    fn clear_gone_links(
        &self,
        live_agent_ids: &HashSet<String>,
        live_project_ids: &HashSet<String>,
    ) -> Result<Vec<Card>, BoardApplicationError>;

    /// The comments of a card, oldest first.
    ///
    /// # Errors
    /// `Storage`.
    fn comments(&self, card_id: CardId) -> Result<Vec<Comment>, BoardApplicationError>;

    /// # Errors
    /// `Storage`.
    fn comment(&self, id: CommentId) -> Result<Option<Comment>, BoardApplicationError>;

    /// The comment of the card kept under the request key, if any.
    ///
    /// # Errors
    /// `Storage`.
    fn find_comment_by_key(
        &self,
        card_id: CardId,
        request_key: &str,
    ) -> Result<Option<Comment>, BoardApplicationError>;

    /// Keeps a comment and the time it was made. It does not change the card:
    /// its version, revision, changer, and activity stay.
    ///
    /// # Errors
    /// `Storage`.
    fn add_comment(&self, comment: &NewComment) -> Result<Comment, BoardApplicationError>;

    /// Keeps the new text and the time of the edit. `None` when the comment
    /// is not there.
    ///
    /// # Errors
    /// `Storage`.
    fn edit_comment(
        &self,
        id: CommentId,
        text: &CommentText,
        mention_ids: &[String],
    ) -> Result<Option<Comment>, BoardApplicationError>;

    /// Removes the comment and keeps a `comment_removed` entry in the activity
    /// of its card for the remover, and returns that entry; `None` when the
    /// comment is not there.
    ///
    /// # Errors
    /// `Storage`.
    fn delete_comment(
        &self,
        id: CommentId,
        remover: &Changer,
    ) -> Result<Option<Activity>, BoardApplicationError>;

    /// The attachments of a card, oldest first.
    ///
    /// # Errors
    /// `Storage`.
    fn attachments(&self, card_id: CardId) -> Result<Vec<Attachment>, BoardApplicationError>;

    /// One attachment by its id; `None` when it is not there.
    ///
    /// # Errors
    /// `Storage`.
    fn attachment(&self, id: AttachmentId) -> Result<Option<Attachment>, BoardApplicationError>;

    /// The ids of every kept attachment of the office.
    ///
    /// # Errors
    /// `Storage`.
    fn attachment_ids(&self) -> Result<HashSet<AttachmentId>, BoardApplicationError>;

    /// The total size in bytes of every kept attachment of the office.
    ///
    /// # Errors
    /// `Storage`.
    fn attachment_bytes(&self) -> Result<u64, BoardApplicationError>;

    /// Keeps the attachment, its time, and an `attachment_added` entry in the
    /// activity of its card for its author, in one step. It does not change
    /// the card: its version, revision, and changer stay.
    ///
    /// # Errors
    /// `Storage`.
    fn add_attachment(
        &self,
        attachment: &NewAttachment,
    ) -> Result<AttachmentChange, BoardApplicationError>;

    /// Removes the attachment and keeps an `attachment_removed` entry in the
    /// activity of its card for the remover, in one step; `None` when the
    /// attachment is not there. The file is not touched.
    ///
    /// # Errors
    /// `Storage`.
    fn delete_attachment(
        &self,
        id: AttachmentId,
        remover: &Changer,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError>;

    /// Keeps an `attachment_copied` entry in the activity of the attachment's
    /// card for the copier, with the name of the copy as its new value;
    /// `None` when the attachment is not there. The row does not change.
    ///
    /// # Errors
    /// `Storage`.
    fn record_attachment_copy(
        &self,
        id: AttachmentId,
        copier: &Changer,
        copy_name: &str,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError>;

    /// The activity of a card, newest first, at most `ACTIVITY_CAP` entries.
    ///
    /// # Errors
    /// `Storage`.
    fn activity(&self, card_id: CardId) -> Result<CardActivity, BoardApplicationError>;

    /// # Errors
    /// `Storage`.
    fn count(&self) -> Result<u32, BoardApplicationError>;
}
