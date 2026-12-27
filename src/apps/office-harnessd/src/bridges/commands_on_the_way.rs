// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use hierarchy_application::commands::send_directive::WaitingDirective;
use hierarchy_domain::EntryId;
use kernel::AgentId;

/// A name command from its typing until the office knows whether the CLI shows
/// the name.
struct CommandOnTheWay {
    entry_id: EntryId,
    run_id: String,
}

/// The name command of the latest rename of each agent, while it is on its way
/// (0109). A new rename takes the older command out at once, so the end of that
/// one changes nothing about the new name. Clones share one record.
#[derive(Clone, Default)]
pub struct CommandsOnTheWay {
    commands: Arc<Mutex<HashMap<AgentId, CommandOnTheWay>>>,
}

impl CommandsOnTheWay {
    /// A new rename of the agent began.
    pub fn renamed(&self, agent_id: AgentId) {
        self.commands().remove(&agent_id);
    }

    pub fn typing_began(&self, entry: &WaitingDirective) {
        let Some(rename) = entry.origin.rename() else {
            return;
        };
        let command = CommandOnTheWay {
            entry_id: entry.entry_id,
            run_id: rename.run_id.clone(),
        };
        self.commands().insert(entry.target, command);
    }

    /// The office knows what became of the command `entry`.
    pub fn ended(&self, entry: &WaitingDirective) {
        let mut commands = self.commands();
        if is_command(&commands, entry) {
            commands.remove(&entry.target);
        }
    }

    /// Runs `step` unless a later rename overtook the command `entry`. No
    /// rename can overtake it until `step` ends, so `step` must not come back
    /// to this record.
    pub fn while_latest<T>(&self, entry: &WaitingDirective, step: impl FnOnce() -> T) -> Option<T> {
        let commands = self.commands();
        is_command(&commands, entry).then(step)
    }

    #[must_use]
    pub fn has(&self, agent_id: AgentId, run_id: &str) -> bool {
        self.commands()
            .get(&agent_id)
            .is_some_and(|command| command.run_id == run_id)
    }

    fn commands(&self) -> MutexGuard<'_, HashMap<AgentId, CommandOnTheWay>> {
        self.commands.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn is_command(commands: &HashMap<AgentId, CommandOnTheWay>, entry: &WaitingDirective) -> bool {
    commands
        .get(&entry.target)
        .is_some_and(|command| command.entry_id == entry.entry_id)
}
