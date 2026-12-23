// SPDX-License-Identifier: AGPL-3.0-or-later

//! The user namespaces of the shim: one where the user is root, for the
//! mounts, and one inside it that maps the real user back for the program.

use std::fs;

use nix::errno::Errno;
use nix::sched::{CloneFlags, unshare};

use crate::confine::cause::Cause;

const SETGROUPS_FILE: &str = "/proc/self/setgroups";
const USER_MAP_FILE: &str = "/proc/self/uid_map";
const GROUP_MAP_FILE: &str = "/proc/self/gid_map";
/// The system's limits of the namespaces that the shim makes.
const LIMIT_FILES: [&str; 3] = [
    "/proc/sys/user/max_user_namespaces",
    "/proc/sys/user/max_mnt_namespaces",
    "/proc/sys/user/max_pid_namespaces",
];

/// Enters new namespaces of the given kinds.
///
/// # Errors
/// The cause that names why the system refused.
pub fn enter(kinds: CloneFlags) -> Result<(), Cause> {
    unshare(kinds).map_err(cause_of)
}

/// Maps one user and one group: `inside` in the new namespace is `outside`
/// in its parent. Groups cannot be set afterwards, which an unprivileged
/// map requires.
///
/// # Errors
/// `NamespacesOff` when a map file cannot be written.
pub fn map_one(inside: (u32, u32), outside: (u32, u32)) -> Result<(), Cause> {
    let (inside_user, inside_group) = inside;
    let (outside_user, outside_group) = outside;
    fs::write(SETGROUPS_FILE, "deny")
        .and_then(|()| fs::write(USER_MAP_FILE, format!("{inside_user} {outside_user} 1\n")))
        .and_then(|()| {
            fs::write(
                GROUP_MAP_FILE,
                format!("{inside_group} {outside_group} 1\n"),
            )
        })
        .map_err(|_| Cause::NamespacesOff)
}

fn cause_of(error: Errno) -> Cause {
    match error {
        Errno::EPERM | Errno::EINVAL | Errno::EACCES => Cause::NamespacesOff,
        Errno::ENOSPC | Errno::EUSERS => limit_cause(),
        _ => Cause::Unexpected,
    }
}

/// A limit of zero switches the namespaces off for good; any other limit can
/// be free again a moment later, so the two are different causes.
fn limit_cause() -> Cause {
    let is_off = |file: &&str| fs::read_to_string(file).is_ok_and(|limit| limit.trim() == "0");
    if LIMIT_FILES.iter().any(is_off) {
        Cause::NamespacesOff
    } else {
        Cause::NamespaceLimit
    }
}
