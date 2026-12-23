// SPDX-License-Identifier: AGPL-3.0-or-later

import type { RowKind } from "./organization-tree";

/** The rows that hold other rows by their place: all but the agent rows. */
export type PlaceKind = Exclude<RowKind, "agent">;

/**
 * The outline of each place's icon, drawn on a 20 by 20 grid in the stroke
 * style of the view icons, so one `<path>` draws each icon.
 */
export const PLACE_ICON_PATHS: Record<PlaceKind, string> = {
  // A folder, as a project is one.
  project:
    "M2.5 5.5a1 1 0 0 1 1-1h4l1.5 2h7.5a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1z",
  // Two people side by side.
  team: "M7.5 9.5a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 16.5c0-3 2.3-4.8 5.5-4.8s5.5 1.8 5.5 4.8zM13 3.9a3 3 0 0 1 0 5.2M15 12.3c1.9.7 3 2.2 3 4.2",
  // The folder with a line through it.
  no_project:
    "M2.5 5.5a1 1 0 0 1 1-1h4l1.5 2h7.5a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1zM3 18L17 3",
  // One person alone.
  no_team:
    "M10 9.5a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM4.5 16.5c0-3 2.3-4.8 5.5-4.8s5.5 1.8 5.5 4.8z",
  // A box with a lid.
  archived: "M2.5 4h15v3.5h-15zM4 7.5h12v8.5h-12zM8 10.5h4",
};
