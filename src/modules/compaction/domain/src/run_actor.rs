// SPDX-License-Identifier: AGPL-3.0-or-later

/// Who asked for a run: the office for a rule run, the person for Compact now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunActor {
    Office,
    User,
}

impl RunActor {
    #[must_use]
    pub const fn as_stored(self) -> &'static str {
        match self {
            Self::Office => "office",
            Self::User => "user",
        }
    }

    #[must_use]
    pub fn from_stored(text: &str) -> Option<Self> {
        [Self::Office, Self::User]
            .into_iter()
            .find(|actor| actor.as_stored() == text)
    }
}
