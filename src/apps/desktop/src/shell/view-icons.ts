// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MiddleView } from "./window-state";

/**
 * The outline of each view's icon, drawn on a 20 by 20 grid like the mockup's
 * icon set. Rectangles are written as paths so one `<path>` draws each icon.
 */
export const VIEW_ICON_PATHS: Record<MiddleView, string> = {
  office:
    "M4 18V3h8v15M12 8h4v10M2 18h16M6.5 6h1M9 6h1M6.5 9h1M9 9h1M6.5 12h1M9 12h1M14 11h.5M14 14h.5",
  agents: "M7 5h10M7 10h10M7 15h10M3 5h.5M3 10h.5M3 15h.5",
  "needs-you": "M5 14v-4.5a5 5 0 0 1 10 0V14l1.5 2h-13zM8.5 18h3",
  tasks:
    "M3.5 3h2a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM9 3h2a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM14.5 3h2a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
  team: "M8.5 2h3a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1zM3 14h3a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1zM14 14h3a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1zM10 6v4M4.5 14v-4h11v4",
  templates:
    "M4.5 3h6A1.5 1.5 0 0 1 12 4.5v8a1.5 1.5 0 0 1-1.5 1.5h-6A1.5 1.5 0 0 1 3 12.5v-8A1.5 1.5 0 0 1 4.5 3zM8 17h8V7",
  temps: "M10 17.5a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15zM10 6v4.2l2.5 1.6",
  schedules: "M3.5 5h13v12h-13zM3.5 8.5h13M7 2.5v3M13 2.5v3",
  notifications: "M3.5 4.5h13v10H7l-3.5 3z",
  safety: "M10 2l6 2.5v5c0 4-2.7 6.8-6 8.5-3.3-1.7-6-4.5-6-8.5v-5z",
  settings:
    "M10 7.2a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.6zM10 2v2.5M10 15.5V18M2 10h2.5M15.5 10H18M4.3 4.3l1.8 1.8M13.9 13.9l1.8 1.8M4.3 15.7l1.8-1.8M13.9 6.1l1.8-1.8",
  about: "M10 17.5a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15zM10 9v5M10 6.2h.01",
};
