// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

/// A link field: `null`, `{"ref": ".."}`, or `{"not_carried": ".."}` (the
/// name that the office showed for something the file does not carry).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Option<LinkForm>", into = "Option<LinkForm>")]
pub enum Link {
    None,
    Ref(String),
    NotCarried(String),
}

impl Link {
    /// The ref this link names, when it names one.
    #[must_use]
    pub fn reference(&self) -> Option<&str> {
        match self {
            Self::Ref(reference) => Some(reference),
            Self::None | Self::NotCarried(_) => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LinkForm {
    Ref(String),
    NotCarried(String),
}

impl From<Option<LinkForm>> for Link {
    fn from(form: Option<LinkForm>) -> Self {
        match form {
            None => Self::None,
            Some(LinkForm::Ref(reference)) => Self::Ref(reference),
            Some(LinkForm::NotCarried(name)) => Self::NotCarried(name),
        }
    }
}

impl From<Link> for Option<LinkForm> {
    fn from(link: Link) -> Self {
        match link {
            Link::None => None,
            Link::Ref(reference) => Some(LinkForm::Ref(reference)),
            Link::NotCarried(name) => Some(LinkForm::NotCarried(name)),
        }
    }
}
