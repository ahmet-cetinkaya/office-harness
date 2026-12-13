// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::{DailyTime, RunResult, ShareLevel};
use kernel::{AgentId, Timestamp};

use crate::common::errors::CompactionApplicationError;
use crate::common::models::{NewRun, Run, StoredRule};

/// The kept rules and runs of the agents.
pub trait CompactionStore: Send + Sync {
    /// # Errors
    /// `Storage`.
    fn rule(&self, agent: &AgentId) -> Result<Option<StoredRule>, CompactionApplicationError>;

    /// Keeps the two values and leaves `share_blocked` as it is.
    ///
    /// # Errors
    /// `Storage`.
    fn save_rule(
        &self,
        agent: &AgentId,
        share_level: Option<ShareLevel>,
        daily_time: Option<DailyTime>,
        at: Timestamp,
    ) -> Result<(), CompactionApplicationError>;

    /// # Errors
    /// `Storage`.
    fn set_share_blocked(
        &self,
        agent: &AgentId,
        code: Option<&str>,
        at: Timestamp,
    ) -> Result<(), CompactionApplicationError>;

    /// Keeps a run with no result and returns its id.
    ///
    /// # Errors
    /// `Storage`.
    fn insert_run(&self, run: &NewRun) -> Result<i64, CompactionApplicationError>;

    /// # Errors
    /// `Storage`.
    fn submit_run(
        &self,
        id: i64,
        at: Timestamp,
        session_reports: bool,
    ) -> Result<(), CompactionApplicationError>;

    /// Ends an open run. False when the run is not there or already ended, so
    /// a second end changes nothing.
    ///
    /// # Errors
    /// `Storage`, also when the result needs a reason and there is none.
    fn end_run(
        &self,
        id: i64,
        result: RunResult,
        reason: Option<&str>,
        at: Timestamp,
    ) -> Result<bool, CompactionApplicationError>;

    /// # Errors
    /// `Storage`.
    fn set_share_after(&self, id: i64, share: u8) -> Result<(), CompactionApplicationError>;

    /// The newest runs of the agent first, at most `limit`.
    ///
    /// # Errors
    /// `Storage`.
    fn runs(&self, agent: &AgentId, limit: usize) -> Result<Vec<Run>, CompactionApplicationError>;

    /// The runs of every agent that have no result.
    ///
    /// # Errors
    /// `Storage`.
    fn open_runs(&self) -> Result<Vec<Run>, CompactionApplicationError>;

    /// Deletes the ended runs of the agent beyond the newest `keep`, except
    /// the newest run that ended `done` or `sent`. An open run stays.
    ///
    /// # Errors
    /// `Storage`.
    fn prune(&self, agent: &AgentId, keep: usize) -> Result<(), CompactionApplicationError>;

    /// Deletes the rule and the runs of the agent.
    ///
    /// # Errors
    /// `Storage`.
    fn remove_agent(&self, agent: &AgentId) -> Result<(), CompactionApplicationError>;
}
