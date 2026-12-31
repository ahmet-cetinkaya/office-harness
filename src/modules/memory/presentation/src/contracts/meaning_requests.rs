// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::Reach;
use serde_json::Value;

use super::field_reading::{FieldMap, check_names, optional_text, required_text};

const MEANING_GET: &str = "memory.meaning.get";
const MEANING_MODELS: &str = "memory.meaning.models";
const MEANING_SET: &str = "memory.meaning.set";
const MEANING_CANCEL: &str = "memory.meaning.cancel";
const PREFIX: &str = "memory.meaning.";

/// A request of the person about the search by meaning (0120 contract).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeaningRequest {
    Get,
    /// The models of the programs of this computer, or at one address.
    Models {
        address: Option<String>,
    },
    SwitchOff,
    SwitchOn(WantedModel),
    /// Ends a switch on that still waits for the model program.
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedModel {
    pub address: String,
    pub model: String,
    pub confirmed_reach: Reach,
}

impl MeaningRequest {
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind.starts_with(PREFIX)
    }

    /// `None` for an unknown kind.
    ///
    /// # Errors
    /// The field that is not as the contract says.
    #[must_use]
    pub fn read(kind: &str, fields: &FieldMap) -> Option<Result<Self, String>> {
        match kind {
            MEANING_GET => Some(check_names(fields, &[]).map(|()| Self::Get)),
            MEANING_MODELS => Some(read_models(fields)),
            MEANING_SET => Some(read_set(fields)),
            MEANING_CANCEL => Some(check_names(fields, &[]).map(|()| Self::Cancel)),
            _ => None,
        }
    }
}

fn read_models(fields: &FieldMap) -> Result<MeaningRequest, String> {
    check_names(fields, &["address"])?;
    Ok(MeaningRequest::Models {
        address: optional_text(fields, "address")?,
    })
}

fn read_set(fields: &FieldMap) -> Result<MeaningRequest, String> {
    match fields.get("enabled") {
        Some(Value::Bool(false)) => {
            check_names(fields, &["enabled"])?;
            Ok(MeaningRequest::SwitchOff)
        }
        Some(Value::Bool(true)) => {
            check_names(fields, &["enabled", "address", "model", "confirmed_reach"])?;
            let reach = required_text(fields, "confirmed_reach")?;
            Ok(MeaningRequest::SwitchOn(WantedModel {
                address: required_text(fields, "address")?,
                model: required_text(fields, "model")?,
                confirmed_reach: Reach::from_text(&reach).ok_or_else(|| {
                    "confirmed_reach must be this_computer or private_network".to_owned()
                })?,
            }))
        }
        _ => Err("enabled must be true or false".to_owned()),
    }
}
