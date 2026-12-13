// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::ScheduleId;
use schedule_domain::{LastTemp, Schedule, ScheduleCap, ScheduleChange};

use crate::common::errors::ScheduleApplicationError;
use crate::common::models::{NewRun, RunId, RunOutcome, ScheduleRun};

/// The caps that a kept change is checked against, in the same write lock as
/// the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveLimits {
    pub cap: ScheduleCap,
    /// The most schedules that one agent may have made.
    pub per_agent_cap: u32,
}

/// The kept schedules and their run history.
pub trait ScheduleStore: Send + Sync {
    /// # Errors
    /// `Storage`.
    fn list(&self) -> Result<Vec<Schedule>, ScheduleApplicationError>;

    /// # Errors
    /// `Storage`.
    fn get(&self, id: ScheduleId) -> Result<Option<Schedule>, ScheduleApplicationError>;

    /// Inserts a new schedule or replaces the one with the same id, for the
    /// office's own writes (a run, a switch off by a rule). In one
    /// transaction it checks the name without case against the other
    /// schedules, and for an insert it checks that the count stays within
    /// `cap`. A replace keeps the stored maker, last changer, and version: a
    /// run never changes them.
    ///
    /// # Errors
    /// `NameTaken`, `CapReached`, `Storage`.
    fn save(&self, schedule: &Schedule, cap: ScheduleCap) -> Result<(), ScheduleApplicationError>;

    /// Keeps a change by a window, an agent, or the office: the schedule
    /// with its maker, last changer, and version as given, and `change` in
    /// the schedule's list of changes, in one transaction. The new version
    /// must be the stored one plus one. A make checks the name, `limits.cap`,
    /// and, for an agent maker, `limits.per_agent_cap`, under the same write
    /// lock.
    ///
    /// # Errors
    /// `NameTaken`, `CapReached`, `PerAgentCapReached`, `Conflict` when the
    /// stored version is not the one before `schedule.version` or the
    /// schedule is gone, `Storage`.
    fn save_change(
        &self,
        schedule: &Schedule,
        change: &ScheduleChange,
        limits: SaveLimits,
    ) -> Result<(), ScheduleApplicationError>;

    /// The newest changes of the schedule, newest first.
    ///
    /// # Errors
    /// `Storage`.
    fn changes(&self, id: ScheduleId) -> Result<Vec<ScheduleChange>, ScheduleApplicationError>;

    /// Removes the schedule, its history, and its changes; `false` when it
    /// was not there. With `expected_version`, a stored version that differs
    /// keeps the schedule.
    ///
    /// # Errors
    /// `Conflict` for a stale `expected_version`, `Storage`.
    fn delete(
        &self,
        id: ScheduleId,
        expected_version: Option<u32>,
    ) -> Result<bool, ScheduleApplicationError>;

    /// Adds a history row and, in the same transaction, drops the schedule's
    /// settled rows beyond the newest 20; an open or waiting row stays.
    ///
    /// # Errors
    /// `Storage`.
    fn record_run(&self, run: &NewRun) -> Result<RunId, ScheduleApplicationError>;

    /// # Errors
    /// `Storage`.
    fn get_run(&self, id: RunId) -> Result<Option<ScheduleRun>, ScheduleApplicationError>;

    /// Writes the outcome of a run in one step, when the run can still take it
    /// (`RunResult::can_follow`); `false` when the row is gone or already
    /// settled, so two writers never overwrite each other.
    ///
    /// # Errors
    /// `Storage`.
    fn settle_run(&self, id: RunId, outcome: &RunOutcome)
    -> Result<bool, ScheduleApplicationError>;

    /// Keeps the temp that a run made, in the run's history row; `false` when
    /// the row is gone.
    ///
    /// # Errors
    /// `Storage`.
    fn record_run_temp(&self, id: RunId, temp: &LastTemp)
    -> Result<bool, ScheduleApplicationError>;

    /// The schedule's last 20 runs, newest first.
    ///
    /// # Errors
    /// `Storage`.
    fn history(&self, id: ScheduleId) -> Result<Vec<ScheduleRun>, ScheduleApplicationError>;

    /// Settles every open run (no result yet) and every run that waits as
    /// `failed` with `reason`, at a server start, when the queue that held
    /// them is gone, except the runs in `keep`, whose entries the start
    /// kept; returns how many.
    ///
    /// # Errors
    /// `Storage`.
    fn fail_open_runs(
        &self,
        reason: &str,
        keep: &[RunId],
    ) -> Result<usize, ScheduleApplicationError>;

    /// The ids of every run that has the result `waiting`.
    ///
    /// # Errors
    /// `Storage`.
    fn waiting_run_ids(&self) -> Result<Vec<RunId>, ScheduleApplicationError>;
}
