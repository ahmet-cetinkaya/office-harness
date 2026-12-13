// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::commands::update_definition::DefinitionError;
use agent_application::common::errors::ApplicationError;
use agent_domain::entities::FieldFailure;
use serde_json::{Value, json};
use wire::ErrorCode;

/// The `refused` reason of a request that reaches an archived agent.
const ARCHIVED_REASON: &str = "archived";
/// The `refused` reason of a delete of an active agent that is not a temp.
const NOT_ARCHIVED_REASON: &str = "not_archived";

/// A failed request: the wire code, a message that names the field or entry,
/// the failing fields of an `invalid` answer when the request names them,
/// and the disk failure text when the disk is at fault.
#[derive(Debug, PartialEq, Eq)]
pub struct HandlerError {
    pub code: ErrorCode,
    pub message: String,
    /// The failing fields of an `invalid` or `refused` answer.
    pub fields: Option<Value>,
    pub disk_failure: Option<String>,
}

impl HandlerError {
    #[must_use]
    pub fn invalid(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Invalid,
            message: message.into(),
            fields: None,
            disk_failure: None,
        }
    }

    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::NotFound,
            message: message.into(),
            fields: None,
            disk_failure: None,
        }
    }

    #[must_use]
    pub fn with_code(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fields: None,
            disk_failure: None,
        }
    }
}

impl From<ApplicationError> for HandlerError {
    fn from(error: ApplicationError) -> Self {
        let message = error.to_string();
        let fields = matches!(error, ApplicationError::Archived(_))
            .then(|| json!({ "reason": ARCHIVED_REASON }));
        let (code, disk_failure) = match error {
            ApplicationError::Invalid(_) => (ErrorCode::Invalid, None),
            ApplicationError::NotFound(_) => (ErrorCode::NotFound, None),
            ApplicationError::Conflict(_) => (ErrorCode::Conflict, None),
            ApplicationError::Refused(_) | ApplicationError::Archived(_) => {
                (ErrorCode::Refused, None)
            }
            ApplicationError::Internal(_) => (ErrorCode::Internal, None),
            ApplicationError::Storage {
                is_disk_failure, ..
            } => (
                ErrorCode::Internal,
                is_disk_failure.then(|| message.clone()),
            ),
        };
        Self {
            code,
            message,
            fields,
            disk_failure,
        }
    }
}

impl From<DefinitionError> for HandlerError {
    fn from(error: DefinitionError) -> Self {
        match error {
            DefinitionError::Invalid(failures) => Self::with_fields(ErrorCode::Invalid, &failures),
            DefinitionError::Refused(failures) => Self::with_fields(ErrorCode::Refused, &failures),
            DefinitionError::Failed(error) => error.into(),
        }
    }
}

impl HandlerError {
    /// The one refusal of a permanent delete that reaches an active agent
    /// that is no temp, whichever check finds it (0044 D9).
    #[must_use]
    pub fn not_archived(message: impl Into<String>) -> Self {
        Self {
            fields: Some(json!({ "reason": NOT_ARCHIVED_REASON })),
            ..Self::with_code(ErrorCode::Refused, message)
        }
    }

    /// An answer that names each failing field with its rule and reason.
    fn with_fields(code: ErrorCode, failures: &[FieldFailure]) -> Self {
        let message = failures
            .iter()
            .map(|failure| format!("{}: {}", failure.field.as_str(), failure.message))
            .collect::<Vec<_>>()
            .join("; ");
        let fields = failures
            .iter()
            .map(|failure| {
                json!({
                    "field": failure.field.as_str(),
                    "rule": failure.rule.as_str(),
                    "message": failure.message,
                })
            })
            .collect();
        Self {
            fields: Some(Value::Array(fields)),
            ..Self::with_code(code, message)
        }
    }
}
