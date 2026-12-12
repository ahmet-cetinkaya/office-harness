// SPDX-License-Identifier: AGPL-3.0-or-later

import type { HierarchyController } from "../../hierarchy";
import type { PanelStore } from "../../panel";
import type { SelectedPlace } from "../models/organization-tree";

/** The reason a rename was refused, or null when it was saved. */
export type RenameFailure = string | null;

/** What an inline rename field renames: a project, a team, or an agent. */
export type RenameTarget = SelectedPlace | { kind: "agent"; id: string };

/** Renames a project, a team, or an agent (FR-005); `expectedName` is the
 * name the field opened with, so a rename in another window answers a
 * conflict. */
export function renameTarget(
  target: RenameTarget,
  name: string,
  expectedName: string,
  store: PanelStore,
  hierarchy: HierarchyController,
): Promise<RenameFailure> {
  switch (target.kind) {
    case "team":
      return hierarchy.renameTeam(target.id, name, expectedName);
    case "project":
      return store.office.controller.renameProject(
        target.id,
        name,
        expectedName,
      );
    case "agent":
      return store.office.controller.renameAgent(target.id, name, expectedName);
  }
}
