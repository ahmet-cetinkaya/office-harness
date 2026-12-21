// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

/// The rule that a file broke when it was offered as an attachment. Nothing
/// of a file that breaks a rule is kept.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
pub enum AttachmentRule {
    #[error("the name must not be blank")]
    NameBlank,
    #[error("the name must have at most {max} characters")]
    NameTooLong { max: usize },
    #[error("the type of the file is not allowed")]
    TypeNotAllowed,
    #[error("the content of the file is not the type that its name says")]
    ContentNotOfType,
    #[error("the file is larger than {max} bytes")]
    TooLarge { max: u64 },
    #[error("the file does not have the size that was announced")]
    SizeMismatch,
    #[error("the card already has {cap} attachments")]
    CardFull { cap: u32 },
    #[error("the office already keeps {max} bytes of attachments")]
    OfficeFull { max: u64 },
}
