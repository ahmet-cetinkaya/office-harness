// SPDX-License-Identifier: AGPL-3.0-or-later

//! Card rows to the `cards` records of the export file, and back.

use backup_domain::{Card, CardColumn};
use board_infrastructure::persistence::backup_store::{
    BoardBackupRows, CardBackupRow, new_card_id,
};

use super::{ExportRefs, ImportIds};

/// The records in board order. A project that the file does not carry has no
/// link; an assignee that it does not carry keeps the name the card kept.
#[must_use]
pub fn export_cards(rows: &BoardBackupRows, refs: &ExportRefs) -> Vec<Card> {
    rows.cards
        .iter()
        .map(|row| Card {
            title: row.title.clone(),
            note: row.note.clone(),
            column: record_column(&row.status),
            order: row.order,
            project: row
                .project_id
                .as_ref()
                .and_then(|project_id| refs.projects.get(project_id))
                .cloned(),
            assignee: refs.agent_link(row.assignee_id.as_deref(), row.kept_agent_name.as_deref()),
        })
        .collect()
}

/// The rows with fresh ids and the new ids of their links. An assignee that
/// the file does not carry comes in with no assignee (FR-006).
#[must_use]
pub fn import_cards(records: &[Card], ids: &ImportIds) -> BoardBackupRows {
    BoardBackupRows {
        cards: records
            .iter()
            .map(|record| CardBackupRow {
                id: new_card_id(),
                title: record.title.clone(),
                note: record.note.clone(),
                status: stored_column(record.column).to_owned(),
                order: record.order,
                project_id: record
                    .project
                    .as_ref()
                    .and_then(|reference| ids.projects.get(reference))
                    .cloned(),
                assignee_id: record
                    .assignee
                    .reference()
                    .and_then(|reference| ids.agents.get(reference))
                    .cloned(),
                kept_agent_name: None,
            })
            .collect(),
    }
}

/// The column check of the table limits `status` to these four texts.
fn record_column(status: &str) -> CardColumn {
    match status {
        "doing" => CardColumn::Doing,
        "blocked" => CardColumn::Blocked,
        "done" => CardColumn::Done,
        _ => CardColumn::Todo,
    }
}

const fn stored_column(column: CardColumn) -> &'static str {
    match column {
        CardColumn::Todo => "todo",
        CardColumn::Doing => "doing",
        CardColumn::Blocked => "blocked",
        CardColumn::Done => "done",
    }
}

#[cfg(test)]
#[path = "cards.tests.rs"]
mod tests;
