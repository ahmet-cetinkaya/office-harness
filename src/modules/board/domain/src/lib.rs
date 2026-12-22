// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module domain: the cards of the office's task board, their four
//! statuses, the text rules of a title and a note, the patch of a save, who
//! changed a card last, the comments of a card, its activity, and the place of a card in its column. No I/O.

mod activity;
mod attachment;
mod attachment_kind;
mod attachment_name;
mod attachment_rule;
mod board_rule;
mod card;
mod card_id;
mod card_patch;
mod card_status;
mod card_text;
mod changer;
mod comment;
mod comment_text;
mod mention;
mod place;

pub use activity::{ACTIVITY_CAP, Activity, ActivityKind, ActivityKindError, CardActivity};
pub use attachment::{
    ATTACHMENT_CAP, ATTACHMENT_MAX_BYTES, Attachment, AttachmentAuthor, AttachmentId,
    AttachmentIdError, OFFICE_ATTACHMENT_MAX_BYTES,
};
pub use attachment_kind::{AttachmentKind, AttachmentKindError, SIGNATURE_BYTES};
pub use attachment_name::{AttachmentName, NAME_MAX_CHARS};
pub use attachment_rule::AttachmentRule;
pub use board_rule::{
    ASSIGNEE_FIELD, BoardRule, COMMENT_TEXT_FIELD, NOTE_FIELD, PROJECT_FIELD, TITLE_FIELD, TextRule,
};
pub use card::{CARD_CAP, Card};
pub use card_id::{CardId, CardIdError};
pub use card_patch::CardPatch;
pub use card_status::{CardStatus, CardStatusError};
pub use card_text::{
    CardNote, CardTitle, NOTE_MAX_CHARS, TITLE_MAX_CHARS, validate_card_text,
    validate_optional_card_text,
};
pub use changer::{Changer, ChangerError};
pub use comment::{
    COMMENT_CAP, Comment, CommentAuthor, CommentAuthorError, CommentId, CommentIdError,
};
pub use comment_text::{COMMENT_MAX_CHARS, CommentText};
pub use mention::mentioned_agent_ids;
pub use place::{Place, place_of};
