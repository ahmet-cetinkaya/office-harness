// SPDX-License-Identifier: AGPL-3.0-or-later

//! Backup module infrastructure: the system clock that the export and import
//! slots read to end themselves.

mod system_clock;

pub use system_clock::SystemClock;
