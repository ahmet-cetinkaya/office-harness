// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MiddleView } from "./window-state";

/**
 * The outline of each view's icon, drawn on a 20 by 20 grid like the mockup's
 * icon set. Rectangles are written as paths so one `<path>` draws each icon.
 */
export const VIEW_ICON_PATHS: Record<MiddleView, string> = {
  office:
    "M4 18V3h8v15M12 8h4v10M2 18h16M6.5 6h1M9 6h1M6.5 9h1M9 9h1M6.5 12h1M9 12h1M14 11h.5M14 14h.5",
  // A root over three rows that step in, as the tree of the view does.
  organization:
    "M3 3h5v3H3zM5.5 6v11M5.5 9.5h3M9 8h8v3H9zM5.5 15.5h3M9 14h8v3H9z",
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
  // A gear with 8 teeth; the old circle with rays read as a sun (0049).
  settings:
    "M8.5 3.9L8.7 1.9L11.3 1.9L11.5 3.9L13.2 4.6L14.8 3.4L16.6 5.2L15.4 6.8L16.1 8.5L18.1 8.7L18.1 11.3L16.1 11.5L15.4 13.2L16.6 14.8L14.8 16.6L13.2 15.4L11.5 16.1L11.3 18.1L8.7 18.1L8.5 16.1L6.8 15.4L5.2 16.6L3.4 14.8L4.6 13.2L3.9 11.5L1.9 11.3L1.9 8.7L3.9 8.5L4.6 6.8L3.4 5.2L5.2 3.4L6.8 4.6zM10 7.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
  about: "M10 17.5a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15zM10 9v5M10 6.2h.01",
};
