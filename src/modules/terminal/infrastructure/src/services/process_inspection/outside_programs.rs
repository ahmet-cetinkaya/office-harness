// SPDX-License-Identifier: AGPL-3.0-or-later

//! Looks for a program that the person runs beside the office. It reads the
//! command lines of the person's own processes and keeps none of them.

use std::ffi::OsString;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Whether a process of the same user, which this program did not start,
/// has a command line that `is_sought` takes. False when the processes
/// cannot be read.
#[must_use]
pub fn runs_outside_this_program(is_sought: impl Fn(&[OsString]) -> bool) -> bool {
    let Ok(mut system) = System::new() else {
        return false;
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cmd(UpdateKind::Always)
            .with_user(UpdateKind::Always),
    );
    let this_program = Pid::from_u32(std::process::id());
    let Some(user) = system
        .process(this_program)
        .and_then(|process| process.user_id())
    else {
        return false;
    };
    system.processes().iter().any(|(pid, process)| {
        process.user_id() == Some(user)
            && is_sought(process.cmd())
            && !is_below(&system, *pid, this_program)
    })
}

/// Whether `pid` is `ancestor` or one of its descendants. The walk takes no
/// more steps than there are processes, so a loop in the table ends it.
fn is_below(system: &System, pid: Pid, ancestor: Pid) -> bool {
    std::iter::successors(Some(pid), |current| system.process(*current)?.parent())
        .take(system.processes().len())
        .any(|current| current == ancestor)
}
