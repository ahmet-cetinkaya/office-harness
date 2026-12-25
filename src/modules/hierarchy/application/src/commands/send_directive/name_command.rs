// SPDX-License-Identifier: AGPL-3.0-or-later

//! The name command of a renamed session (0102 D4, D5a): one entry for each
//! target, typed under the delivery conditions and never counted as a task.
//! Each end of it that gives the CLI no name goes into the records of the
//! asking agent and of the target.

use hierarchy_domain::EntryId;
use kernel::AgentId;

use super::{LINE_IN_USE, NAME_NOT_SHOWN, RENAMED_AGAIN, SendDirectiveHandler, WaitingDirective};
use crate::commands::send_directive::directive_queue::{Origin, QueuedRename, RenamePush, Sender};
use crate::common::errors::HierarchyApplicationError;
use crate::common::ports::{KeptChange, NameCommandEnd, NameTyping};

/// What the waiting list shows as the text of a name command: the entry holds
/// no name, because a secret can change while it waits.
const LISTED_TEXT: &str = "Give the CLI the new name of the session";

impl SendDirectiveHandler {
    /// Queues the name command of the renamed session `run_id` of `target` in
    /// the place of an older one. `asker` is the agent that renamed it, `None`
    /// for the person. The caller has checked the rename, and that the target
    /// runs. The answer names the entry.
    ///
    /// # Errors
    /// `Refused` when the queue is full or a server stop has begun; `Storage`
    /// when the store could not keep the entry.
    pub fn queue_rename(
        &self,
        target: AgentId,
        run_id: &str,
        asker: Option<AgentId>,
    ) -> Result<EntryId, HierarchyApplicationError> {
        let (sender, sender_name) = asker.map_or_else(
            || (Sender::Person, String::new()),
            |asker| (Sender::Agent(asker), self.name_of(asker)),
        );
        let origin = Origin::SessionRename(QueuedRename {
            run_id: run_id.to_owned(),
            is_second_try: false,
        });
        let entry = self.entry(sender, sender_name, target, LISTED_TEXT, origin, false);
        let entry_id = entry.entry_id;
        match self.queue.push_rename(entry) {
            RenamePush::Added => Ok(entry_id),
            RenamePush::Replaced(replaced) => {
                self.withdrawn_kept(&replaced, RENAMED_AGAIN);
                Ok(entry_id)
            }
            RenamePush::Refused(refused) => Err(self.push_refusal(target, refused)),
        }
    }

    /// Withdraws the name command that waits for `target`, for example
    /// because the person cleared the name, and says whether one waited.
    pub fn withdraw_rename(&self, target: AgentId, reason: &str) -> bool {
        let Some(entry) = self.waiting_rename(target) else {
            return false;
        };
        let removed = self.queue.remove_by_office(target, entry.entry_id);
        if let Some(removed) = &removed {
            self.withdrawn_kept(removed, reason);
        }
        removed.is_some()
    }

    /// True while the name command of the session `run_id` waits for `target`.
    #[must_use]
    pub fn has_waiting_rename(&self, target: AgentId, run_id: &str) -> bool {
        self.waiting_rename(target)
            .and_then(|entry| entry.origin.rename().map(|rename| rename.run_id == run_id))
            .unwrap_or(false)
    }

    fn waiting_rename(&self, target: AgentId) -> Option<WaitingDirective> {
        self.queue
            .waiting_of(target)
            .into_iter()
            .find(|entry| entry.origin.rename().is_some())
    }

    /// Types the name command at the head. The claim ends only when the host
    /// answered, so nothing else is typed while it looks at the line; a
    /// command that did not show goes back to the head once, and one that
    /// found the person at the line goes back as it was.
    pub(super) fn deliver_name_command(&self, head: &WaitingDirective) {
        let target = head.target;
        let Some(commands) = &self.name_commands else {
            self.queue.release(target);
            return;
        };
        if !self.queue.take_head(head) {
            self.queue.release(target);
            return;
        }
        let end = match commands.type_command(head) {
            Ok(NameTyping::Submitted) => NameCommandEnd::Submitted,
            Ok(NameTyping::Removed) if self.returns_for_second_try(head) => return,
            Ok(NameTyping::Removed) => NameCommandEnd::NotGiven(NAME_NOT_SHOWN.to_owned()),
            Ok(NameTyping::LineInUse) if self.returns_untyped(head) => return,
            Ok(NameTyping::LineInUse) => NameCommandEnd::NotGiven(LINE_IN_USE.to_owned()),
            Ok(NameTyping::OfficeOnly(reason)) => NameCommandEnd::NotGiven(reason),
            Err(message) => {
                NameCommandEnd::NotGiven(format!("the name command could not be typed: {message}"))
            }
        };
        self.queue.finish(target, self.clock.steady_now());
        commands.ended(head, end.clone());
        // After the host settled it: a client that reads the sessions on this
        // record sees when the CLI gets the name now (0109).
        if let NameCommandEnd::NotGiven(reason) = end {
            self.journal
                .record_kept(head, KeptChange::NameNotGiven(reason));
        }
        self.queue.typed_settled(target, head.entry_id);
    }

    fn returns_for_second_try(&self, head: &WaitingDirective) -> bool {
        let Some(rename) = head.origin.rename().filter(|it| !it.is_second_try) else {
            return false;
        };
        let second_try = QueuedRename {
            is_second_try: true,
            ..rename.clone()
        };
        self.returns_as(head, second_try)
    }

    fn returns_untyped(&self, head: &WaitingDirective) -> bool {
        head.origin
            .rename()
            .is_some_and(|rename| self.returns_as(head, rename.clone()))
    }

    fn returns_as(&self, head: &WaitingDirective, rename: QueuedRename) -> bool {
        self.queue
            .return_rename(head, rename, self.clock.steady_now())
    }

    /// Tells the host that a name command left the queue without giving the
    /// CLI its name. Any other entry has nothing to tell.
    pub(super) fn name_command_ended(&self, entry: &WaitingDirective, reason: &str) {
        if let (Some(_), Some(commands)) = (entry.origin.rename(), &self.name_commands) {
            commands.ended(entry, NameCommandEnd::Withdrawn(reason.to_owned()));
        }
    }
}
