// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};

/// The body of a request, read field by field so that every failure names the
/// field.
pub struct Fields<'a>(pub &'a Map<String, Value>);

impl Fields<'_> {
    /// # Errors
    /// The field is missing or is not text.
    pub fn required_text(&self, name: &str) -> Result<String, String> {
        match self.0.get(name) {
            Some(Value::String(text)) => Ok(text.clone()),
            Some(Value::Null) | None => Err(format!("{name} is required")),
            Some(_) => Err(format!("{name} must be text")),
        }
    }

    /// # Errors
    /// The field is missing or is not a whole number.
    pub fn required_whole_number(&self, name: &str) -> Result<i64, String> {
        self.0
            .get(name)
            .and_then(Value::as_i64)
            .ok_or_else(|| format!("{name} must be a whole number"))
    }

    /// # Errors
    /// The field is missing, is not a whole number, or is negative.
    pub fn required_count(&self, name: &str) -> Result<u64, String> {
        self.0
            .get(name)
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("{name} must be a whole number that is not negative"))
    }

    /// A text that may be left out: `None` when it is absent.
    ///
    /// # Errors
    /// The field is present and is not text.
    pub fn optional_text(&self, name: &str) -> Result<Option<String>, String> {
        match self.0.get(name) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(format!("{name} must be text")),
        }
    }

    /// A link that may be left out or cleared: `None` when it is absent,
    /// `Some(None)` when it is `null`, `Some(Some(id))` when it is text.
    ///
    /// # Errors
    /// The field is present and is neither `null` nor text.
    pub fn optional_link(&self, name: &str) -> Result<Option<Option<String>>, String> {
        match self.0.get(name) {
            None => Ok(None),
            Some(Value::Null) => Ok(Some(None)),
            Some(Value::String(text)) => Ok(Some(Some(text.clone()))),
            Some(_) => Err(format!("{name} must be text or null")),
        }
    }
}
