// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared pieces of the rules: the record name of a refusal and the check
//! that no two names of one kind are the same.

use std::collections::HashMap;

use backup_domain::Refusal;

/// The record text of a refusal: `agents[3]`.
#[must_use]
pub fn record_of(section: &str, index: usize) -> String {
    format!("{section}[{index}]")
}

/// Refuses the second of two records whose name keys are equal. The key is
/// the one that the module's own store compares (lower case, or NFC then
/// lower case for schedules), and the refusal names the first record by its
/// place, never by its name.
pub struct UniqueNames {
    section: &'static str,
    first_index_of_key: HashMap<String, usize>,
}

impl UniqueNames {
    #[must_use]
    pub fn new(section: &'static str) -> Self {
        Self {
            section,
            first_index_of_key: HashMap::new(),
        }
    }

    /// # Errors
    /// A `Refusal` when an earlier record has the same key.
    pub fn add(&mut self, index: usize, key: String) -> Result<(), Refusal> {
        match self.first_index_of_key.insert(key, index) {
            Some(first) => Err(Refusal::new(
                record_of(self.section, index),
                "name",
                format!(
                    "same name as {} when case is ignored",
                    record_of(self.section, first)
                ),
            )),
            None => Ok(()),
        }
    }
}
