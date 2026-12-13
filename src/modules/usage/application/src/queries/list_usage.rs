// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage list of one period (0054 FR-005). All its rules are here: which
//! agents appear, which have no number and why, the order, and the shares.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Arc;

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use usage_domain::{NoReading, Period, PlanKey};

use crate::common::errors::UsageApplicationError;
use crate::common::interfaces::{AgentNames, ReadingState, UsageReadings, UsageStore};
use crate::common::models::{AgentPeriodUsage, ReasonRecord};

/// Shares are kept with one decimal, as tenths of a percent.
const TENTHS_PER_WHOLE: u128 = 1_000;
const TENTHS_PER_PERCENT: f64 = 10.0;

/// What a row shows in place of a share-bearing figure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowReading {
    /// The sums of the sessions with a reading; `partial` when other sessions
    /// of the agent in the period had none.
    Counted {
        counted: u64,
        cache_read: u64,
        partial: bool,
    },
    /// No session of the agent in the period had a reading.
    NoReading(ReasonRecord),
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsageRow {
    pub agent_id: AgentId,
    pub name: String,
    pub deleted: bool,
    pub plan: Option<PlanKey>,
    pub reading: RowReading,
    /// Percent of the office total with one decimal; 0 while the total is 0.
    pub share_percent: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsageList {
    pub period_start: Timestamp,
    pub total_counted: u64,
    pub total_cache_read: u64,
    /// The rows without a number, which the total does not count.
    pub uncounted_agents: usize,
    /// In the order of the list: most counted tokens first, then the rows
    /// without a number, equal counts by name.
    pub rows: Vec<UsageRow>,
}

/// Builds the usage list from the store, the agent names, and the sessions
/// that run now.
#[derive(Clone)]
pub struct ListUsageHandler {
    store: Arc<dyn UsageStore>,
    names: Arc<dyn AgentNames>,
    readings: Arc<dyn UsageReadings>,
}

impl ListUsageHandler {
    #[must_use]
    pub fn new(
        store: Arc<dyn UsageStore>,
        names: Arc<dyn AgentNames>,
        readings: Arc<dyn UsageReadings>,
    ) -> Self {
        Self {
            store,
            names,
            readings,
        }
    }

    /// # Errors
    /// `Storage` when the store cannot be read; `TimeOutOfRange` when the
    /// period start cannot be found.
    pub fn handle(
        &self,
        period: Period,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Result<UsageList, UsageApplicationError> {
        let period_start = period
            .start(now, zone)
            .ok_or(UsageApplicationError::TimeOutOfRange)?;
        let deleted_names: HashMap<AgentId, String> =
            self.store.deleted_agent_names()?.into_iter().collect();
        let mut rows = self
            .store
            .period_usage(period_start)?
            .into_iter()
            .map(|agent| self.row_of(agent, &deleted_names))
            .collect::<Result<Vec<UsageRow>, UsageApplicationError>>()?;
        rows.sort_by_cached_key(|row| (sort_key(row), row.agent_id.to_string()));
        let (total_counted, total_cache_read) = totals(&rows);
        for row in &mut rows {
            if let RowReading::Counted { counted, .. } = row.reading {
                row.share_percent = share_percent(counted, total_counted);
            }
        }
        let uncounted_agents = rows
            .iter()
            .filter(|row| matches!(row.reading, RowReading::NoReading(_)))
            .count();
        Ok(UsageList {
            period_start,
            total_counted,
            total_cache_read,
            uncounted_agents,
            rows,
        })
    }

    fn row_of(
        &self,
        agent: AgentPeriodUsage,
        deleted_names: &HashMap<AgentId, String>,
    ) -> Result<UsageRow, UsageApplicationError> {
        let (name, deleted) = match self.names.name_of(agent.agent_id)? {
            Some(name) => (name, false),
            // A delete that the usage worker has not stored yet leaves no
            // name, and the id still tells the person which agent it was.
            None => (
                deleted_names
                    .get(&agent.agent_id)
                    .cloned()
                    .unwrap_or_else(|| agent.agent_id.to_string()),
                true,
            ),
        };
        let reading = if agent.sessions_with_reading == 0 {
            RowReading::NoReading(self.latest_reason(&agent))
        } else {
            RowReading::Counted {
                counted: agent.counted,
                cache_read: agent.cache_read,
                partial: agent.sessions_without_reading > 0,
            }
        };
        Ok(UsageRow {
            agent_id: agent.agent_id,
            name,
            deleted,
            plan: agent.latest_plan,
            reading,
            share_percent: 0.0,
        })
    }

    /// The stored reason of the latest session; a running session that has
    /// stored none gives the reason of its state now.
    fn latest_reason(&self, agent: &AgentPeriodUsage) -> ReasonRecord {
        if let Some(stored) = &agent.latest_reason {
            return stored.clone();
        }
        let current = agent
            .latest_session_is_open
            .then(|| self.readings.session_usage(agent.agent_id))
            .flatten()
            .filter(|session| session.session_id == agent.latest_session_id)
            .and_then(|session| match session.state {
                ReadingState::Counting => None,
                ReadingState::Stale { reason } | ReadingState::NoSource { reason } => Some(reason),
            });
        ReasonRecord {
            code: current.unwrap_or(NoReading::NotYet),
            detail: None,
        }
    }
}

/// Rows with numbers first, most counted tokens first, then rows without a
/// number; equal keys go by name without case, as names are unique without
/// case.
fn sort_key(row: &UsageRow) -> (bool, Reverse<u64>, String) {
    let name = row.name.to_lowercase();
    match row.reading {
        RowReading::Counted { counted, .. } => (false, Reverse(counted), name),
        RowReading::NoReading(_) => (true, Reverse(0), name),
    }
}

fn totals(rows: &[UsageRow]) -> (u64, u64) {
    rows.iter()
        .filter_map(|row| match row.reading {
            RowReading::Counted {
                counted,
                cache_read,
                ..
            } => Some((counted, cache_read)),
            RowReading::NoReading(_) => None,
        })
        .fold((0, 0), |(counted, cache_read), (more, more_cache)| {
            (
                counted.saturating_add(more),
                cache_read.saturating_add(more_cache),
            )
        })
}

fn share_percent(counted: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let total = u128::from(total);
    let tenths = (u128::from(counted) * TENTHS_PER_WHOLE + total / 2) / total;
    f64::from(u32::try_from(tenths).unwrap_or(u32::MAX)) / TENTHS_PER_PERCENT
}

#[cfg(test)]
#[path = "list_usage.tests.rs"]
mod tests;
