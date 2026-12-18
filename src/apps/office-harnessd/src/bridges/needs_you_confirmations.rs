// SPDX-License-Identifier: AGPL-3.0-or-later

//! The confirmation items of Needs you (0074 D7, ADR 0002): an agent's
//! request that waits for the person. The bridge keeps them beside the
//! one-per-agent items, so every change goes out in one `needs_you.changed`,
//! and it tells each asker the outcome of its request with one office line
//! (D4). The line holds ids and fixed words only, never a name.

use std::sync::Weak;

use kernel::AgentId;
use notification_application::commands::confirmations::{
    ConfirmationService, OpenError, OpenedItem,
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
                self.tell_askers(replaced.as_slice());
                Ok(item)
            }
            Err(OpenError::Refused { reason }) => Err(reason.to_owned()),
            Err(OpenError::Storage(error)) => Err(self.reported(&error)),
        }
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

    /// Ends a claimed item and tells its asker.
    pub fn finish_confirmation(
        &self,
        item: &ConfirmationItem,
        state: ConfirmationState,
        reason: Option<&str>,
    ) {
        let Ok(service) = self.confirmation_service() else {
            return;
        };
        match service.finish(&item.id, state, reason) {
            Ok(true) => self.tell_asker(item, state),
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
            self.tell_asker(item, ConfirmationState::Declined);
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
        self.tell_askers(&still_there);
    }

    /// The open grant items for `target` become stale: its command, folder,
    /// or project changed, so the shown values are no longer the ones a grant
    /// would run with (B1).
    pub fn stale_grant_confirmations(&self, target: AgentId, reason: &str) {
        let stale = self.with_stale_items(|service| service.make_grant_items_stale(target, reason));
        self.tell_askers(&stale);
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
    /// applied. The line has the item id and fixed words only; the reason
    /// is in the record.
    pub fn tell_own_change_dropped(&self, asker: AgentId, item_id: &str) {
        let Some(queue) = self.queue.get().and_then(Weak::upgrade) else {
            return;
        };
        let line = format!(
            "[office] request {item_id} {}: {}",
            ConfirmationAction::OwnChange.as_str(),
            ConfirmationState::Refused.as_str()
        );
        queue.push_office_notice(asker, &line);
    }

    fn tell_askers(&self, items: &[ConfirmationItem]) {
        for item in items {
            self.tell_asker(item, ConfirmationState::Stale);
        }
    }

    /// Queues the outcome line for the asker. It never runs under the turn
    /// lock, because the queue may call the bridge under its own lock.
    fn tell_asker(&self, item: &ConfirmationItem, state: ConfirmationState) {
        let Some(queue) = self.queue.get().and_then(Weak::upgrade) else {
            return;
        };
        queue.push_office_notice(item.asker_id, &outcome_line(item, state));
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

/// `[office] request <item_id> <action>: <state>`, ids and fixed words only.
#[must_use]
pub fn outcome_line(item: &ConfirmationItem, state: ConfirmationState) -> String {
    format!(
        "[office] request {} {}: {}",
        item.id,
        item.action.as_str(),
        state.as_str()
    )
}
