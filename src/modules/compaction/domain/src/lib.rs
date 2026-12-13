// SPDX-License-Identifier: AGPL-3.0-or-later

//! Compaction module domain: the share level and the daily time of a
//! compaction rule, the texts of a rule and a trigger, how a run ends, and the
//! share level state machine. No I/O.

mod daily_time;
pub mod reasons;
mod rule;
mod run_actor;
mod run_result;
mod share_level;
mod share_level_state;
mod trigger;

pub use daily_time::{DailyTime, DailyTimeError};
pub use rule::{Rule, RuleText};
pub use run_actor::RunActor;
pub use run_result::RunResult;
pub use share_level::{SHARE_LEVEL_MAX, SHARE_LEVEL_MIN, ShareLevel, ShareLevelError};
pub use share_level_state::{LastResult, ShareLevelState};
pub use trigger::{Trigger, TriggerText};
