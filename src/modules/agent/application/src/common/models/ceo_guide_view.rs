// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

/// The CEO guide that the person saved, with the version of the default guide
/// that was current when it was saved (0073 D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCeoGuide {
    pub text: String,
    pub default_version: u32,
    pub saved_at: Timestamp,
}

/// Whether the guide in force is the one that comes with the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CeoGuideOrigin {
    Default,
    Custom,
}

impl CeoGuideOrigin {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Custom => "custom",
        }
    }
}

/// The CEO guide card of the Settings view: the guide in force and the
/// default. Both texts are redacted and in visible form, so the view never
/// shows a stored secret value (0073/FR-010).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CeoGuideView {
    pub source: CeoGuideOrigin,
    pub text: String,
    /// The characters of the guide in force, as stored.
    pub length: usize,
    pub saved_at: Option<Timestamp>,
    pub has_newer_default: bool,
    pub default_text: String,
}
