// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every office rule that an import file is checked against, in the order of
//! the plan. The check reads the file's records only: no path, no store.

use backup_domain::{OfficeDocument, Refusal};

use super::{
    agents, cards, links, memory, projects, schedules, settings, tasks, teams, templates, tree,
};

/// # Errors
/// The `Refusal` of the first record that the office would refuse to create.
pub fn check_document(document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal> {
    projects::check(document)?;
    agents::check(document)?;
    tree::check(document)?;
    links::check(document)?;
    teams::check(document)?;
    templates::check(document)?;
    schedules::check(document, now_ms)?;
    cards::check(document)?;
    tasks::check(document)?;
    memory::check(document)?;
    settings::check(document)
}

#[cfg(test)]
#[path = "check.tests.rs"]
mod tests;
