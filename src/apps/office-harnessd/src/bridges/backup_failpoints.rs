// SPDX-License-Identifier: AGPL-3.0-or-later

//! Failpoints of the office backup for the crash tests (0061 SC-006). With
//! the feature `backup-failpoints` off, which is every default and release
//! build, each function here does nothing. With it on, a test sets an
//! environment variable on the server process:
//!
//! - `OFFICE_HARNESS_IMPORT_ABORT_AFTER=N` aborts the process after the Nth
//!   row that the import transaction writes;
//! - `OFFICE_HARNESS_IMPORT_ABORT_AFTER_COMMIT` (any value) aborts it right
//!   after the commit;
//! - `OFFICE_HARNESS_EXPORT_PAUSE_FILE=<path>` keeps the export read holding
//!   the connection lock, after its reads, until the file `<path>` exists.
//!   The hook creates `<path>.holding` when it starts to wait.

#[cfg(all(feature = "backup-failpoints", not(debug_assertions)))]
compile_error!("backup-failpoints is a test-only feature; never build it into a release binary");

#[cfg(not(feature = "backup-failpoints"))]
pub(super) use disabled::{
    abort_after_commit, arm_import_abort, disarm_import_abort, pause_export_read,
};
#[cfg(feature = "backup-failpoints")]
pub(super) use enabled::{
    abort_after_commit, arm_import_abort, disarm_import_abort, pause_export_read,
};

#[cfg(feature = "backup-failpoints")]
mod enabled {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use rusqlite::Connection;

    const ABORT_AFTER_VARIABLE: &str = "OFFICE_HARNESS_IMPORT_ABORT_AFTER";
    const ABORT_AFTER_COMMIT_VARIABLE: &str = "OFFICE_HARNESS_IMPORT_ABORT_AFTER_COMMIT";
    const PAUSE_FILE_VARIABLE: &str = "OFFICE_HARNESS_EXPORT_PAUSE_FILE";
    const HOLDING_SUFFIX: &str = ".holding";
    const POLL: Duration = Duration::from_millis(20);

    static ROWS_WRITTEN: AtomicU64 = AtomicU64::new(0);

    /// Counts each row that the connection writes from now on, and aborts the
    /// process at the Nth. The row count is the one choke point that every
    /// store write passes through, whatever statement made the row.
    pub(in super::super) fn arm_import_abort(connection: &mut Connection) {
        let Some(limit) = std::env::var(ABORT_AFTER_VARIABLE)
            .ok()
            .and_then(|text| text.parse::<u64>().ok())
        else {
            return;
        };
        ROWS_WRITTEN.store(0, Ordering::SeqCst);
        let armed =
            connection.update_hook(Some(move |_action, _database: &str, _table: &str, _row| {
                if ROWS_WRITTEN.fetch_add(1, Ordering::SeqCst) + 1 >= limit {
                    std::process::abort();
                }
            }));
        // A hook that cannot be set would let the import pass unchecked, and
        // a test that expects an abort must not read that as a pass.
        assert!(armed.is_ok(), "the abort hook could not be set");
    }

    pub(in super::super) fn disarm_import_abort(connection: &mut Connection) {
        if std::env::var_os(ABORT_AFTER_VARIABLE).is_some() {
            let _ = connection.update_hook(None::<fn(_, &str, &str, i64)>);
        }
    }

    pub(in super::super) fn abort_after_commit() {
        if std::env::var_os(ABORT_AFTER_COMMIT_VARIABLE).is_some() {
            std::process::abort();
        }
    }

    pub(in super::super) fn pause_export_read() {
        let Some(release) = std::env::var_os(PAUSE_FILE_VARIABLE).map(PathBuf::from) else {
            return;
        };
        let mut holding = release.clone().into_os_string();
        holding.push(HOLDING_SUFFIX);
        let _ = std::fs::write(Path::new(&holding), b"");
        while !release.exists() {
            std::thread::sleep(POLL);
        }
    }
}

#[cfg(not(feature = "backup-failpoints"))]
mod disabled {
    use rusqlite::Connection;

    pub(in super::super) fn arm_import_abort(_connection: &mut Connection) {}

    pub(in super::super) fn disarm_import_abort(_connection: &mut Connection) {}

    pub(in super::super) fn abort_after_commit() {}

    pub(in super::super) fn pause_export_read() {}
}
