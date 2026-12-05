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
const CHANGED_MEANWHILE: &str = "the schedule changed while the run started";
const SWITCH_OFF_FAILED: &str = "the schedule could not be switched off";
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

/// True for the words of a switch off that the person was told already, so
/// the withdrawal of a waiting directive for that loss tells nothing more.
pub(super) fn is_loss_notice(reason: &str) -> bool {
    [MAKER_GONE, MAKER_ROLE, OUT_OF_SUBTREE, AGENT_SWITCH_OFF]
        .iter()
        .any(|loss| loss.notice == reason)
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

    /// The check of the maker, for the start of a run and again right before
    /// each side effect of it, because a delete or a move of the tree may
    /// come between. It is idempotent: the switch off and its notice happen
    /// once.
    pub(super) fn maker_ended(&self, schedule: &Schedule) -> Option<Ended> {
        let maker = schedule.maker.agent_id().filter(|_| schedule.switched_on)?;
        let rows = match self.tree_for_maker_check() {
            Ok(rows) => rows,
            Err(message) => return Some(Ended::failed(message)),
        };
        match self.current_loss(schedule, &rows) {
            Err(message) => return Some(Ended::failed(message)),
            Ok(Some(_)) => return Some(self.end_for_loss(schedule)),
            Ok(None) => {}
        }
        self.parts
            .holds
            .scheduled_refusal(maker, &rows)
            .map(Ended::refused_by_hold)
    }

    /// Why a directive of a run that waits in a queue may not be typed now:
    /// the maker of the schedule as the run saw it lost standing, or the
    /// check could not tell. `None` for a schedule of the person, which needs
    /// no read at all, for a maker that stands, and for a run of a schedule
    /// that was off when it began: a Run now of an off schedule is the
    /// person's own act, and `maker_ended` leaves an off schedule alone too.
    /// The schedule may be deleted or changed since, and the run stays judged
    /// by what it began with.
    pub(super) fn waiting_refusal(&self, run_schedule: &Schedule) -> Option<String> {
        let is_agents_run = run_schedule.maker.agent_id().is_some();
        if !is_agents_run || !run_schedule.switched_on {
            return None;
        }
        let rows = match self.tree_for_maker_check() {
            Ok(rows) => rows,
            Err(message) => return Some(message),
        };
        match self.current_loss(run_schedule, &rows) {
            Ok(loss) => loss.map(|loss| loss.notice.to_owned()),
            Err(message) => Some(message),
        }
    }

    fn tree_for_maker_check(&self) -> Result<Vec<TreeRow>, String> {
        self.parts
            .tree
            .store_snapshot()
            .map_err(|error| format!("the maker check cannot read the tree: {error}"))
    }

    /// The loss of standing by the tree or by the agent switch. An unreadable
    /// switch is no choice of the person: it gives an error, and nothing is
    /// switched off.
    fn current_loss(&self, schedule: &Schedule, rows: &[TreeRow]) -> Result<Option<Loss>, String> {
        match self.standing_loss(schedule, rows) {
            Some(loss) => Ok(Some(loss)),
            None => self.switch_loss(schedule),
        }
    }

    fn switch_loss(&self, schedule: &Schedule) -> Result<Option<Loss>, String> {
        if schedule.maker.agent_id().is_none() {
            return Ok(None);
        }
        let allowed = self
            .parts
            .agent_settings
            .read_agents_manage_schedules()
            .map_err(|error| {
                let message = format!("the maker check cannot read the agent switch: {error}");
                self.parts.log.error(&message);
                message
            })?;
        Ok((!allowed).then_some(AGENT_SWITCH_OFF))
    }

    /// Ends the run for a loss of standing. The tree and the schedule are
    /// read again inside the lock, and the schedule goes off on the loss that
    /// they show now, so an edit of the person or a move of the tree that
    /// came between the round and the run is not switched off by a stale
    /// view. A schedule that is off or deleted by now was told already: the
    /// run ends as skipped, not with the words of a notice that nobody gets.
    /// Only a failed save of the switch off needs a notice of its own.
    fn end_for_loss(&self, schedule: &Schedule) -> Ended {
        let _locked = self.lock_schedules();
        let current = match self.parts.store.get(schedule.id) {
            Ok(Some(current)) if current.switched_on => current,
            Ok(_) => return Ended::skipped(CHANGED_MEANWHILE),
            Err(error) => return Ended::failed(error.to_string()),
        };
        let rows = match self.tree_for_maker_check() {
            Ok(rows) => rows,
            Err(message) => return Ended::failed(message),
        };
        match self.current_loss(&current, &rows) {
            Err(message) => Ended::failed(message),
            Ok(None) => Ended::skipped(CHANGED_MEANWHILE),
            Ok(Some(now)) if self.switch_off_by_office(&current, now.reason, now.notice) => {
                Ended::switched_off(now.notice)
            }
            Ok(Some(_)) => Ended::failed(SWITCH_OFF_FAILED),
        }
    }
}

#[cfg(test)]
#[path = "schedule_maker.tests.rs"]
mod tests;
