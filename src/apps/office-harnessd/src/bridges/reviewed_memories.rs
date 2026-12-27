// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::AgentStore;
use kernel::AgentId;
use memory_domain::{Scope, ScopeKind};
use memory_presentation::review_request_text;
use schedule_application::common::interfaces::ReviewedMemories;
use schedule_domain::{ReviewedKind, ReviewedScope};

use super::MemoryReach;

/// Tells the schedules about the memories that they let an agent review
/// (0101/FR-010).
pub struct ReviewedMemoriesBridge {
    reach: Arc<MemoryReach>,
    agents: Arc<dyn AgentStore>,
}

impl ReviewedMemoriesBridge {
    #[must_use]
    pub fn new(reach: Arc<MemoryReach>, agents: Arc<dyn AgentStore>) -> Self {
        Self { reach, agents }
    }

    /// The team of the scope is archived. A failed read says no; the next look
    /// asks again.
    #[must_use]
    pub fn is_archived(&self, scope: &ReviewedScope) -> bool {
        let scope = memory_scope_of(scope);
        matches!(self.reach.scope_name(&scope), Ok(None))
            && matches!(self.reach.recorded_name(&scope), Ok(Some(_)))
    }

    /// The project or the team was deleted. A failed read says no; the next
    /// look asks again.
    #[must_use]
    pub fn is_gone(&self, scope: &ReviewedScope) -> bool {
        self.reach
            .is_deleted(&memory_scope_of(scope))
            .unwrap_or(false)
    }
}

impl ReviewedMemories for ReviewedMemoriesBridge {
    fn name(&self, scope: &ReviewedScope) -> Option<String> {
        self.reach
            .recorded_name(&memory_scope_of(scope))
            .ok()
            .flatten()
    }

    fn is_read_by(&self, scope: &ReviewedScope, agent: AgentId) -> bool {
        let is_lasting = matches!(self.agents.find(agent), Ok(Some(found)) if found.temp.is_none());
        let place = self
            .reach
            .tree_now()
            .and_then(|tree| self.reach.caller(agent, &tree));
        is_lasting && place.is_ok_and(|caller| caller.place.reaches(&memory_scope_of(scope)))
    }

    fn request_text(&self, scope: &ReviewedScope) -> String {
        review_request_text(&memory_scope_of(scope))
    }
}

#[must_use]
pub fn memory_scope_of(scope: &ReviewedScope) -> Scope {
    Scope {
        kind: match scope.kind {
            ReviewedKind::Project => ScopeKind::Project,
            ReviewedKind::Team => ScopeKind::Team,
        },
        id: scope.id.clone(),
    }
}

#[must_use]
pub fn reviewed_scope_of(scope: &Scope) -> ReviewedScope {
    ReviewedScope {
        kind: match scope.kind {
            ScopeKind::Project => ReviewedKind::Project,
            ScopeKind::Team => ReviewedKind::Team,
        },
        id: scope.id.clone(),
    }
}
