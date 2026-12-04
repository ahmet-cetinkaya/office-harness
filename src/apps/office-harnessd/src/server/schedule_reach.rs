// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_application::TreeQuery;
use hierarchy_domain::{TreeRow, is_descendant_of};
use kernel::AgentId;
use schedule_application::common::interfaces::{ReachView, ScheduleReach};
use schedule_domain::{Actor, Target};

/// Whether a schedule is a subtree schedule of `agent` (0035 D3): its target
/// is below the agent, or its new-temp parent is the agent or below it, and
/// its maker is the person, the agent, or an agent below it. Every check
/// uses ids, so a name that moved to another agent grants nothing.
#[must_use]
pub fn subtree_schedule(rows: &[TreeRow], agent: AgentId, target: &Target, maker: &Actor) -> bool {
    in_reach(rows, agent, target) && maker_in_reach(rows, agent, maker)
}

fn in_reach(rows: &[TreeRow], agent: AgentId, target: &Target) -> bool {
    match target {
        Target::Agent(target) => is_descendant_of(rows, *target, agent),
        Target::NewTemp(template) => {
            template.parent == agent || is_descendant_of(rows, template.parent, agent)
        }
    }
}

fn maker_in_reach(rows: &[TreeRow], agent: AgentId, maker: &Actor) -> bool {
    match maker {
        Actor::Person => true,
        Actor::Agent { id, .. } => *id == agent || is_descendant_of(rows, *id, agent),
    }
}

/// The reach of an agent over schedules, judged on a fresh tree for each
/// request, so a later move in the tree applies at once (0035 A8).
pub struct TreeScheduleReach {
    tree: Arc<TreeQuery>,
}

impl TreeScheduleReach {
    #[must_use]
    pub fn new(tree: Arc<TreeQuery>) -> Self {
        Self { tree }
    }
}

/// The rows of one read of the tree; `None` when the tree cannot be read,
/// which gives no reach: nothing is changed on a guess.
struct TreeView(Option<Vec<TreeRow>>);

impl ScheduleReach for TreeScheduleReach {
    fn view(&self) -> Box<dyn ReachView + '_> {
        Box::new(TreeView(self.tree.store_snapshot().ok()))
    }
}

impl ReachView for TreeView {
    fn reaches(&self, agent: AgentId, target: &Target, maker: &Actor) -> bool {
        self.0
            .as_ref()
            .is_some_and(|rows| subtree_schedule(rows, agent, target, maker))
    }
}

#[cfg(test)]
#[path = "schedule_reach.tests.rs"]
mod tests;
