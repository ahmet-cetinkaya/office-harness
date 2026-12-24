// SPDX-License-Identifier: AGPL-3.0-or-later

/// The programs that can list their models (0103). Each has one fixed list
/// command, so no text of a request ever reaches a command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelListProgram {
    Codex,
    Antigravity,
    Opencode,
    Pi,
}

impl ModelListProgram {
    /// The program of a command preset of the forms, or `None` when it has no
    /// list command.
    #[must_use]
    pub fn of_preset(preset: &str) -> Option<Self> {
        match preset {
            "codex" => Some(Self::Codex),
            "antigravity" => Some(Self::Antigravity),
            "opencode" => Some(Self::Opencode),
            "pi" => Some(Self::Pi),
            _ => None,
        }
    }

    #[must_use]
    pub const fn program(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Antigravity => "agy",
            Self::Opencode => "opencode",
            Self::Pi => "pi",
        }
    }

    #[must_use]
    pub const fn list_arguments(self) -> &'static [&'static str] {
        match self {
            Self::Codex => &["debug", "models"],
            Self::Antigravity => &["models"],
            // Without the option, it leaves a background service running.
            Self::Opencode => &["models", "--standalone"],
            Self::Pi => &["--list-models"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedModel {
    pub name: String,
    pub label: Option<String>,
    /// The thinking levels of the model, empty when the list names none.
    pub levels: Vec<String>,
    pub default_level: Option<String>,
}

/// Why a list command gave no list (0103/FR-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelListFailure {
    NotFound,
    NotSignedIn,
    NoConnection,
    TimedOut,
    EndedWithError,
    NoModels,
    Unreadable,
    /// The private files could not be hidden from the program, so it did not run.
    NotHidden,
}

impl ModelListFailure {
    /// The word that names the failure on the wire.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::NotSignedIn => "not_signed_in",
            Self::NoConnection => "no_connection",
            Self::TimedOut => "timed_out",
            Self::EndedWithError => "ended_with_error",
            Self::NoModels => "no_models",
            Self::Unreadable => "unreadable",
            Self::NotHidden => "not_hidden",
        }
    }
}
