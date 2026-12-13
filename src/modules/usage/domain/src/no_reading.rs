// SPDX-License-Identifier: AGPL-3.0-or-later

/// Why a session or a value has no reading. A later reason adds a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoReading {
    CliUnsupported,
    NoSettingsFile,
    HookStatusOff,
    NotYet,
    UnknownForm,
    RecordCheckFailed,
    RecordUnreadable,
    ManagedStatusLine,
    ProjectStatusLine,
    ProjectSettingsUnreadable,
    NoStatusLineData,
    StatusLineOffOnSystem,
    UsageNotStored,
}

impl NoReading {
    pub const ALL: [Self; 13] = [
        Self::CliUnsupported,
        Self::NoSettingsFile,
        Self::HookStatusOff,
        Self::NotYet,
        Self::UnknownForm,
        Self::RecordCheckFailed,
        Self::RecordUnreadable,
        Self::ManagedStatusLine,
        Self::ProjectStatusLine,
        Self::ProjectSettingsUnreadable,
        Self::NoStatusLineData,
        Self::StatusLineOffOnSystem,
        Self::UsageNotStored,
    ];

    /// The code that the server stores and sends.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::CliUnsupported => "cli_unsupported",
            Self::NoSettingsFile => "no_settings_file",
            Self::HookStatusOff => "hook_status_off",
            Self::NotYet => "not_yet",
            Self::UnknownForm => "unknown_form",
            Self::RecordCheckFailed => "record_check_failed",
            Self::RecordUnreadable => "record_unreadable",
            Self::ManagedStatusLine => "managed_status_line",
            Self::ProjectStatusLine => "project_status_line",
            Self::ProjectSettingsUnreadable => "project_settings_unreadable",
            Self::NoStatusLineData => "no_status_line_data",
            Self::StatusLineOffOnSystem => "status_line_off_on_system",
            Self::UsageNotStored => "usage_not_stored",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }
}

#[cfg(test)]
#[path = "no_reading.tests.rs"]
mod tests;
