// SPDX-License-Identifier: AGPL-3.0-or-later

//! Compaction module application: the ports of the compaction rule and the
//! models they use. The service that applies the rule comes with the next
//! task; the host provides every port.

pub mod common;

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the service tests of the next task use the fakes that these tests do not"
)]
mod test_support;
