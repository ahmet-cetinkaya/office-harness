// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_application::common::errors::MemoryApplicationError;
use memory_domain::MemoryField;
use serde_json::json;
use wire::{ErrorCode, Response};

use super::StorageFailure;

/// Why a request of the person was not done.
pub(super) enum PersonRefusal {
    Unknown,
    /// The fields of the request, by name.
    Request(String),
    Memory(MemoryApplicationError),
}

impl PersonRefusal {
    /// A broken rule of a field names it, and `conflict` tells the window to
    /// read the entry again (0101 contract).
    pub fn answer_to(&self, request_id: u32) -> Response {
        let message = self.to_string();
        let fields = self.broken_field().map(
            |(field, rule)| json!([{"field": field.as_str(), "rule": rule, "message": message}]),
        );
        Response::failure_with_fields(request_id, self.code(), message, fields)
    }

    const fn code(&self) -> ErrorCode {
        use MemoryApplicationError as Error;
        match self {
            Self::Unknown | Self::Memory(Error::NotFound) => ErrorCode::NotFound,
            Self::Memory(
                Error::VersionChanged { .. }
                | Error::NotActive
                | Error::NotRestorable
                | Error::NotWaiting
                | Error::ProposalOutdated,
            ) => ErrorCode::Conflict,
            Self::Memory(Error::Storage { .. }) => ErrorCode::Internal,
            Self::Request(_) | Self::Memory(_) => ErrorCode::Invalid,
        }
    }

    const fn broken_field(&self) -> Option<(MemoryField, &'static str)> {
        match self {
            Self::Memory(MemoryApplicationError::Invalid(rule)) => {
                Some((rule.field(), rule.as_str()))
            }
            Self::Memory(MemoryApplicationError::TitleTaken { .. }) => {
                Some((MemoryField::Title, "duplicate"))
            }
            _ => None,
        }
    }

    pub fn storage_failure(self) -> Option<StorageFailure> {
        match self {
            Self::Memory(error) => StorageFailure::of(error),
            Self::Unknown | Self::Request(_) => None,
        }
    }
}

impl std::fmt::Display for PersonRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown => formatter.write_str("unknown memory request"),
            Self::Request(reason) => formatter.write_str(reason),
            Self::Memory(error) => write!(formatter, "{error}"),
        }
    }
}

impl From<String> for PersonRefusal {
    fn from(reason: String) -> Self {
        Self::Request(reason)
    }
}

impl From<MemoryApplicationError> for PersonRefusal {
    fn from(error: MemoryApplicationError) -> Self {
        Self::Memory(error)
    }
}
