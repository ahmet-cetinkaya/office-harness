// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  createHierarchyController,
  INITIAL_HIERARCHY,
  type HierarchyController,
} from "./state/hierarchy-controller";
export { descendantIdsOf, roleText } from "./models/hierarchy";
export {
  default as SubtreeActionDialog,
  type SubtreeActionResult,
} from "./components/subtree-action-dialog.svelte";
export { default as HierarchyAgentDialog } from "./components/hierarchy-agent-dialog.svelte";
export { default as TeamFormDialog } from "./components/team-form-dialog.svelte";
export { default as HierarchyView } from "./views/hierarchy-view.svelte";
export type {
  HierarchyTree,
  HierarchyTreeAgent,
  HierarchyTreeTeam,
} from "./models/hierarchy";
