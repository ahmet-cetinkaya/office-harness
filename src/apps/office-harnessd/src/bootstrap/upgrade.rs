// SPDX-License-Identifier: AGPL-3.0-or-later

//! The upgrade of an office database that an older version made (0122): a
//! checked copy first, then every change of every module in one transaction.

use rusqlite::{Connection, OpenFlags};

use super::migrations::{apply_scripts, refuse_newer, stored_version, version_of};
use super::{CopyPlace, LEDGERS, Ledger, ServerLog, StartupError};
use crate::config::Config;

/// What a start finds in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfficeState {
    /// No module has tables yet.
    New,
    Current,
    /// An older version made it, so this version must change its structure.
    Behind,
}

/// Compares every ledger with the scripts that this server knows. It writes
/// nothing.
///
/// # Errors
/// `DatabaseTooNew` when a module is ahead of its scripts, or `Database`.
pub fn look_at_office(
    connection: &Connection,
    ledgers: &[Ledger],
) -> Result<OfficeState, StartupError> {
    let mut is_new = true;
    let mut is_behind = false;
    for ledger in ledgers {
        let found = stored_version(connection, ledger.table)?;
        refuse_newer(ledger.table, found, ledger.scripts)?;
        is_new &= found == 0;
        is_behind |= found < version_of(ledger.scripts.len());
    }
    Ok(match (is_new, is_behind) {
        (true, _) => OfficeState::New,
        (false, true) => OfficeState::Behind,
        (false, false) => OfficeState::Current,
    })
}

/// True while the office of `config` needs a change of its structure before
/// this version can serve it. It also finds an office whose private files did
/// not move yet, or not all of them. It changes no record.
///
/// # Errors
/// The database cannot be read, or a newer version made it.
pub fn upgrade_waits(config: &Config) -> Result<bool, StartupError> {
    let old_place = config.with_layout_of_unmoved_files().database_path();
    let database = if old_place.try_exists()? {
        old_place
    } else {
        Config::at(config.data_folder.clone()).database_path()
    };
    if !database.try_exists()? {
        return Ok(false);
    }
    let connection = Connection::open_with_flags(
        &database,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    Ok(look_at_office(&connection, &LEDGERS)? == OfficeState::Behind)
}

/// Brings the office to this version. An office that an older version made is
/// copied first, and the copy is checked before the first change. All changes
/// are made, or none.
///
/// # Errors
/// `CopyBeforeUpgrade` when there is no checked copy, `Upgrade` when a change
/// failed, and `DatabaseTooNew` before anything is written.
pub fn upgrade_office(
    connection: &mut Connection,
    ledgers: &[Ledger],
    place: &CopyPlace,
    log: &ServerLog,
) -> Result<(), StartupError> {
    match look_at_office(connection, ledgers)? {
        OfficeState::Current => return Ok(()),
        OfficeState::New => return migrate_all(connection, ledgers),
        OfficeState::Behind => {}
    }
    let copy =
        place
            .save(connection, ledgers, log)
            .map_err(|reason| StartupError::CopyBeforeUpgrade {
                folder: place.folder().to_path_buf(),
                reason,
            })?;
    migrate_all(connection, ledgers).map_err(|source| StartupError::Upgrade {
        folder: place.folder().to_path_buf(),
        source: Box::new(source),
    })?;
    let kept = place.finish(&copy, log);
    log.info(&format!(
        "the office was upgraded; the copy from before is {}",
        kept.display()
    ));
    Ok(())
}

/// Runs the scripts of every module that did not run yet, in one transaction.
///
/// # Errors
/// The first script or check that fails; nothing is changed then.
pub fn migrate_all(connection: &mut Connection, ledgers: &[Ledger]) -> Result<(), StartupError> {
    let transaction = connection.transaction()?;
    for ledger in ledgers {
        apply_scripts(&transaction, ledger.table, ledger.scripts, ledger.checks)?;
    }
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
#[path = "upgrade.tests.rs"]
mod tests;
