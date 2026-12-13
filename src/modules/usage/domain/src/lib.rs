// SPDX-License-Identifier: AGPL-3.0-or-later

//! Usage module domain: what a plan is, which tokens count, why a session has
//! no reading, and the local clock hour and day math of the usage history. No
//! I/O: every function takes the time zone as a parameter.

mod cli_session_id;
mod local_time;
mod no_reading;
mod plan_key;
mod tokens;

pub use cli_session_id::is_cli_session_id;
pub use local_time::{Period, day_start, hour_start, local_day};
pub use no_reading::NoReading;
pub use plan_key::{CLAUDE_CLI, PlanKey};
pub use tokens::{TokenCounts, TokenKind};
