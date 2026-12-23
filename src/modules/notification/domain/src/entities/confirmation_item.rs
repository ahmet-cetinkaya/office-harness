// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use kernel::{AgentId, Timestamp};
use uuid::Uuid;

use crate::errors::NotificationError;

/// Defines a stored and wire word for each variant, with `as_str`, `Display`,
/// and `FromStr`.
macro_rules! wire_words {
    ($name:ident, $what:literal, { $($variant:ident => $word:literal),+ $(,)? }) => {
        impl $name {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The stored and wire word.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $word),+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = NotificationError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|value| value.as_str() == text)
                    .ok_or_else(|| {
                        NotificationError(format!(
                            concat!($what, " is not one of {}: {}"),
                            Self::ALL.iter().map(|value| value.as_str()).collect::<Vec<_>>().join(", "),
                            text
                        ))
                    })
            }
        }
    };
}

/// What an agent asks the person to do (0074 data model).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationAction {
    ArchiveAgent,
    RestoreAgent,
    DeleteAgent,
    DeleteTeam,
    DeleteProject,
    ChangeProjectFolder,
    GrantSecret,
    OwnChange,
}

wire_words!(ConfirmationAction, "confirmation action", {
    ArchiveAgent => "archive_agent",
    RestoreAgent => "restore_agent",
    DeleteAgent => "delete_agent",
    DeleteTeam => "delete_team",
    DeleteProject => "delete_project",
    ChangeProjectFolder => "change_project_folder",
    GrantSecret => "grant_secret",
    OwnChange => "own_change",
});

/// What kind of thing the action is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationTargetKind {
    Agent,
    Team,
    Project,
}

wire_words!(ConfirmationTargetKind, "confirmation target kind", {
    Agent => "agent",
    Team => "team",
    Project => "project",
});

/// Where a confirmation item stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationState {
    Open,
    Deciding,
    Accepted,
    Declined,
    Stale,
    Refused,
}

wire_words!(ConfirmationState, "confirmation state", {
    Open => "open",
    Deciding => "deciding",
    Accepted => "accepted",
    Declined => "declined",
    Stale => "stale",
    Refused => "refused",
});

impl ConfirmationState {
    /// The states that an item in `deciding` can end in.
    #[must_use]
    pub const fn ends_deciding(self) -> bool {
        matches!(self, Self::Accepted | Self::Stale | Self::Refused)
    }
}

/// One request of an agent that waits for the person's answer. Its own kind
/// of Needs you entry: it never shares the one-item-per-agent row.
///
/// `raw_new_command` and `raw_new_folder` are the values an accepted own
/// change, or an accepted change of a project folder, applies. They are kept for the host alone: no mapping, event, or
/// record may carry them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmationItem {
    /// UUID v4 text; the wire names it `item_id`.
    pub id: String,
    pub asker_id: AgentId,
    /// The asker's name at request time, for the window only.
    pub asker_name: String,
    pub action: ConfirmationAction,
    pub target_kind: ConfirmationTargetKind,
    pub target_id: String,
    pub target_name: String,
    pub expected_agent_ids: Vec<String>,
    pub expected_temp_ids: Vec<String>,
    pub expected_team_ids: Vec<String>,
    pub expected_team_id: Option<String>,
    /// SHA-256 of the target's raw command, folder, and project at request
    /// time, for a grant or an own change, and of the raw folder of a project
    /// for a change of it.
    pub target_fingerprint: Option<String>,
    /// For a grant only. Never a value.
    pub secret_name: Option<String>,
    /// Own change, and the folder of a project: the shown (redacted) current
    /// and new values.
    pub current_command: Option<String>,
    pub new_command: Option<String>,
    pub current_folder: Option<String>,
    pub new_folder: Option<String>,
    /// The values to apply. Never shown, never sent.
    pub raw_new_command: Option<String>,
    pub raw_new_folder: Option<String>,
    /// Grant: the target's shown values, their marks, and the detail of the
    /// last agent change.
    pub shown_command: Option<String>,
    pub shown_folder: Option<String>,
    pub command_mark: Option<String>,
    pub folder_mark: Option<String>,
    pub mark_detail: Option<String>,
    pub state: ConfirmationState,
    /// Why the item is stale or refused.
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub decided_at: Option<Timestamp>,
}

impl ConfirmationItem {
    /// An open item with a new id and no expected set, value, or mark; the
    /// caller sets the fields that its action has.
    #[must_use]
    pub fn request(
        asker_id: AgentId,
        asker_name: String,
        action: ConfirmationAction,
        target_kind: ConfirmationTargetKind,
        target_id: String,
        target_name: String,
        created_at: Timestamp,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            asker_id,
            asker_name,
            action,
            target_kind,
            target_id,
            target_name,
            expected_agent_ids: Vec::new(),
            expected_temp_ids: Vec::new(),
            expected_team_ids: Vec::new(),
            expected_team_id: None,
            target_fingerprint: None,
            secret_name: None,
            current_command: None,
            new_command: None,
            current_folder: None,
            new_folder: None,
            raw_new_command: None,
            raw_new_folder: None,
            shown_command: None,
            shown_folder: None,
            command_mark: None,
            folder_mark: None,
            mark_detail: None,
            state: ConfirmationState::Open,
            reason: None,
            created_at,
            decided_at: None,
        }
    }

    /// Whether `other` asks for the same thing: the identity of FR-005.
    #[must_use]
    pub fn has_key_of(&self, other: &Self) -> bool {
        self.asker_id == other.asker_id
            && self.action == other.action
            && self.target_kind == other.target_kind
            && self.target_id == other.target_id
            && self.secret_name == other.secret_name
            && self.names_same_field_as(other)
    }

    /// An own change replaces only an own change of the same field, so a new
    /// folder never makes an open command item stale (FR-004).
    fn names_same_field_as(&self, other: &Self) -> bool {
        self.action != ConfirmationAction::OwnChange
            || (self.raw_new_command.is_some() && other.raw_new_command.is_some())
            || (self.raw_new_folder.is_some() && other.raw_new_folder.is_some())
    }

    /// Whether the item names the agent as its asker or its agent target.
    #[must_use]
    pub fn involves_agent(&self, agent_id: AgentId) -> bool {
        self.asker_id == agent_id
            || (self.target_kind == ConfirmationTargetKind::Agent
                && self.target_id == agent_id.to_string())
    }
}
