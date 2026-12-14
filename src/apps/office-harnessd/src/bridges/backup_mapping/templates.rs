// SPDX-License-Identifier: AGPL-3.0-or-later

//! Template rows to the `templates` records of the export file, and back.

use backup_domain::{Template, TemplateKind as RecordKind};
use template_domain::TemplateKind as StoredKind;
use template_infrastructure::persistence::backup_store::{
    TemplateBackupRow, TemplateBackupRows, new_template_id,
};

/// The records, in the order of the rows. The store already emptied every
/// environment value, so no value reaches the file.
#[must_use]
pub fn export_templates(rows: &TemplateBackupRows) -> Vec<Template> {
    rows.templates
        .iter()
        .map(|row| Template {
            kind: record_kind(row.kind),
            name: row.name.clone(),
            body: row.body.clone(),
        })
        .collect()
}

/// The rows with fresh ids. The file keeps no save time, so every template
/// gets the import time as its last save.
#[must_use]
pub fn import_templates(records: &[Template], imported_at: i64) -> TemplateBackupRows {
    TemplateBackupRows {
        templates: records
            .iter()
            .map(|record| TemplateBackupRow {
                id: new_template_id(),
                name: record.name.clone(),
                kind: stored_kind(record.kind),
                body: record.body.clone(),
                updated_at: imported_at,
            })
            .collect(),
        environment_values_emptied: 0,
    }
}

const fn record_kind(kind: StoredKind) -> RecordKind {
    match kind {
        StoredKind::Agent => RecordKind::Agent,
        StoredKind::Team => RecordKind::Team,
    }
}

const fn stored_kind(kind: RecordKind) -> StoredKind {
    match kind {
        RecordKind::Agent => StoredKind::Agent,
        RecordKind::Team => StoredKind::Team,
    }
}

#[cfg(test)]
#[path = "templates.tests.rs"]
mod tests;
