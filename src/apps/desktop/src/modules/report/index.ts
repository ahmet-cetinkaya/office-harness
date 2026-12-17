// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  closeReport,
  openReport,
  shownReport,
  type ReportReason,
  type ReportRequest,
} from "$shared/ui/report-request.svelte";
export { default as ReportWindow } from "./views/report-window.svelte";
export { setAgentKindsSource } from "./services/system-info";
