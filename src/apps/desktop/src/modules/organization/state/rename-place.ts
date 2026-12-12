// SPDX-License-Identifier: AGPL-3.0-or-later

import type { HierarchyController } from "../../hierarchy";
import type { PanelStore } from "../../panel";
import type { SelectedPlace } from "../models/organization-tree";

/** The reason a rename was refused, or null when it was saved. */
export type RenameFailure = string | null;

/** Renames a project or a team (FR-005); `expectedName` is the name the
 * field opened with, so a rename in another window answers a conflict. */
export function renamePlace(
  place: SelectedPlace,
  name: string,
  expectedName: string,
  store: PanelStore,
  hierarchy: HierarchyController,
): Promise<RenameFailure> {
  return place.kind === "team"
    ? hierarchy.renameTeam(place.id, name, expectedName)
    : store.office.controller.renameProject(place.id, name, expectedName);
}
