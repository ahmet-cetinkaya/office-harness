// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_infrastructure::persistence::PreMigrationCheck;
use rusqlite::{Connection, Transaction, params};

use super::StartupError;

/// The tables of one module: its ledger table, its scripts in order (script
/// `n` is version `n`), and the checks that run before some of them.
#[derive(Debug, Clone, Copy)]
pub struct Ledger {
    pub table: &'static str,
    pub scripts: &'static [&'static str],
    pub checks: &'static [PreMigrationCheck],
}

/// Brings one module's tables forward in one transaction, so a failure leaves
/// the previous version. The start of the server brings all modules forward
/// together (`upgrade_office`).
/// Returns how many scripts ran; a database that is current runs none.
///
/// # Errors
/// As `apply_scripts`.
pub fn run_migrations(
    connection: &mut Connection,
    ledger_table: &str,
    scripts: &[&str],
    checks: &[PreMigrationCheck],
) -> Result<usize, StartupError> {
    let transaction = connection.transaction()?;
    let count = apply_scripts(&transaction, ledger_table, scripts, checks)?;
    transaction.commit()?;
    Ok(count)
}

/// Runs the scripts of one module that did not run yet, inside the
/// transaction of the caller, and records each version in the ledger table.
/// Each `checks` entry runs before any pending script, while the ledger is
/// below the version it guards, so a hand-edited database fails with a clear
/// message and no data changes.
///
/// # Errors
/// `Migration` when a script fails, `PreMigrationCheck` when a check rejects
/// the data, `DatabaseTooNew` when the ledger is ahead of `scripts`, and
/// `InvalidLedgerName` for a name that is not plain lower-case letters and
/// underscores.
pub(super) fn apply_scripts(
    transaction: &Transaction<'_>,
    ledger_table: &str,
    scripts: &[&str],
    checks: &[PreMigrationCheck],
) -> Result<usize, StartupError> {
    let applied = stored_version(transaction, ledger_table)?;
    refuse_newer(ledger_table, applied, scripts)?;
    transaction.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {ledger_table} (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL DEFAULT (unixepoch('subsec') * 1000)
        )"
    ))?;
    let supported = version_of(scripts.len());
    for &(guarded_version, check) in checks {
        if applied < guarded_version && guarded_version <= supported {
            check(transaction).map_err(|message| StartupError::PreMigrationCheck {
                ledger: ledger_table.to_owned(),
                version: guarded_version,
                message,
            })?;
        }
    }
    let already_applied = usize::try_from(applied).unwrap_or(scripts.len());
    for (index, script) in scripts.iter().enumerate().skip(already_applied) {
        let version = version_of(index + 1);
        apply_script(transaction, ledger_table, version, script).map_err(|source| {
            StartupError::Migration {
                ledger: ledger_table.to_owned(),
                version,
                source,
            }
        })?;
    }
    Ok(scripts.len() - already_applied)
}

/// The version of a module in this database, 0 when its ledger table does not
/// exist. It writes nothing.
///
/// # Errors
/// `InvalidLedgerName`, or `Database` when the ledger cannot be read.
pub(super) fn stored_version(
    connection: &Connection,
    ledger_table: &str,
) -> Result<i64, StartupError> {
    if !is_plain_table_name(ledger_table) {
        return Err(StartupError::InvalidLedgerName(ledger_table.to_owned()));
    }
    if !connection.table_exists(None, ledger_table)? {
        return Ok(0);
    }
    Ok(connection.query_row(
        &format!("SELECT COALESCE(MAX(version), 0) FROM {ledger_table}"),
        [],
        |row| row.get(0),
    )?)
}

/// # Errors
/// `DatabaseTooNew` when `found` is above the scripts that this server knows.
pub(super) fn refuse_newer(
    ledger_table: &str,
    found: i64,
    scripts: &[&str],
) -> Result<(), StartupError> {
    let supported = version_of(scripts.len());
    if found > supported {
        return Err(StartupError::DatabaseTooNew {
            ledger: ledger_table.to_owned(),
            found,
            supported,
        });
    }
    Ok(())
}

pub(super) fn version_of(script_count: usize) -> i64 {
    i64::try_from(script_count).unwrap_or(i64::MAX)
}

fn is_plain_table_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_')
}

fn apply_script(
    transaction: &Transaction<'_>,
    ledger_table: &str,
    version: i64,
    script: &str,
) -> rusqlite::Result<()> {
    transaction.execute_batch(script)?;
    transaction.execute(
        &format!("INSERT INTO {ledger_table} (version) VALUES (?1)"),
        params![version],
    )?;
    Ok(())
}
