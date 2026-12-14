// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::ScheduleId;
use schedule_domain::LastTemp;

use crate::common::errors::ScheduleApplicationError;
use crate::common::interfaces::ScheduleStore;
use crate::common::models::{NewRun, RunId, RunOutcome, RunResult, ScheduleRun};

/// The reason of a run that is skipped because the previous one is not over.
pub const WAITING_REASON: &str = "previous run still waiting";
/// The reason of an open run at a server start.
pub const SETTLED_AT_START_REASON: &str = "the server stopped";

/// Opens and settles the runs of the history, and says when a new run must
/// skip because an earlier one is not settled.
#[derive(Clone)]
pub struct RunBook {
    store: Arc<dyn ScheduleStore>,
}

impl RunBook {
    #[must_use]
    pub fn new(store: Arc<dyn ScheduleStore>) -> Self {
        Self { store }
    }

    /// The reason a new run of the schedule is `skipped`, when an earlier run
    /// is still open or has the result `waiting`.
    ///
    /// # Errors
    /// `Storage`.
    pub fn skip_reason(
        &self,
        schedule_id: ScheduleId,
    ) -> Result<Option<&'static str>, ScheduleApplicationError> {
        let is_unsettled = |run: &ScheduleRun| {
            run.outcome
                .as_ref()
                .is_none_or(|outcome| outcome.result == RunResult::Waiting)
        };
        let history = self.store.history(schedule_id)?;
        Ok(history.iter().any(is_unsettled).then_some(WAITING_REASON))
    }

    /// Adds a history row (an open run, or a final row such as a missed entry).
    ///
    /// # Errors
    /// `Storage`.
    pub fn open(&self, run: &NewRun) -> Result<RunId, ScheduleApplicationError> {
        self.store.record_run(run)
    }

    /// Keeps the temp that the run made in the run's history row, so the
    /// history names it after the run settles.
    ///
    /// # Errors
    /// `NotFound` for an unknown run, `Storage`.
    pub fn note_temp(&self, id: RunId, temp: &LastTemp) -> Result<(), ScheduleApplicationError> {
        if self.store.record_run_temp(id, temp)? {
            return Ok(());
        }
        Err(ScheduleApplicationError::NotFound(format!(
            "run {} does not exist",
            id.0
        )))
    }

    /// Writes the result of a run in one step, by the rule of
    /// `RunResult::can_follow`.
    ///
    /// # Errors
    /// `NotFound` for an unknown run, `RunSettled` for a result that the run
    /// cannot take, `Storage`.
    pub fn settle(&self, id: RunId, outcome: &RunOutcome) -> Result<(), ScheduleApplicationError> {
        if self.store.settle_run(id, outcome)? {
            return Ok(());
        }
        // The store wrote nothing: the row is gone or cannot take the result.
        match self.store.get_run(id)? {
            None => Err(ScheduleApplicationError::NotFound(format!(
                "run {} does not exist",
                id.0
            ))),
            Some(_) => Err(ScheduleApplicationError::RunSettled(format!(
                "run {} cannot change to {}",
                id.0,
                outcome.result.as_str()
            ))),
        }
    }

    /// Fails every open run and every run that waits at a server start,
    /// except the runs in `keep`: the queue that held them is gone, and
    /// nothing is started again. A kept run stays `waiting` because its entry
    /// was kept across the restart.
    ///
    /// # Errors
    /// `Storage`.
    pub fn fail_open_runs_except(&self, keep: &[RunId]) -> Result<usize, ScheduleApplicationError> {
        self.store.fail_open_runs(SETTLED_AT_START_REASON, keep)
    }

    /// The ids of every run that waits for its directive to be typed.
    ///
    /// # Errors
    /// `Storage`.
    pub fn waiting_run_ids(&self) -> Result<Vec<RunId>, ScheduleApplicationError> {
        self.store.waiting_run_ids()
    }
}

#[cfg(test)]
#[path = "run_book.tests.rs"]
mod tests;
