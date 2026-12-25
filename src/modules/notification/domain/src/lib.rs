// SPDX-License-Identifier: AGPL-3.0-or-later

//! Notification module domain: one row per event that the user must see.
//! No I/O.

mod entities;
mod enums;
mod errors;
mod value_objects;

pub use entities::{
    AfterSubmit, AnswerState, ConfirmationAction, ConfirmationItem, ConfirmationState,
    ConfirmationTargetKind, DocumentFormat, ItemAnswer, ItemDocument, ItemReport, NeedsYouItem,
    Notification, REASON_CUT_OFF, REASON_LOST_AT_START, order, record_event, record_report,
};
pub use enums::NotificationEvent;
pub use errors::NotificationError;
pub use value_objects::{AttentionEvent, AttentionKind, NotificationId};
