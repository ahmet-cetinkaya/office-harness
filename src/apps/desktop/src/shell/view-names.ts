// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MiddleView } from "./window-state";

export const VIEW_NAMES: Record<MiddleView, string> = {
  office: "Office",
  organization: "Organization",
  agents: "Agents",
  "needs-you": "Needs you",
  tasks: "Tasks",
  team: "Team",
  templates: "Templates",
  temps: "Temps",
  schedules: "Schedules",
  notifications: "Notifications",
  settings: "Settings",
  about: "About",
};

/** The views that sit apart at the bottom of the navigation region. */
export const BOTTOM_VIEWS: readonly MiddleView[] = [
  "notifications",
  "settings",
  "about",
];
