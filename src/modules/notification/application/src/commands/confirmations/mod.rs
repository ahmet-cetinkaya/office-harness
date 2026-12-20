// SPDX-License-Identifier: AGPL-3.0-or-later

mod confirmation_service;

pub use confirmation_service::{
    ConfirmationService, MAX_OPEN_PER_ASKER, OpenError, OpenedItem, REASON_REPLACED,
    REASON_TOO_MANY_OPEN,
};

#[cfg(test)]
#[path = "confirmation_service.tests.rs"]
mod tests;
