// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  createNotificationController,
  INITIAL_NOTIFICATIONS,
  type NotificationSnapshot,
} from "./state/notification-store";
export { default as NotificationsView } from "./views/notifications-view.svelte";
export { default as NotificationLiveRegion } from "./components/notification-live-region.svelte";
export {
  opensSchedules,
  rowText,
  unreadCount,
  type NotificationRow,
} from "./models/notification";
export { readLastView } from "./services/last-view-service";
export {
  AGENT_TABS,
  DEFAULT_AGENT_TAB,
  resolveLastView,
  type AgentTab,
  type LastView,
} from "./models/last-view";
export {
  createOsNotificationService,
  type OsNotificationService,
} from "./services/os-notification";
