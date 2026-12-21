// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// How many bytes from the start of a file decide its content type.
pub const SIGNATURE_BYTES: usize = 12;

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const JPEG_SIGNATURE: &[u8] = &[0xFF, 0xD8, 0xFF];
const GIF_SIGNATURES: [&[u8]; 2] = [b"GIF87a", b"GIF89a"];
const PDF_SIGNATURE: &[u8] = b"%PDF-";
const WEBP_CONTAINER: &[u8] = b"RIFF";
const WEBP_FORMAT: &[u8] = b"WEBP";
const WEBP_FORMAT_OFFSET: usize = 8;

/// The kinds of file that a card may keep. Images and PDF are also checked by
/// their first bytes; text and zip are not read beyond their name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentKind {
    Png,
    Jpeg,
    Gif,
    Webp,
    Pdf,
    Text,
    Zip,
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("attachment kind is not known: {0}")]
pub struct AttachmentKindError(String);

impl AttachmentKind {
    pub const ALL: [Self; 7] = [
        Self::Png,
        Self::Jpeg,
        Self::Gif,
        Self::Webp,
        Self::Pdf,
        Self::Text,
        Self::Zip,
    ];

    /// The kind as it is stored and sent.
    #[must_use]
    pub const fn as_text(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Gif => "gif",
            Self::Webp => "webp",
            Self::Pdf => "pdf",
            Self::Text => "text",
            Self::Zip => "zip",
        }
    }

    /// The kind that a file extension allows, whatever its case; `None` when
    /// the extension is not allowed.
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        let lower = extension.to_ascii_lowercase();
        match lower.as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "gif" => Some(Self::Gif),
            "webp" => Some(Self::Webp),
            "pdf" => Some(Self::Pdf),
            "zip" => Some(Self::Zip),
            "txt" | "md" | "log" | "csv" | "json" | "yaml" | "yml" | "toml" | "diff" | "patch" => {
                Some(Self::Text)
            }
            _ => None,
        }
    }

    /// True when the start of the file is what this kind starts with. The
    /// kinds that are not checked by content accept any start.
    #[must_use]
    pub fn content_matches(self, start: &[u8]) -> bool {
        match self {
            Self::Png => start.starts_with(PNG_SIGNATURE),
            Self::Jpeg => start.starts_with(JPEG_SIGNATURE),
            Self::Gif => GIF_SIGNATURES
                .iter()
                .any(|signature| start.starts_with(signature)),
            Self::Webp => {
                start.starts_with(WEBP_CONTAINER)
                    && start
                        .get(WEBP_FORMAT_OFFSET..)
                        .is_some_and(|rest| rest.starts_with(WEBP_FORMAT))
            }
            Self::Pdf => start.starts_with(PDF_SIGNATURE),
            Self::Text | Self::Zip => true,
        }
    }
}

impl fmt::Display for AttachmentKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_text())
    }
}

impl FromStr for AttachmentKind {
    type Err = AttachmentKindError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_text() == text)
            .ok_or_else(|| AttachmentKindError(text.to_owned()))
    }
}

#[cfg(test)]
#[path = "attachment_kind.tests.rs"]
mod tests;
