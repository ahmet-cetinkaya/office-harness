// SPDX-License-Identifier: AGPL-3.0-or-later

/// The most schedules that one agent may have made. The host reads the stored
/// value at each save, so a changed cap applies to the next make.
pub trait AgentCapSource: Send + Sync {
    fn per_agent_cap(&self) -> u32;
}
