// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  createHierarchyController,
  INITIAL_HIERARCHY,
  type HierarchyController,
  type PlaceChangeOutcome,
} from "./state/hierarchy-controller";
export { createHierarchyService } from "./services/hierarchy-service";
export type { NewTeam } from "./services/hierarchy-service";
export type {
  CoveredAgent,
  KeptHold,
  PlaceChangeResult,
} from "./models/place-change";
export {
  agentsWithoutActiveTeam,
  archiveExpectationOf,
  restoreExpectationOf,
  type RestoreExpectation,
} from "./models/archive-question";
export { countAgentsText, deletedText } from "./models/confirmations";
export {
  archivedDescendantIdsOf,
  archivedSubjectOf,
  descendantIdsOf,
  HIERARCHY_REFUSAL_LEAD,
  memberParentId,
  roleText,
  teamAgentIds,
} from "./models/hierarchy";
export {
  byNameIgnoringCase,
  NO_PROJECT_NAME,
  teamsByProject,
  type ProjectTeams,
} from "./models/project-teams";
export {
  default as SubtreeActionDialog,
  type ArchivedSubject,
  type SubtreeActionResult,
} from "./components/subtree-action-dialog.svelte";
export { default as TeamFormDialog } from "./components/team-form-dialog.svelte";
export type {
  HierarchyTree,
  HierarchyTreeAgent,
  HierarchyTreeTeam,
} from "./models/hierarchy";
