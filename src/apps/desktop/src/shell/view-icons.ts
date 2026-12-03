// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MiddleView } from "./window-state";

/** The outline of each view's icon, drawn on a 24 by 24 grid. */
export const VIEW_ICON_PATHS: Record<MiddleView, string> = {
  office: "M4 21V4h10v17M14 9h6v12M2 21h20M8 8h2M8 12h2M8 16h2",
  agents: "M4 6h16M4 12h16M4 18h16",
  "needs-you": "M6 17v-6a6 6 0 0 1 12 0v6l2 2H4zM10 21h4",
  tasks: "M4 4h16v16H4zM9 4v16M15 4v16",
  team: "M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M17 11a3 3 0 1 0 0-6M18 14a5 5 0 0 1 4 6",
  templates: "M8 8h12v12H8zM4 16V4h12",
  temps: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2",
  schedules: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
  notifications: "M4 5h16v12H8l-4 4z",
  safety: "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z",
  settings: "M4 7h10M18 7h2M4 17h2M10 17h10M16 4v6M8 14v6",
};
