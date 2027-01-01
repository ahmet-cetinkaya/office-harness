# Design: 0122, a copy of the office before an upgrade

## Approach

One new file, `src/apps/office-harnessd/src/bootstrap/upgrade.rs`, owns the whole path: look, copy, check, change, tidy. `start_with` calls it in place of `migrate_all`, between `open_database` and the first use of the connection. The lock of the data folder is held since before the move of the private files, so no second server works on the same office.

Order of one start:

1. Read the version of each of the nine ledgers without writing. A ledger table that is missing counts as 0.
2. A ledger above its scripts refuses the start with `DatabaseTooNew`, before any write.
3. Nothing is behind: done. No folder is made or read (PB-5).
4. All ledgers are at 0: a new office. Go to 7 without a copy.
5. Write the copy, check it, and give it its name.
6. Remove the copies of earlier failed tries.
7. Run all scripts of all ledgers in one transaction.
8. Mark the copy as finished, and remove finished copies above two. An error here goes to the log only.

## Decisions

- **DD-1: The backup function of SQLite makes the copy.** It is the `backup` feature of the `rusqlite` version in use, so there is no new dependency. It reads through the open connection, write log included. `VACUUM INTO` was the other way: it may give new row numbers to tables without an integer key, and the office orders some rows by them. A plain file copy is out.
- **DD-2: One file.** The copy is set to the plain journal mode and closed before the check, so it needs no `-wal` or `-shm`. Each version sets the write log mode again when it opens the file.
- **DD-3: The check.** The closed copy is opened read-only. `integrity_check` must answer `ok`, and its nine ledger versions must equal those of the office. Then the file and its folder are synced.
- **DD-4: Place and name.** Folder `private/upgrade-copies/`, file `<UTC time>-before-<version>.db`, for example `20270214T091500Z-before-0.2.0.db`. While it is written it ends in `.partial`. Until its upgrade finished it ends in `.try.db`. The server touches only files of exactly these forms, and only in this folder. The folder is made with `create_private_dir_all` and opened with the checks of the private folder (no link, same user, mode 0700), the file with `create_new_private_file`.
- **DD-5: Failed or finished.** The commit and the rename are two steps, and the process can end between them. So at the next upgrade a `.try.db` file is judged by its content: when one of its ledgers is behind the office, its upgrade finished, and it gets its final name. When all are equal, the try failed, and it goes after the new copy passed its check.
- **DD-6: One transaction.** `run_migrations` keeps its signature for its tests and becomes a small wrapper around a function that works inside a transaction that it is given. The ledger tables are created inside it too. No script holds a `PRAGMA`, `VACUUM`, or transaction command. The nine calls of `migrate_all` become one list of ledgers, which steps 1, 2, 3, 7 and the check of the copy share.
- **DD-7: Errors and exit codes.** `StartupError::CopyBeforeUpgrade` ends with code 76, and `StartupError::Upgrade`, around the error of a script or of a check before a script, ends with 77. Both codes stand in the shared crate `wire`, beside the one for the login item. The text in the log names the reason, the folder, that nothing was changed, and that the version used before can still open the office.
- **DD-8: The app.** `start_server` reads the exit code that it already collects. 76 and 77 give `start_failed` with one fixed text each. Every other code keeps the text of today. "Restart server" ends in the same command, so it needs no work of its own. The view does not change.
- **DD-9: One try at login.** Only the systemd form of the login item starts a failed server again. Its rule `RestartPreventExitStatus` lists 75, 76, and 77.
- **DD-10: The rule is there before it is needed.** The login item names a new version only after that version registered itself, and `enable` writes the rule before it changes the login item. So an office registered by 0.1.0 starts 0.1.0 at login until then. One gap stays: a newer build of the same version replaces the copy and leaves the login item and its rule alone (0048). In that case the rule file is written again too, when the systemd form is on. systemd reads it at the next login.
- **DD-11: The old place.** When the private files could not move, step 5 fails with that reason.
- **DD-12: The move of the private files.** `is_office_entry` also accepts `upgrade-copies`, `before-update`, and `after-update`. They are not in the list of files that move.

## Risks

- **A script that only works in its own transaction.** The scripts of all nine ledgers run together for the first time. An office of each older ledger version goes through the new path in a test, and the result must equal the one of today.
- **Time.** The copy, its check, and the sync are measured with an office of 200 MB. The result goes into the pull request.
- **Windows.** An open file cannot be renamed. Each connection to the copy is closed first.

## Rejected

- A progress report to the app, a restore command, and a table that lists the copies.
- One transaction for each ledger: a failure in a later ledger would leave a half upgraded office.
