// SPDX-License-Identifier: AGPL-3.0-or-later

//! Why a session could not start with the private folder hidden (0080 D5).
//! The probe exits with the code, and the status file holds the name.

/// What the status file holds when the session started hidden.
pub const STARTED: &str = "started";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// The system does not let a user make a user namespace.
    NamespacesOff,
    /// The limit of namespaces of the user is reached.
    NamespaceLimit,
    /// A mount in the new namespace was refused.
    MountRefused,
    /// The new process list could not be mounted.
    ProcessListRefused,
    /// A path to the private folder could not be covered.
    AliasNotCoverable,
    /// The data folder or a folder in it that a cover needs is missing.
    FolderNotFound,
    /// The check after the mounts found the private folder readable.
    CheckFailed,
    /// Anything else; the log names the error.
    Unexpected,
}

const ALL: [Cause; 8] = [
    Cause::NamespacesOff,
    Cause::NamespaceLimit,
    Cause::MountRefused,
    Cause::ProcessListRefused,
    Cause::AliasNotCoverable,
    Cause::FolderNotFound,
    Cause::CheckFailed,
    Cause::Unexpected,
];

impl Cause {
    /// The exit code of a probe that found this cause. The codes start above
    /// the ones a shell and the call helper use.
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::NamespacesOff => 81,
            Self::NamespaceLimit => 82,
            Self::MountRefused => 83,
            Self::ProcessListRefused => 84,
            Self::AliasNotCoverable => 85,
            Self::FolderNotFound => 86,
            Self::CheckFailed => 87,
            Self::Unexpected => 88,
        }
    }

    /// The cause of a probe exit code; `None` for a code no probe gives.
    #[must_use]
    pub fn from_exit_code(code: i32) -> Option<Self> {
        ALL.into_iter()
            .find(|cause| i32::from(cause.exit_code()) == code)
    }

    /// The name in the status file and the log.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NamespacesOff => "namespaces-off",
            Self::NamespaceLimit => "namespace-limit",
            Self::MountRefused => "mount-refused",
            Self::ProcessListRefused => "process-list-refused",
            Self::AliasNotCoverable => "alias-not-coverable",
            Self::FolderNotFound => "folder-not-found",
            Self::CheckFailed => "check-failed",
            Self::Unexpected => "unexpected",
        }
    }

    /// The cause that a status file names.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        ALL.into_iter().find(|cause| cause.name() == name)
    }
}

#[cfg(test)]
#[path = "cause.tests.rs"]
mod tests;
