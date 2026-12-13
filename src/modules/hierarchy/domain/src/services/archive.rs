// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::hash::BuildHasher;

use kernel::{AgentId, ArchiveSetId, Timestamp};

use crate::entities::{Team, TeamId};
use crate::services::hold::Hold;
use crate::services::place_change::{KEPT_ON_ARCHIVE, KeptHold, kept_holds_with_suffix};
use crate::services::tree_rules::{TreeRow, descendants_in_tree_order, descendants_of};
use crate::value_objects::Role;

/// One archived agent as storage holds it: its last place (the place columns
/// the archive leaves as they were) and the set it was archived in (0044 D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedRow {
    pub row: TreeRow,
    pub set_id: ArchiveSetId,
}

/// The rows of the archive set that `agent_id` was archived in, as last
/// places. `None` when the agent is not archived.
pub(crate) fn rows_of_set_of(archived: &[ArchivedRow], agent_id: AgentId) -> Option<Vec<TreeRow>> {
    let picked = archived
        .iter()
        .find(|entry| entry.row.agent_id == agent_id)?;
    Some(
        archived
            .iter()
            .filter(|entry| entry.set_id == picked.set_id)
            .map(|entry| entry.row.clone())
            .collect(),
    )
}

/// The archived agents below `agent_id` by last place that were archived in
/// its set, deepest first, as a permanent delete counts and orders them
/// (0044 D9). `None` when the agent is not archived.
#[must_use]
pub fn archived_below(archived: &[ArchivedRow], agent_id: AgentId) -> Option<Vec<AgentId>> {
    let same_set = rows_of_set_of(archived, agent_id)?;
    Some(descendants_of(&same_set, agent_id))
}

/// What one archive covers (0044 FR-001): the agent and its active
/// descendants that are not temps, the temps below them, which end instead
/// of being archived, and the team of each lead in the set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchiveSet {
    /// The agent first, then its descendants, each right after its parent.
    pub agent_ids: Vec<AgentId>,
    pub temp_ids: Vec<AgentId>,
    pub team_ids: Vec<TeamId>,
}

impl ArchiveSet {
    /// True when `other` names the same agents, temps, and teams, in any
    /// order: the check of a stale question (0044 contract, stale checks).
    #[must_use]
    pub fn is_same_as(&self, other: &Self) -> bool {
        same_members(&self.agent_ids, &other.agent_ids)
            && same_members(&self.temp_ids, &other.temp_ids)
            && same_members(&self.team_ids, &other.team_ids)
    }
}

fn same_members<T: std::hash::Hash + Eq>(left: &[T], right: &[T]) -> bool {
    left.len() == right.len() && left.iter().collect::<HashSet<_>>() == right.iter().collect()
}

/// The set that archiving `agent_id` covers, over the active tree. An agent
/// without a role is not in `rows`, so it archives alone. An agent that is
/// already archived is not in `rows` either, so it is never counted again.
#[must_use]
pub fn archive_set<S: BuildHasher>(
    rows: &[TreeRow],
    teams: &[Team],
    temps: &HashSet<AgentId, S>,
    agent_id: AgentId,
) -> ArchiveSet {
    let below = descendants_in_tree_order(rows, agent_id);
    let (temp_rows, agent_rows): (Vec<&TreeRow>, Vec<&TreeRow>) = below
        .into_iter()
        .partition(|row| temps.contains(&row.agent_id));
    let mut agent_ids = vec![agent_id];
    agent_ids.extend(agent_rows.iter().map(|row| row.agent_id));
    let team_ids = rows
        .iter()
        .filter(|row| agent_ids.contains(&row.agent_id) && row.role == Some(Role::Lead))
        .filter_map(|row| row.team_id)
        .filter(|team_id| teams.iter().any(|team| team.id() == *team_id))
        .collect();
    ArchiveSet {
        agent_ids,
        temp_ids: temp_rows.iter().map(|row| row.agent_id).collect(),
        team_ids,
    }
}

/// The holds that an archive must add so that no archived agent loses a hold
/// (0044 D6, 0040/A-15): each agent of the set that has no hold of its own
/// and that a hold covered, its ancestor's included, keeps a hold of its own
/// with the setter and the reason of the nearest hold that covered it. The
/// tree after the archive is the tree with every agent of the set taken out
/// from under its parent.
#[must_use]
pub fn archive_kept_holds(
    rows: &[TreeRow],
    set_agent_ids: &[AgentId],
    holds: &[Hold],
    now: Timestamp,
) -> Vec<KeptHold> {
    let after_rows: Vec<TreeRow> = rows
        .iter()
        .map(|row| {
            let mut after = row.clone();
            if set_agent_ids.contains(&row.agent_id) {
                after.parent_agent_id = None;
            }
            after
        })
        .collect();
    let mut kept = kept_holds_with_suffix(rows, &after_rows, holds, now, KEPT_ON_ARCHIVE);
    kept.retain(|hold| set_agent_ids.contains(&hold.agent_id));
    kept
}

#[cfg(test)]
#[path = "archive.tests.rs"]
mod tests;
