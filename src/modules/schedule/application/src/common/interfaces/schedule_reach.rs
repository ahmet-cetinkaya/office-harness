// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use schedule_domain::{Actor, Target};

/// Whether a schedule is in the reach of an agent. The tree is not known to
/// this module, so the host answers.
pub trait ScheduleReach: Send + Sync {
    /// True when `target` is below `agent`, or the new-temp parent is the
    /// agent or below it, and `maker` is the person, the agent, or an agent
    /// below it.
    fn reaches(&self, agent: AgentId, target: &Target, maker: &Actor) -> bool;
}
