// SPDX-License-Identifier: AGPL-3.0-or-later

//! The references message that the office types into an agent's CLI
//! (0091/FR-007): pure, the references come in, one line goes out.

mod message;

pub use message::{
    FileReference, MESSAGE_MAX_CHARS, MessageRefusal, ReferenceForm, ReferenceSide,
    ReferenceSource, references_message,
};
