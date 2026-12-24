// SPDX-License-Identifier: AGPL-3.0-or-later

/// What the person's window got of a kept document (0107/FR-012).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeenCopy {
    /// The last part was read. The fingerprint is that of the shown content.
    Loaded { fingerprint: String },
    /// The window asked for the document and its file was gone.
    Missing,
    /// No window read it to its end since the office started.
    NotOpened,
}

impl SeenCopy {
    /// The text that the action record names it with.
    #[must_use]
    pub fn mark(&self) -> &str {
        match self {
            Self::Loaded { fingerprint } => fingerprint,
            Self::Missing => "missing",
            Self::NotOpened => "not opened",
        }
    }
}
