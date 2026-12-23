// SPDX-License-Identifier: AGPL-3.0-or-later

/// The name of a session as the office has it (0102 D1).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StoredSessionName {
    /// `None` for a session that holds no task and was never named.
    pub name: Option<String>,
    /// Whether the session list of the CLI shows exactly this name.
    pub is_in_cli: bool,
    /// Whether the person gave the name, so an agent cannot replace it.
    pub is_named_by_person: bool,
}

/// What a rename does with the stored name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionNameChange {
    ByPerson(String),
    /// Refused while the session has a name of the person (0102/FR-009).
    ByAgent(String),
    /// The person cleared the name: the session gets the name that the office
    /// formed for its task, or none.
    Cleared(Option<String>),
}

/// The outcome of a rename in the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionNameWrite {
    Written {
        before: StoredSessionName,
        after: StoredSessionName,
    },
    NamedByPerson,
}

impl StoredSessionName {
    /// This name after `change`, or `None` when the person named the session
    /// and an agent asks. The CLI shows the new name only when it is the name
    /// that it shows already.
    #[must_use]
    pub fn changed(&self, change: &SessionNameChange) -> Option<Self> {
        let (name, is_named_by_person) = match change {
            SessionNameChange::ByAgent(_) if self.is_named_by_person => return None,
            SessionNameChange::ByAgent(name) => (Some(name.clone()), false),
            SessionNameChange::ByPerson(name) => (Some(name.clone()), true),
            SessionNameChange::Cleared(formed) => (formed.clone(), false),
        };
        Some(Self {
            is_in_cli: self.is_in_cli && name == self.name,
            name,
            is_named_by_person,
        })
    }
}
