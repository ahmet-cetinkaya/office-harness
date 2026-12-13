// SPDX-License-Identifier: AGPL-3.0-or-later

//! The fixed reason texts of a run that did not end `done` or `sent`. The
//! hold, stopped, asleep, and expiry texts come from the modules that own them.

pub const TURN_FAILED: &str = "the CLI reported a failed turn";
pub const SESSION_ENDED: &str = "session ended";
pub const NO_END_WITHIN_TEN_MINUTES: &str = "no end within 10 minutes";
pub const SERVER_ENDED: &str = "background server ended";
pub const WITHDRAWN_BY_PERSON: &str = "withdrawn by the person";
pub const ALREADY_COMPACTED: &str = "already compacted";
pub const ALREADY_WAITS: &str = "a compaction already waits";
pub const QUEUE_FULL: &str = "the queue is full";
pub const NOT_RUNNING: &str = "not running";
pub const ASLEEP: &str = "asleep";
pub const NO_WORK: &str = "no work since the last compaction";
