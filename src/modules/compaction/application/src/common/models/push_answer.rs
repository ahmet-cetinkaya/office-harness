// SPDX-License-Identifier: AGPL-3.0-or-later

/// The answer of the queue to a compaction entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushAnswer {
    /// The entry waits at this place.
    Waiting(usize),
    Full,
    NotRunning,
    /// A hold refuses the entry, with its reason.
    Held(String),
    Closed,
}
