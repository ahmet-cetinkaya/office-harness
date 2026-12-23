// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  buildOrganization,
  NO_PROJECT_NAME,
  NO_TEAM_NAME,
  type AgentPlace,
  type Organization,
  type OrganizationInput,
  type OrganizationRow,
  type PlaceCounts,
  type RowKind,
  type SelectedPlace,
  type StatusFilter,
} from "./models/organization-tree";
export { nextFocusKey, typeaheadKey } from "./models/tree-focus";
export { default as PlaceDetail } from "./components/place-detail.svelte";
export { default as OrganizationView } from "./views/organization-view.svelte";
export { default as ArchiveDialog } from "./components/archive-dialog.svelte";
export { default as RestoreDialog } from "./components/restore-dialog.svelte";
export { ARCHIVED_STATUS_TEXT, archivedPlaceText } from "./models/row-text";
export {
  default as RowActionHost,
  type PlaceMenu,
  type FloorEntries,
  type RowActionSubject,
} from "./components/row-action-host.svelte";
export { NO_LEAD_TEXT } from "./models/row-text";
export type { PlaceRequest } from "./components/place-dialogs.svelte";
export {
  rowActions,
  type MenuAnchor,
  type RowActionId,
} from "./models/row-actions";
export { default as RenameField } from "./components/rename-field.svelte";
export { renameTarget } from "./state/rename-target";
