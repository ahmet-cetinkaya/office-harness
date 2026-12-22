// SPDX-License-Identifier: AGPL-3.0-or-later

mod board_requests;
mod fields;

pub use board_requests::{
    ATTACHMENT_ADD, ATTACHMENT_BEGIN, ATTACHMENT_DELETE, ATTACHMENT_FINISH, ATTACHMENT_GET,
    ATTACHMENT_LIST, ATTACHMENT_PART, ATTACHMENT_PART_MAX_BYTES, ATTACHMENT_READ,
    AttachmentAddFields, AttachmentBeginFields, AttachmentDeleteFields, AttachmentFinishFields,
    AttachmentGetFields, AttachmentListFields, AttachmentPartFields, AttachmentReadFields,
    COMMENT_ADD, COMMENT_DELETE, COMMENT_EDIT, CREATE, CommentAddFields, CommentDeleteFields,
    CommentEditFields, CreateFields, DELETE, DeleteFields, GET, GetFields, LIST, MINE, MOVE,
    MoveFields, UPDATE, UpdateFields, refuse_unknown_fields,
};
pub use fields::Fields;
