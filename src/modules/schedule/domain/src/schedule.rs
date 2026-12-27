// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::tz::TimeZone;
use kernel::{ScheduleId, Timestamp};

use crate::due::next_due_after;
use crate::target::{LastTemp, Target};
use crate::validation::{
    NAME_FIELD, PARENT_FIELD, REPEAT_FIELD, TARGET_FIELD, TEMP_COMMAND_FIELD, TEMP_FOLDER_FIELD,
    TEXT_FIELD,
};
use crate::{Actor, Changer, Repeat, ReviewedScope};

/// Why the office switched a schedule off by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffReason {
    TargetDeleted,
    TimeMissed,
    /// The parent of a new-temp schedule was deleted or removed.
    ParentRemoved,
    /// The agent switch went off while the schedule was on.
    AgentSwitchOff,
    /// The agent that made the schedule is gone.
    MakerGone,
    /// The agent that made the schedule is no longer a CEO or team lead.
    MakerRole,
    /// The target, or the parent, is no longer below the agent that made the
    /// schedule.
    OutOfSubtree,
    /// An agent changed the target, the parent, or the text of a schedule of
    /// the person.
    ChangedByAgent,
    /// The person switched off a schedule that an agent made.
    SwitchedOffByPerson,
    /// The parent, the command, or the folder of an agent-made new-temp
    /// schedule no longer passes the rules of the make.
    TemplateRefused,
    /// The target, the parent of a new-temp schedule, or the maker is
    /// archived (0044/FR-002).
    AgentArchived,
    /// The schedule came in from an office file and waits for the person to
    /// switch it on.
    Imported,
    /// The team whose memory it reviews is archived (0101/FR-010).
    ScopeArchived,
}

const ALL_OFF_REASONS: [OffReason; 13] = [
    OffReason::TargetDeleted,
    OffReason::TimeMissed,
    OffReason::ParentRemoved,
    OffReason::AgentSwitchOff,
    OffReason::MakerGone,
    OffReason::MakerRole,
    OffReason::OutOfSubtree,
    OffReason::ChangedByAgent,
    OffReason::SwitchedOffByPerson,
    OffReason::TemplateRefused,
    OffReason::AgentArchived,
    OffReason::Imported,
    OffReason::ScopeArchived,
];

impl OffReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TargetDeleted => "target_deleted",
            Self::TimeMissed => "time_missed",
            Self::ParentRemoved => "parent_removed",
            Self::AgentSwitchOff => "agent_switch_off",
            Self::MakerGone => "maker_gone",
            Self::MakerRole => "maker_role",
            Self::OutOfSubtree => "out_of_subtree",
            Self::ChangedByAgent => "changed_by_agent",
            Self::SwitchedOffByPerson => "switched_off_by_person",
            Self::TemplateRefused => "template_refused",
            Self::AgentArchived => "agent_archived",
            Self::Imported => "imported",
            Self::ScopeArchived => "scope_archived",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        ALL_OFF_REASONS
            .into_iter()
            .find(|reason| reason.as_str() == text)
    }

    /// True for a reason that the office gave for a policy, not for a broken
    /// field: only the person switches such a schedule on, and an agent never
    /// clears it.
    #[must_use]
    pub const fn is_office_off(self) -> bool {
        matches!(
            self,
            Self::AgentSwitchOff
                | Self::MakerGone
                | Self::MakerRole
                | Self::OutOfSubtree
                | Self::ChangedByAgent
                | Self::SwitchedOffByPerson
                | Self::TemplateRefused
                | Self::AgentArchived
                | Self::Imported
                | Self::ScopeArchived
        )
    }
}

/// A directive that its maker (the person, or a CEO or team lead agent under
/// 0035) set to go to one agent, or to a new temp, at due times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub id: ScheduleId,
    pub name: String,
    pub text: String,
    pub target: Target,
    pub repeat: Repeat,
    pub switched_on: bool,
    /// The moment an every-N-hours repeat counts from: when the schedule was
    /// made or last edited.
    pub anchor: Timestamp,
    pub next_due: Option<Timestamp>,
    /// The latest due time with a recorded result; no due time at or before it
    /// is handled again, also after the clock is set back.
    pub last_handled_due: Option<Timestamp>,
    pub last_missed: Option<Timestamp>,
    pub off_reason: Option<OffReason>,
    /// A notification went out since the last successful run.
    pub notified_since_success: bool,
    /// The temp that the latest run of a new-temp schedule made; always
    /// `None` for an agent schedule.
    pub last_temp: Option<LastTemp>,
    pub maker: Actor,
    pub last_changer: Changer,
    /// Starts at 1 and rises by one with each kept change by a window, an
    /// agent, or the office; a run never raises it.
    pub version: u32,
    /// Set for a weekly review of a memory (0101/FR-010).
    pub reviewed_scope: Option<ReviewedScope>,
}

/// The version of a schedule that no change has touched.
pub const FIRST_VERSION: u32 = 1;
/// The wire name of the switch, in the list of changed fields.
pub const SWITCH_FIELD: &str = "switched_on";
pub const TEMP_WORKTREE_FIELD: &str = "temp_own_worktree";

impl Schedule {
    /// The first due time later than both `now` and the last handled due time.
    #[must_use]
    pub fn next_due(&self, now: Timestamp, zone: &TimeZone) -> Option<Timestamp> {
        let after = self
            .last_handled_due
            .map_or(now, |handled| handled.max(now));
        next_due_after(&self.repeat, self.anchor, zone, after)
    }

    /// Sets `next_due` for the zone and time given: none while the schedule is
    /// off.
    pub fn recompute_next_due(&mut self, now: Timestamp, zone: &TimeZone) {
        self.next_due = self.switched_on.then(|| self.next_due(now, zone)).flatten();
    }

    /// The names of the fields in which `edited` differs from this schedule.
    #[must_use]
    pub fn changed_fields(&self, edited: &Self) -> Vec<&'static str> {
        let mut fields = vec![
            (NAME_FIELD, self.name != edited.name),
            (TEXT_FIELD, self.text != edited.text),
            (TARGET_FIELD, self.target_kind_changed(edited)),
            (PARENT_FIELD, self.parent_changed(edited)),
            (REPEAT_FIELD, self.repeat != edited.repeat),
            (SWITCH_FIELD, self.switched_on != edited.switched_on),
        ];
        if let (Target::NewTemp(old), Target::NewTemp(new)) = (&self.target, &edited.target) {
            fields.extend([
                (TEMP_COMMAND_FIELD, old.cli_command != new.cli_command),
                (TEMP_FOLDER_FIELD, old.working_folder != new.working_folder),
                (TEMP_WORKTREE_FIELD, old.own_worktree != new.own_worktree),
            ]);
        }
        fields
            .into_iter()
            .filter_map(|(field, changed)| changed.then_some(field))
            .collect()
    }

    /// True when `edited` sends a different directive, or the same one to
    /// another agent or through another template (parent, command, folder, or
    /// worktree choice): the changes that a person must confirm when an agent
    /// makes them on a schedule of the person.
    #[must_use]
    pub fn directive_changed(&self, edited: &Self) -> bool {
        self.text != edited.text || self.target != edited.target
    }

    /// The agent, or the kind of target, differs.
    fn target_kind_changed(&self, edited: &Self) -> bool {
        match (&self.target, &edited.target) {
            (Target::Agent(old), Target::Agent(new)) => old != new,
            (Target::NewTemp(_), Target::NewTemp(_)) => false,
            _ => true,
        }
    }

    fn parent_changed(&self, edited: &Self) -> bool {
        match (&self.target, &edited.target) {
            (Target::NewTemp(old), Target::NewTemp(new)) => old.parent != new.parent,
            _ => false,
        }
    }

    /// Marks every due time up to `now` as handled, so a new schedule, an
    /// edit, or a switch on neither runs nor misses a time before this moment.
    pub fn mark_handled_through(&mut self, now: Timestamp) {
        self.last_handled_due = Some(
            self.last_handled_due
                .map_or(now, |handled| handled.max(now)),
        );
    }
}

#[cfg(test)]
#[path = "schedule.tests.rs"]
mod tests;
