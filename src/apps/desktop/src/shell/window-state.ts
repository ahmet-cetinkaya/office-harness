// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  DEFAULT_AGENT_TAB,
  resolveLastView,
  type AgentTab,
  type LastView,
} from "../modules/notification";

/** The middle views, in the order of the navigation column (0031 D6). */
export const MIDDLE_VIEWS = [
  "office",
  "agents",
  "needs-you",
  "tasks",
  "team",
  "templates",
  "temps",
  "schedules",
  "notifications",
  "safety",
  "settings",
] as const;
export type MiddleView = (typeof MIDDLE_VIEWS)[number];
export type BrowseView = Extract<MiddleView, "office" | "agents">;

const HOME_VIEW: BrowseView = "office";

/** The control that opened an agent: a stable key and a weak reference (D12). */
export interface Origin {
  kind: string;
  id: string;
  element?: WeakRef<HTMLElement>;
}

/** The origin of an opened agent, from the control that opened it (D12). */
export function originOf(
  kind: string,
  id: string,
  control: HTMLElement,
): Origin {
  return { kind, id, element: new WeakRef(control) };
}

export interface WindowState {
  middleView: MiddleView;
  /** In navigation order; Office is always present. */
  openTabs: readonly MiddleView[];
  /** The last of Office and Agents that was shown. */
  lastBrowseView: BrowseView;
  selectedAgentId: string | null;
  agentTab: AgentTab;
  /**
   * True when a Terminal tab that mounts takes keyboard focus. Selecting an
   * agent without opening it clears it, so focus stays on the row or desk
   * (0031/FR-004); opening an agent and showing a tab set it.
   */
  shouldFocusTerminal: boolean;
  projectChoice: string | null;
  search: string;
  origin: Origin | null;
}

export function initialWindowState(): WindowState {
  return {
    middleView: HOME_VIEW,
    openTabs: [HOME_VIEW],
    lastBrowseView: HOME_VIEW,
    selectedAgentId: null,
    agentTab: DEFAULT_AGENT_TAB,
    shouldFocusTerminal: true,
    projectChoice: null,
    search: "",
    origin: null,
  };
}

function isBrowseView(view: MiddleView): view is BrowseView {
  return view === "office" || view === "agents";
}

function inNavigationOrder(views: readonly MiddleView[]): MiddleView[] {
  return MIDDLE_VIEWS.filter((view) => views.includes(view));
}

/** Shows a view; the view gets its tab when it has none (0031 D6). */
export function openView(state: WindowState, view: MiddleView): WindowState {
  return {
    ...state,
    middleView: view,
    openTabs: inNavigationOrder([...state.openTabs, view]),
    lastBrowseView: isBrowseView(view) ? view : state.lastBrowseView,
  };
}

/** Closes a tab. Office cannot be closed; closing the shown tab shows Office. */
export function closeView(state: WindowState, view: MiddleView): WindowState {
  if (view === HOME_VIEW || !state.openTabs.includes(view)) return state;
  const closed = {
    ...state,
    openTabs: state.openTabs.filter((tab) => tab !== view),
  };
  return state.middleView === view ? openView(closed, HOME_VIEW) : closed;
}

/** Opens an agent in the Terminal tab; the middle view and project stay (D8). */
export function openAgent(
  state: WindowState,
  agentId: string,
  origin: Origin | null = null,
): WindowState {
  return {
    ...state,
    selectedAgentId: agentId,
    agentTab: "terminal",
    shouldFocusTerminal: true,
    origin,
  };
}

/** Selects an agent and leaves the tab and the origin alone (D8). */
export function selectAgent(state: WindowState, agentId: string): WindowState {
  return { ...state, selectedAgentId: agentId, shouldFocusTerminal: false };
}

export function showAgentTab(state: WindowState, tab: AgentTab): WindowState {
  return { ...state, agentTab: tab, shouldFocusTerminal: true };
}

/** Drops the selection when its agent no longer exists. */
export function forgetMissingAgent(
  state: WindowState,
  agentIds: readonly string[],
): WindowState {
  const isMissing =
    state.selectedAgentId !== null && !agentIds.includes(state.selectedAgentId);
  return isMissing ? { ...state, selectedAgentId: null, origin: null } : state;
}

/**
 * The agent whose Terminal tab shows, or null. The attention rule reads it
 * together with the window's system focus (0031 D9).
 */
export function terminalAgentId(state: WindowState): string | null {
  return state.agentTab === "terminal" ? state.selectedAgentId : null;
}

export function setProjectChoice(
  state: WindowState,
  projectChoice: string | null,
): WindowState {
  return { ...state, projectChoice };
}

export function setSearch(state: WindowState, search: string): WindowState {
  return { ...state, search };
}

/** The state to start from, given the stored last view and the office now. */
export function restoreWindowState(
  stored: LastView,
  projectIds: readonly string[],
  agentIds: readonly string[],
): WindowState {
  const plan = resolveLastView(stored, projectIds, agentIds);
  return {
    ...openView(initialWindowState(), stored.view),
    selectedAgentId: plan.agent.kind === "present" ? plan.agent.agentId : null,
    agentTab: stored.agent_tab,
    projectChoice: plan.choice,
  };
}

/** The `last_view` value to store; open tabs are not stored (0031/A4). */
export function toLastView(state: WindowState): LastView {
  return {
    project: state.projectChoice,
    agent: state.selectedAgentId,
    terminal_open: state.agentTab === "terminal",
    view: state.lastBrowseView,
    agent_tab: state.agentTab,
  };
}
