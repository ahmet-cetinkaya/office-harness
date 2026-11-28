// SPDX-License-Identifier: AGPL-3.0-or-later

mod board_handlers;
mod handler_error;

pub use board_handlers::{BoardHandlers, Handled, REQUEST_PREFIX};
pub use handler_error::HandlerError;
