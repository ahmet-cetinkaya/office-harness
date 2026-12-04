// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};

/// The body of a request, read field by field so that every failure names the
/// field.
pub struct Fields<'a>(pub &'a Map<String, Value>);

impl Fields<'_> {
    /// # Errors
    /// The field is missing or is not text.
    pub fn required_text(&self, name: &str) -> Result<String, String> {
        self.optional_text(name)?
            .ok_or_else(|| format!("{name} is required"))
    }

    /// # Errors
    /// The field is present but is not text. A `null` counts as absent.
    pub fn optional_text(&self, name: &str) -> Result<Option<String>, String> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(format!("{name} must be text")),
        }
    }

    /// # Errors
    /// The field is missing or is not true or false.
    pub fn required_bool(&self, name: &str) -> Result<bool, String> {
        match self.0.get(name) {
            Some(Value::Bool(flag)) => Ok(*flag),
            _ => Err(format!("{name} must be true or false")),
        }
    }

    /// # Errors
    /// The field is present but is not true or false. A `null` counts as
    /// absent.
    pub fn optional_bool(&self, name: &str) -> Result<Option<bool>, String> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(flag)) => Ok(Some(*flag)),
            Some(_) => Err(format!("{name} must be true or false")),
        }
    }

    /// # Errors
    /// The field is present but is not a whole number that fits 32 bits. A
    /// `null` counts as absent.
    pub fn optional_u32(&self, name: &str) -> Result<Option<u32>, String> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .as_u64()
                .and_then(|number| u32::try_from(number).ok())
                .map(Some)
                .ok_or_else(|| format!("{name} must be a whole number")),
        }
    }

    /// # Errors
    /// The field is missing or is not an object.
    pub fn required_object(&self, name: &str) -> Result<&Map<String, Value>, String> {
        match self.0.get(name) {
            Some(Value::Object(fields)) => Ok(fields),
            _ => Err(format!("{name} must be an object")),
        }
    }
}
