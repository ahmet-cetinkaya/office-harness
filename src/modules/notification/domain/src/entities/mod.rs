// SPDX-License-Identifier: AGPL-3.0-or-later

mod confirmation_item;
mod item_answer;
mod item_document;
mod needs_you_item;
mod notification;
mod wire_words;

pub use confirmation_item::{
    ConfirmationAction, ConfirmationItem, ConfirmationState, ConfirmationTargetKind,
};
pub use item_answer::{AfterSubmit, AnswerState, ItemAnswer, REASON_CUT_OFF, REASON_LOST_AT_START};
pub use item_document::{DocumentFormat, ItemDocument};
pub use needs_you_item::{ItemReport, NeedsYouItem, order, record_event, record_report};
pub use notification::Notification;

#[cfg(test)]
#[path = "confirmation_item.tests.rs"]
mod confirmation_item_tests;
#[cfg(test)]
#[path = "needs_you_item.tests.rs"]
mod needs_you_item_tests;
#[cfg(test)]
#[path = "notification.tests.rs"]
mod tests;
