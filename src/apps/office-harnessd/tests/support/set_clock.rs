// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A clock of the server that the test moves.

use std::sync::atomic::{AtomicI64, Ordering};

use jiff::tz::TimeZone;
use kernel::Timestamp;
use office_harnessd::bridges::ScheduleTime;

const MINUTE_MS: i64 = 60 * 1_000;
const DAY_MS: i64 = 24 * 60 * MINUTE_MS;

#[derive(Debug)]
pub struct SetClock(AtomicI64);

impl SetClock {
    /// Starts with the real time, which the writes use. The server keeps a
    /// reference for as long as it runs.
    pub fn leak() -> &'static Self {
        let now = jiff::Timestamp::now().as_millisecond();
        Box::leak(Box::new(Self(AtomicI64::new(now))))
    }

    /// Starts at a time such as "2026-03-02T10:00:00Z".
    pub fn leak_at(time: &str) -> &'static Self {
        let time = time.parse::<jiff::Timestamp>().expect("a time");
        Box::leak(Box::new(Self(AtomicI64::new(time.as_millisecond()))))
    }

    pub fn pass_minutes(&self, minutes: i64) {
        self.0.fetch_add(minutes * MINUTE_MS, Ordering::SeqCst);
    }

    pub fn pass_days(&self, days: i64) {
        self.0.fetch_add(days * DAY_MS, Ordering::SeqCst);
    }
}

impl ScheduleTime for SetClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst))
    }

    fn zone(&self) -> TimeZone {
        TimeZone::UTC
    }
}
