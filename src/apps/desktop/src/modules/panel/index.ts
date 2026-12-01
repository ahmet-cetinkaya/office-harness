// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  createPanelStore,
  type OpenView,
  type PanelStore,
} from "./state/panel-store.svelte";
export { default as PanelView } from "./views/panel-view.svelte";
export { default as NeedsYouView } from "./views/needs-you-view.svelte";
export { default as SettingsView } from "./views/settings-view.svelte";
export { default as ProjectSwitcher } from "../../shared/ui/project-switcher.svelte";
export { matchesAgentName } from "./models/name-matcher";
export {
  agentHierarchy,
  type AgentHierarchy,
  ALL_PROJECTS,
  effectiveChoice,
  hierarchyText,
  needsYouRowsOf,
  projectNameOf,
  visibleAgents,
} from "./models/panel";
export { default as AgentSwitcherDialog } from "./components/agent-switcher-dialog.svelte";
