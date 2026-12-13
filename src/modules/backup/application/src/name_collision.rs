// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use backup_domain::OfficeDocument;
use icu_normalizer::ComposingNormalizerBorrowed;

use crate::error::BackupError;

/// Finds the first two records of one kind whose names repeat ignoring case,
/// with the key rule of the office for each kind: lowercase for agents and
/// projects; NFC, then lowercase for schedules.
pub fn find(document: &OfficeDocument) -> Result<(), BackupError> {
    check_kind(
        "agents",
        document.agents.iter().map(|agent| agent.name.as_str()),
        lowercase,
    )?;
    check_kind(
        "projects",
        document
            .projects
            .iter()
            .map(|project| project.name.as_str()),
        lowercase,
    )?;
    check_kind(
        "schedules",
        document
            .schedules
            .iter()
            .map(|schedule| schedule.name.as_str()),
        composed_lowercase,
    )
}

fn lowercase(name: &str) -> String {
    name.to_lowercase()
}

fn composed_lowercase(name: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(name.trim())
        .to_lowercase()
}

fn check_kind<'a>(
    kind: &'static str,
    names: impl Iterator<Item = &'a str>,
    key_of: fn(&str) -> String,
) -> Result<(), BackupError> {
    let mut first_by_key: HashMap<String, &str> = HashMap::new();
    for name in names {
        if let Some(first) = first_by_key.insert(key_of(name), name) {
            return Err(BackupError::NameCollision {
                kind,
                first: first.to_owned(),
                second: name.to_owned(),
            });
        }
    }
    Ok(())
}
