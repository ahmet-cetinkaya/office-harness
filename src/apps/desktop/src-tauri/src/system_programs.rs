// SPDX-License-Identifier: AGPL-3.0-or-later

//! Starts programs of the person's system: the browser, the mail and PDF
//! programs, and the code editor. From an `AppImage` they start without the
//! variables that point at its own libraries, because these do not fit them,
//! and always without the variable for the file dialogs of the app.

use std::ffi::{OsStr, OsString};
use std::io;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use app_image::AppImage;

use crate::server_process::detach;

/// How long a launcher of a Linux desktop is watched for a failure. A browser
/// that cannot load its libraries ends after some hundred milliseconds, and
/// the launcher ends with it.
const FAILURE_WINDOW: Duration = Duration::from_secs(2);
const FAILURE_POLL: Duration = Duration::from_millis(20);

/// Opens an address or a file with the default program for it, without
/// waiting for that program to close.
///
/// # Errors
/// The reason of the first launcher that failed, when no launcher of the
/// system opened the target.
pub fn open_with_default_program(target: impl AsRef<OsStr>) -> io::Result<()> {
    let changes = changes_for_outside();
    if !changes.is_empty() {
        open_with_changes(open::commands(target), &changes)
    } else if cfg!(target_os = "linux") {
        open::that_detached_with_timeout(target, FAILURE_WINDOW)
    } else {
        open::that_detached(target)
    }
}

/// What must change in the environment of this process for a program of the
/// person: a new value, or `None` to remove the variable.
fn changes_for_outside() -> Vec<(OsString, Option<OsString>)> {
    #[cfg_attr(not(target_os = "linux"), expect(unused_mut))]
    let mut changes = AppImage::of_this_process().map_or_else(Vec::new, |app_image| {
        app_image.changes_for_outside(std::env::vars_os())
    });
    #[cfg(target_os = "linux")]
    if crate::file_dialogs::is_set_by_app() {
        changes.push((crate::file_dialogs::PORTAL_VARIABLE.into(), None));
    }
    changes
}

/// Gives the program the environment that it would have without this app and
/// the `AppImage` that it runs from, if there is one.
pub fn leave_app(command: &mut Command) {
    let changes = changes_for_outside();
    if !changes.is_empty() {
        leave(command, &changes);
    }
}

/// Gives the program this environment and the home folder as its current one:
/// that of the app lies in the `AppImage` and is gone when the app has closed.
fn leave(command: &mut Command, changes: &[(OsString, Option<OsString>)]) {
    if let Some(home) = std::env::home_dir().filter(|home| home.is_dir()) {
        command.current_dir(home);
    }
    for (name, value) in changes {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
}

/// What `open::that_detached_with_timeout` does, which takes no environment.
fn open_with_changes(
    launchers: Vec<Command>,
    changes: &[(OsString, Option<OsString>)],
) -> io::Result<()> {
    let mut first_failure = None;
    for mut launcher in launchers {
        leave(&mut launcher, changes);
        match start_launcher(&mut launcher) {
            Ok(()) => return Ok(()),
            // A launcher that is not installed says less than one that failed.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => first_failure = first_failure.or(Some(error)),
        }
    }
    Err(first_failure.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "the system has no program that opens it, such as xdg-open",
        )
    }))
}

fn start_launcher(launcher: &mut Command) -> io::Result<()> {
    launcher
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach(launcher);
    let mut child = launcher.spawn()?;
    match status_within(&mut child, FAILURE_WINDOW)? {
        Some(status) if !status.success() => Err(io::Error::other(format!(
            "{} failed with {status}",
            launcher.get_program().to_string_lossy()
        ))),
        Some(_) => Ok(()),
        None => {
            // Collects the exit status later, so no zombie process stays.
            thread::spawn(move || child.wait());
            Ok(())
        }
    }
}

fn status_within(child: &mut Child, limit: Duration) -> io::Result<Option<ExitStatus>> {
    let end = Instant::now() + limit;
    loop {
        let status = child.try_wait()?;
        if status.is_some() || Instant::now() >= end {
            return Ok(status);
        }
        thread::sleep(FAILURE_POLL);
    }
}

#[cfg(test)]
#[path = "system_programs.tests.rs"]
mod tests;
