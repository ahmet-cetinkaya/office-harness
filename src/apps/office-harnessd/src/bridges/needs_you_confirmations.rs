// SPDX-License-Identifier: AGPL-3.0-or-later

//! The confirmation items of Needs you (0074 D7, ADR 0002): an agent's
//! request that waits for the person. The bridge keeps them beside the
//! one-per-agent items, so every change goes out in one `needs_you.changed`,
//! and it tells each asker the outcome of its request with one office line
//! (D4). The line holds ids, fixed words, and the reason of the outcome
//! (FR-005), which is a rule text built from replaced values.

use std::sync::Weak;

use kernel::{AgentId, visible_text};
use notification_application::commands::confirmations::{
    ConfirmationService, OpenError, OpenedItem, REASON_REPLACED,
};
use notification_application::common::errors::NotificationApplicationError;
use notification_domain::{
    ConfirmationAction, ConfirmationItem, ConfirmationState, ConfirmationTargetKind,
};
use serde_json::Value;

use super::NeedsYouBridge;

/// The reason of the items an archive made stale (0008/FR-005 as modified).
pub const ARCHIVED_REASON: &str = "the agent was archived";
/// The reason of the items a permanent delete made stale.
pub const DELETED_REASON: &str = "the agent was deleted";
/// The reason of the items that a delete of their team made stale.
pub const TEAM_DELETED_REASON: &str = "the team was deleted";
/// The reason of the items that a delete of their project made stale.
pub const PROJECT_DELETED_REASON: &str = "the project was deleted";
/// The reason of an item that the last run left in `deciding`.
const INTERRUPTED_REASON: &str = "the office stopped while it carried the request out, so the action may or \
     may not have happened; check before you ask again";

impl NeedsYouBridge {
    /// Joins the confirmation items; the first call counts.
    pub fn connect_confirmations(&self, service: ConfirmationService) {
        let _ = self.confirmations.set(service);
    }

    /// The items and the open confirmation items in their wire form.
    pub(super) fn entries_json(&self, items: &[notification_domain::NeedsYouItem]) -> Vec<Value> {
        let entries = self.with_answers(items);
        let open = self
            .confirmations
            .get()
            .map(ConfirmationService::list_open)
            .transpose();
        match open {
            Ok(Some(open)) => notification_presentation::with_confirmations(entries, &open),
            Ok(None) => entries,
            Err(error) => {
                self.report("the confirmation items could not be read", &error);
                entries
            }
        }
    }

    /// Opens an item, tells the clients, and tells the asker of the item it
    /// replaced.
    ///
    /// # Errors
    /// The reason for the asker: over the cap, or a failed write.
    pub fn open_confirmation(&self, item: ConfirmationItem) -> Result<ConfirmationItem, String> {
        let service = self.confirmation_service()?;
        let opened = {
            let _turn = self.take_turn();
            let opened = service.open(item);
            if opened.is_ok() {
                self.publish_when(true);
            }
            opened
        };
        match opened {
            Ok(OpenedItem { item, replaced }) => {
                self.tell_askers(replaced.as_slice(), REASON_REPLACED);
                Ok(item)
            }
            Err(OpenError::Refused { reason }) => Err(reason.to_owned()),
            Err(OpenError::Storage(error)) => Err(self.reported(&error)),
        }
    }

    /// The id of the document that goes when `item` opens, asked before the
    /// document of `item` is read.
    ///
    /// # Errors
    /// The reason for the asker: over the cap, or a failed read.
    pub fn check_room(&self, item: &ConfirmationItem) -> Result<Option<String>, String> {
        self.confirmation_service()?
            .check_room(item)
            .map_err(|error| match error {
                OpenError::Refused { reason } => reason.to_owned(),
                OpenError::Storage(error) => self.reported(&error),
            })
    }

    /// Claims an open item for an accept, or `None` when it is no longer
    /// open: a second accept or a replacing request finds no open row.
    ///
    /// # Errors
    /// The text of a failed write.
    pub fn claim_confirmation(&self, item_id: &str) -> Result<Option<ConfirmationItem>, String> {
        let service = self.confirmation_service()?;
        let _turn = self.take_turn();
        let claimed = service
            .claim(item_id)
            .map_err(|error| self.reported(&error))?;
        self.publish_when(claimed.is_some());
        Ok(claimed)
    }

    /// Whether a newer request stands where `item_id` stood.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn has_newer_confirmation(&self, item_id: &str) -> Result<bool, String> {
        self.confirmation_service()?
            .has_successor(item_id)
            .map_err(|error| self.reported(&error))
    }

    /// Ends a claimed item and tells its asker. The clients got the list
    /// without the item at the claim, before the action ran; they get it once
    /// more, so a client that reads what the action left reads it now.
    pub fn finish_confirmation(
        &self,
        item: &ConfirmationItem,
        state: ConfirmationState,
        reason: Option<&str>,
    ) {
        let Ok(service) = self.confirmation_service() else {
            return;
        };
        let finished = {
            let _turn = self.take_turn();
            let finished = service.finish(&item.id, state, reason);
            self.publish_when(matches!(finished, Ok(true)));
            finished
        };
        match finished {
            Ok(true) => self.tell_asker(item, state, reason),
            Ok(false) => {}
            Err(error) => self.report("a confirmation item was not ended", &error),
        }
    }

    /// Declines an open item, tells the clients and the asker, or `None`
    /// when it is no longer open.
    ///
    /// # Errors
    /// The text of a failed write.
    pub fn decline_confirmation(&self, item_id: &str) -> Result<Option<ConfirmationItem>, String> {
        let service = self.confirmation_service()?;
        let declined = {
            let _turn = self.take_turn();
            let declined = service
                .decline(item_id)
                .map_err(|error| self.reported(&error))?;
            self.publish_when(declined.is_some());
            declined
        };
        if let Some(item) = &declined {
            self.tell_asker(item, ConfirmationState::Declined, None);
        }
        Ok(declined)
    }

    /// The asker's own items: the open ones and those created since
    /// `since_ms`.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn confirmations_of(
        &self,
        asker: AgentId,
        since_ms: i64,
    ) -> Result<Vec<ConfirmationItem>, String> {
        self.confirmation_service()?
            .list_for_asker(asker, since_ms)
            .map_err(|error| self.reported(&error))
    }

    /// The open items whose asker or agent target is one of `agent_ids`
    /// become stale with `reason`; each asker that is not among them hears it.
    pub fn stale_confirmations_for(&self, agent_ids: &[AgentId], reason: &str) {
        let stale = self.with_stale_items(|service| {
            let mut stale = Vec::new();
            for agent_id in agent_ids {
                stale.extend(service.make_stale_for(*agent_id, reason)?);
            }
            Ok(stale)
        });
        let still_there: Vec<ConfirmationItem> = stale
            .into_iter()
            .filter(|item| !agent_ids.contains(&item.asker_id))
            .collect();
        self.tell_askers(&still_there, reason);
    }

    /// The open items whose target is `target_id`, a team or a project that
    /// the person deleted, become stale with `reason`, and each asker hears
    /// it.
    pub fn stale_confirmations_of_target(&self, target_id: &str, reason: &str) {
        let stale =
            self.with_stale_items(|service| service.make_stale_of_target(target_id, reason));
        self.tell_askers(&stale, reason);
    }

    /// An item that a stop or a crash left in `deciding` never ended, and
    /// its action may or may not have run, so it becomes stale: the asker
    /// checks that and may ask again, and the checks of the accept run against
    /// the office as it is now.
    pub fn stale_interrupted_confirmations(&self) {
        let stale =
            self.with_stale_items(|service| service.make_deciding_stale(INTERRUPTED_REASON));
        self.tell_askers(&stale, INTERRUPTED_REASON);
    }

    /// The open grant items for `target` become stale: its command, folder,
    /// or project changed, so the shown values are no longer the ones a grant
    /// would run with (B1).
    pub fn stale_grant_confirmations(&self, target: AgentId, reason: &str) {
        let stale = self.with_stale_items(|service| service.make_grant_items_stale(target, reason));
        self.tell_askers(&stale, reason);
    }

    /// The open items of an asker or an agent target that no longer exists
    /// become stale; a delete runs this after it removed agents.
    pub fn stale_confirmations_of_deleted_agents(&self) {
        let Ok(service) = self.confirmation_service() else {
            return;
        };
        let open = match service.list_open() {
            Ok(open) => open,
            Err(error) => return self.report("the confirmation items could not be read", &error),
        };
        let mut gone: Vec<AgentId> = Vec::new();
        for item in &open {
            for agent in agents_of(item) {
                if !gone.contains(&agent) && matches!(self.agents.find(agent), Ok(None)) {
                    gone.push(agent);
                }
            }
        }
        if !gone.is_empty() {
            self.stale_confirmations_for(&gone, DELETED_REASON);
        }
    }

    fn with_stale_items(
        &self,
        stale: impl FnOnce(
            &ConfirmationService,
        ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>,
    ) -> Vec<ConfirmationItem> {
        let Ok(service) = self.confirmation_service() else {
            return Vec::new();
        };
        let _turn = self.take_turn();
        match stale(service) {
            Ok(items) => {
                self.publish_when(!items.is_empty());
                items
            }
            Err(error) => {
                self.report("confirmation items were not made stale", &error);
                Vec::new()
            }
        }
    }

    /// Tells the asker that its accepted own change was dropped before it
    /// applied, and why.
    pub fn tell_own_change_dropped(&self, asker: AgentId, item_id: &str, reason: &str) {
        let Some(queue) = self.queue.get().and_then(Weak::upgrade) else {
            return;
        };
        let line = notice_line(
            item_id,
            ConfirmationAction::OwnChange,
            ConfirmationState::Refused,
            Some(reason),
        );
        queue.push_office_notice(asker, &line);
    }

    fn tell_askers(&self, items: &[ConfirmationItem], reason: &str) {
        for item in items {
            self.tell_asker(item, ConfirmationState::Stale, Some(reason));
        }
    }

    /// Queues the outcome line for the asker. It never runs under the turn
    /// lock, because the queue may call the bridge under its own lock.
    fn tell_asker(&self, item: &ConfirmationItem, state: ConfirmationState, reason: Option<&str>) {
        let Some(queue) = self.queue.get().and_then(Weak::upgrade) else {
            return;
        };
        queue.push_office_notice(item.asker_id, &outcome_line(item, state, reason));
    }

    fn confirmation_service(&self) -> Result<&ConfirmationService, String> {
        self.confirmations
            .get()
            .ok_or_else(|| "the confirmation items are not available".to_owned())
    }

    fn reported(&self, error: &NotificationApplicationError) -> String {
        self.report("a confirmation item could not be kept", error);
        error.to_string()
    }
}

/// The asker, and the target when it is an agent.
fn agents_of(item: &ConfirmationItem) -> Vec<AgentId> {
    let mut agents = vec![item.asker_id];
    if item.target_kind == ConfirmationTargetKind::Agent
        && let Some(target) = AgentId::from_uuid_text(&item.target_id)
    {
        agents.push(target);
    }
    agents
}

/// `[office] request <item_id> <action>: <state>`, then `(<reason>)` when the
/// outcome has one (FR-005).
#[must_use]
pub fn outcome_line(
    item: &ConfirmationItem,
    state: ConfirmationState,
    reason: Option<&str>,
) -> String {
    notice_line(&item.id, item.action, state, reason)
}

/// The reason passes the visible-text filter, so the line stays one line.
fn notice_line(
    item_id: &str,
    action: ConfirmationAction,
    state: ConfirmationState,
    reason: Option<&str>,
) -> String {
    let line = format!(
        "[office] request {item_id} {}: {}",
        action.as_str(),
        state.as_str()
    );
    match reason.filter(|reason| !reason.is_empty()) {
        Some(reason) => format!("{line} ({})", visible_text(reason)),
        None => line,
    }
}

#[cfg(test)]
#[path = "needs_you_confirmations.tests.rs"]
mod tests;
