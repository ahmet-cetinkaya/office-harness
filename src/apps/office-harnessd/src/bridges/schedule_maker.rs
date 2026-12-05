// SPDX-License-Identifier: AGPL-3.0-or-later

//! The standing of the maker of an agent-made schedule (0035 D9, D10): the
//! scan after a delete or a change of the tree, and the check before each
//! run. A schedule of the person has no maker, so none of this touches it.

use hierarchy_domain::{Role, TreeRow};
use kernel::AgentId;
use schedule_domain::{OffReason, Schedule};

use super::ScheduleBridge;
use super::schedule_agent_changes::AGENT_SWITCH_OFF_NOTICE;
use super::schedule_bridge::followed_agent;
use super::schedule_run_job::Ended;
use crate::server::subtree_schedule;

const MAKER_GONE_NOTICE: &str = "its maker was deleted, so the schedule is off";
const MAKER_ROLE_NOTICE: &str = "its maker is no longer a CEO or team lead, so the schedule is off";
const OUT_OF_SUBTREE_NOTICE: &str =
    "its target or parent is no longer in the subtree of its maker, so the schedule is off";

/// Why an agent-made schedule may not go on: the off reason and the words of
/// the notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Loss {
    pub(super) reason: OffReason,
    pub(super) notice: &'static str,
}

const MAKER_GONE: Loss = Loss {
    reason: OffReason::MakerGone,
    notice: MAKER_GONE_NOTICE,
};
const MAKER_ROLE: Loss = Loss {
    reason: OffReason::MakerRole,
    notice: MAKER_ROLE_NOTICE,
};
const OUT_OF_SUBTREE: Loss = Loss {
    reason: OffReason::OutOfSubtree,
    notice: OUT_OF_SUBTREE_NOTICE,
};
const AGENT_SWITCH_OFF: Loss = Loss {
    reason: OffReason::AgentSwitchOff,
    notice: AGENT_SWITCH_OFF_NOTICE,
};

/// Which of the agents that an agent-made schedule names still exist.
#[derive(Debug, Clone, Copy)]
pub(super) struct Presence {
    pub(super) maker: bool,
    /// The target, or the parent of a new-temp schedule.
    pub(super) followed: bool,
}

/// The loss of standing that the tree and the agents show, or `None` when the
/// maker stands. A followed agent that is gone is no loss of the maker: the
/// switch off for a removed target tells that.
pub(super) fn loss_of_standing(
    rows: &[TreeRow],
    schedule: &Schedule,
    present: Presence,
) -> Option<Loss> {
    let maker = schedule.maker.agent_id()?;
    if !present.maker {
        return Some(MAKER_GONE);
    }
    if !is_ceo_or_lead(rows, maker) {
        return Some(MAKER_ROLE);
    }
    let in_subtree = subtree_schedule(rows, maker, &schedule.target, &schedule.maker);
    (present.followed && !in_subtree).then_some(OUT_OF_SUBTREE)
}

fn is_ceo_or_lead(rows: &[TreeRow], agent: AgentId) -> bool {
    rows.iter()
        .any(|row| row.agent_id == agent && matches!(row.role, Some(Role::Ceo | Role::Lead)))
}

impl ScheduleBridge {
    /// The loss of standing of a schedule that is on, for the scan after a
    /// delete or a change of the tree. `None` for a schedule that is off, a
    /// schedule of the person, or a tree that could not be read.
    pub(super) fn loss_of_maker(
        &self,
        schedule: &Schedule,
        rows: Option<&[TreeRow]>,
    ) -> Option<Loss> {
        let rows = rows.filter(|_| schedule.switched_on)?;
        self.standing_loss(schedule, rows)
    }

    fn standing_loss(&self, schedule: &Schedule, rows: &[TreeRow]) -> Option<Loss> {
        let maker = schedule.maker.agent_id()?;
        let (followed, _) = followed_agent(schedule);
        let present = Presence {
            maker: !self.target_is_gone(maker),
            followed: !self.target_is_gone(followed),
        };
        loss_of_standing(rows, schedule, present)
    }

    /// The check before a run of an agent-made schedule that is on: `None`
    /// lets the run go on. A hold on the maker refuses the run; any other
    /// loss makes no run and switches the schedule off with its reason
    /// (FR-009).
    pub(super) async fn recheck_maker(&self, schedule: &Schedule) -> Option<Ended> {
        schedule.maker.agent_id()?;
        let owned = schedule.clone();
        self.blocking(move |bridge| bridge.maker_ended(&owned))
            .await
            .unwrap_or_else(|message| Some(Ended::failed(message)))
    }

    fn maker_ended(&self, schedule: &Schedule) -> Option<Ended> {
        let maker = schedule.maker.agent_id().filter(|_| schedule.switched_on)?;
        let rows = match self.parts.tree.store_snapshot() {
            Ok(rows) => rows,
            Err(error) => {
                return Some(Ended::failed(format!(
                    "the maker check cannot read the tree: {error}"
                )));
            }
        };
        let loss = self
            .standing_loss(schedule, &rows)
            .or_else(|| self.switch_loss(schedule));
        if let Some(loss) = loss {
            self.switch_off_if_still_on(schedule, loss);
            return Some(Ended::switched_off(loss.notice));
        }
        self.parts
            .holds
            .scheduled_refusal(maker, &rows)
            .map(Ended::refused_by_hold)
    }

    fn switch_loss(&self, schedule: &Schedule) -> Option<Loss> {
        let is_agent_made = schedule.maker.agent_id().is_some();
        (is_agent_made && !self.parts.agent_settings.agents_manage_schedules())
            .then_some(AGENT_SWITCH_OFF)
    }

    /// Switches the schedule off unless an edit or a switch of the person
    /// came between the round and the run.
    fn switch_off_if_still_on(&self, schedule: &Schedule, loss: Loss) {
        let _locked = self.lock_schedules();
        let Ok(Some(current)) = self.parts.store.get(schedule.id) else {
            return;
        };
        if current.switched_on {
            self.switch_off_by_office(&current, loss.reason, loss.notice);
        }
    }
}

#[cfg(test)]
#[path = "schedule_maker.tests.rs"]
mod tests;
