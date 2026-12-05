// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the office writes and says when an agent changes a schedule, and the
//! switch off of every agent-made schedule that follows the agent switch
//! (0035 D7, D8).

use agent_application::common::actor_scope::ActorScope;
use agent_application::common::models::AgentAction;
use kernel::{Actor, AgentId, ScheduleId};
use schedule_application::common::interfaces::SaveLimits;
use schedule_domain::{ChangeKind, Changer, OffReason, SWITCH_FIELD, Schedule, ScheduleChange};

use super::{ScheduleBridge, lasting_agent};

/// The kind word of a delete, which the list of changes does not hold.
pub const DELETED: &str = "deleted";

pub(super) const AGENT_SWITCH_OFF_NOTICE: &str =
    "switched off because the person switched off agent schedules in the office settings";

/// One kept change of a schedule by an agent, as the record and the
/// notification state it.
pub struct AgentChange<'a> {
    pub agent: AgentId,
    pub agent_name: &'a str,
    pub schedule_id: ScheduleId,
    pub schedule_name: &'a str,
    /// The kind in words, such as `edited` or `switched off`.
    pub kind: &'a str,
    pub fields: &'a [String],
}

impl AgentChange<'_> {
    /// The detail of the action record entry.
    fn detail(&self) -> String {
        format!(
            "schedule {:?} ({}) {}{}",
            self.schedule_name,
            self.schedule_id,
            self.kind,
            self.field_list()
        )
    }

    /// The text of the notification: the agent, the change, and its fields.
    fn notice(&self) -> String {
        format!(
            "{} {} schedule {:?}{}",
            self.agent_name,
            self.kind,
            self.schedule_name,
            self.field_list()
        )
    }

    fn field_list(&self) -> String {
        if self.fields.is_empty() {
            String::new()
        } else {
            format!(" ({})", self.fields.join(", "))
        }
    }
}

/// The words of a stored kind: `switched_on` reads `switched on`.
#[must_use]
pub fn kind_words(kind: ChangeKind) -> String {
    kind.as_str().replace('_', " ")
}

impl ScheduleBridge {
    /// Writes the entry of a kept change by an agent in that agent's record
    /// and notifies the person, once for this change. The caller holds the
    /// schedule lock; the entry's events go out with the caller's.
    pub fn record_agent_change(&self, change: &AgentChange<'_>) {
        let _actor = ActorScope::enter(Actor::Agent(change.agent));
        let recorded = self.parts.journal.record_detailed(
            change.agent,
            AgentAction::ScheduleChange,
            None,
            Some(&change.detail()),
        );
        if let Err(error) = recorded {
            self.parts
                .alerts
                .report_disk_failure(&format!("the action record failed: {error}"));
        }
        self.notify_each(change.schedule_name, Some(change.agent), change.notice());
    }

    /// Adds one schedule notification. Unlike `notify_once` it is never held
    /// back by an earlier one: each kept change and each switch off tells the
    /// person.
    pub(super) fn notify_each(&self, schedule_name: &str, about: Option<AgentId>, detail: String) {
        self.parts
            .notifications
            .record_schedule_result(schedule_name, about, detail);
    }

    /// Switches off every agent-made schedule that is on, because the person
    /// switched agent schedules off (FR-008). A schedule of the person and a
    /// schedule that is off stay as they are, and the person's switch on later
    /// switches nothing on.
    pub fn switch_off_agent_schedules(&self) {
        let _locked = self.lock_schedules();
        let schedules = match self.parts.store.list() {
            Ok(schedules) => schedules,
            Err(error) => return self.report_storage(&error),
        };
        for schedule in schedules
            .iter()
            .filter(|schedule| schedule.switched_on && schedule.maker.agent_id().is_some())
        {
            self.switch_off_by_office(schedule, OffReason::AgentSwitchOff, AGENT_SWITCH_OFF_NOTICE);
        }
    }

    /// Switches one schedule off with `reason` as a change of the office:
    /// last changer, version, and list of changes included, and one
    /// notification. The caller holds the schedule lock. False when the save
    /// failed: the schedule is still on, and the failure is reported.
    pub(super) fn switch_off_by_office(
        &self,
        schedule: &Schedule,
        reason: OffReason,
        notice: &str,
    ) -> bool {
        let mut off = schedule.clone();
        off.switched_on = false;
        off.next_due = None;
        off.off_reason = Some(reason);
        off.last_changer = Changer::Office;
        off.version += 1;
        let change = ScheduleChange {
            schedule_id: off.id,
            at: self.parts.time.now(),
            changer: Changer::Office,
            kind: ChangeKind::SwitchedOff,
            fields: vec![SWITCH_FIELD.to_owned()],
        };
        let limits = SaveLimits {
            cap: self.parts.cap.cap(),
            per_agent_cap: self.parts.agent_cap.per_agent_cap(),
        };
        if let Err(error) = self.parts.store.save_change(&off, &change, limits) {
            self.report_storage(&error);
            return false;
        }
        self.publish_changed(off.id);
        let target = lasting_agent(&off);
        let about = (!self.target_is_gone(target)).then_some(target);
        self.notify_each(&off.name, about, notice.to_owned());
        true
    }
}

#[cfg(test)]
#[path = "schedule_agent_changes.tests.rs"]
mod tests;
