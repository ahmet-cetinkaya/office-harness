// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  DEFAULT_AGENT_TAB,
  DEFAULT_OFFICE_STYLE,
  resolveLastView,
  type AgentTab,
  type LastView,
  type OfficeStyle,
  type SceneCheck,
} from "../modules/notification";
import type { SelectedPlace, StatusFilter } from "../modules/organization";
import type { LayoutMode } from "./layout-mode";

export type { SelectedPlace, StatusFilter };

/** The middle views, in the order of the navigation column (0031 D6). */
export const MIDDLE_VIEWS = [
  "office",
  "organization",
  "needs-you",
  "tasks",
  "templates",
  "temps",
  "schedules",
  "notifications",
  "settings",
  "about",
] as const;
export type MiddleView = (typeof MIDDLE_VIEWS)[number];
/** The region that shows while the window lays out one region at a time. */
export type ShownRegion = "middle" | "agent";
export type BrowseView = Extract<MiddleView, "office" | "organization">;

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

/** A file of an agent opened in a tab of the middle region; never stored. */
export interface FileTab {
  agentId: string;
  path: string;
}

export interface WindowState {
  middleView: MiddleView;
  /** In navigation order; Office is always present. */
  openTabs: readonly MiddleView[];
  /** File tabs in the order they opened, after the view tabs. */
  fileTabs: readonly FileTab[];
  /** The file tab that shows instead of the middle view, or null. */
  shownFileTab: FileTab | null;
  /** The last of Office and Organization that was shown. */
  lastBrowseView: BrowseView;
  selectedAgentId: string | null;
  /**
   * The selected project or team, or null. At most one of it and
   * `selectedAgentId` is set, so the window has one selected item; it is
   * never stored (0040/FR-003, D10).
   */
  selectedPlace: SelectedPlace | null;
  /** True while the selected agent's Settings tab has changes not saved. */
  hasUnsavedSettings: boolean;
  statusFilter: StatusFilter;
  agentTab: AgentTab;
  /**
   * True when a Terminal tab that mounts takes keyboard focus. Selecting an
   * agent without opening it clears it, so focus stays on the row or desk
   * (0031/FR-004); opening an agent and showing a tab set it.
   */
  shouldFocusTerminal: boolean;
  search: string;
  origin: Origin | null;
  /** The region of the one-region layout; the other layouts show both. */
  shownRegion: ShownRegion;
  /** The layout that the shell measured, for the attention rule (D9). */
  layoutMode: LayoutMode;
  /** The style of the Office view, stored with the last view (0051/FR-001). */
  officeStyle: OfficeStyle;
  /** The stored speed check result of the Isometric style (0051/FR-006). */
  sceneCheck: SceneCheck | null;
}

export function initialWindowState(): WindowState {
  return {
    middleView: HOME_VIEW,
    openTabs: [HOME_VIEW],
    fileTabs: [],
    shownFileTab: null,
    lastBrowseView: HOME_VIEW,
    selectedAgentId: null,
    selectedPlace: null,
    hasUnsavedSettings: false,
    statusFilter: "all",
    agentTab: DEFAULT_AGENT_TAB,
    shouldFocusTerminal: true,
    search: "",
    origin: null,
    shownRegion: "middle",
    layoutMode: "three",
    officeStyle: DEFAULT_OFFICE_STYLE,
    sceneCheck: null,
  };
}

/** The browse view a middle view stores as the last view. */
function browseViewOf(view: MiddleView): BrowseView | null {
  return view === "office" || view === "organization" ? view : null;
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
    shownFileTab: null,
    lastBrowseView: browseViewOf(view) ?? state.lastBrowseView,
    shownRegion: "middle",
  };
}

/** One key per agent and path; a line feed cannot appear in an agent id. */
export function fileTabKey(tab: FileTab): string {
  return `${tab.agentId}\n${tab.path}`;
}

export function isSameFileTab(left: FileTab, right: FileTab): boolean {
  return fileTabKey(left) === fileTabKey(right);
}

/** Shows a file tab; the file gets its tab when it has none. */
export function openFileTab(state: WindowState, tab: FileTab): WindowState {
  const existing = state.fileTabs.find((open) => isSameFileTab(open, tab));
  return {
    ...state,
    fileTabs:
      existing === undefined ? [...state.fileTabs, tab] : state.fileTabs,
    shownFileTab: existing ?? tab,
    shownRegion: "middle",
  };
}

/** Closes a file tab; closing the shown one shows the middle view again. */
export function closeFileTab(state: WindowState, tab: FileTab): WindowState {
  const isShown =
    state.shownFileTab !== null && isSameFileTab(state.shownFileTab, tab);
  return {
    ...state,
    fileTabs: state.fileTabs.filter((open) => !isSameFileTab(open, tab)),
    shownFileTab: isShown ? null : state.shownFileTab,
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
    selectedPlace: null,
    agentTab: "terminal",
    shouldFocusTerminal: true,
    origin,
    shownRegion: "agent",
  };
}

/** Shows the middle region again in the one-region layout (Back). */
export function showMiddleRegion(state: WindowState): WindowState {
  return state.shownRegion === "middle"
    ? state
    : { ...state, shownRegion: "middle" };
}

export function setLayoutMode(
  state: WindowState,
  layoutMode: LayoutMode,
): WindowState {
  return state.layoutMode === layoutMode ? state : { ...state, layoutMode };
}

/** Selects an agent and leaves the tab and the origin alone (D8). */
export function selectAgent(state: WindowState, agentId: string): WindowState {
  return {
    ...state,
    selectedAgentId: agentId,
    selectedPlace: null,
    shouldFocusTerminal: false,
  };
}

/**
 * Makes a project or a team the selected item: its detail takes the agent
 * region, which no agent's terminal then shows, and the one-region layout
 * shows that region (0040/FR-003). No agent stops; the settings that were
 * not saved leave with the agent's tabs.
 */
export function selectPlace(
  state: WindowState,
  place: SelectedPlace,
): WindowState {
  return {
    ...state,
    selectedAgentId: null,
    selectedPlace: place,
    hasUnsavedSettings: false,
    shouldFocusTerminal: false,
    origin: null,
    shownRegion: "agent",
  };
}

export function setUnsavedSettings(
  state: WindowState,
  hasUnsavedSettings: boolean,
): WindowState {
  return state.hasUnsavedSettings === hasUnsavedSettings
    ? state
    : { ...state, hasUnsavedSettings };
}

export function setStatusFilter(
  state: WindowState,
  statusFilter: StatusFilter,
): WindowState {
  return { ...state, statusFilter };
}

export function showAgentTab(state: WindowState, tab: AgentTab): WindowState {
  return { ...state, agentTab: tab, shouldFocusTerminal: true };
}

/**
 * Drops the selection and the file tabs of agents that no longer exist. An
 * archived agent stays selected, but it has no settings and no files (0044/
 * FR-005): its unsaved settings and its file tabs go.
 */
export function forgetMissingAgent(
  state: WindowState,
  agentIds: readonly string[],
  archivedAgentIds: readonly string[] = [],
): WindowState {
  const selected = state.selectedAgentId;
  const isArchived = selected !== null && archivedAgentIds.includes(selected);
  const isMissing =
    selected !== null && !agentIds.includes(selected) && !isArchived;
  const withoutSelection = isMissing
    ? {
        ...state,
        selectedAgentId: null,
        origin: null,
        hasUnsavedSettings: false,
      }
    : isArchived && state.hasUnsavedSettings
      ? { ...state, hasUnsavedSettings: false }
      : state;
  return state.fileTabs
    .filter((tab) => !agentIds.includes(tab.agentId))
    .reduce(closeFileTab, withoutSelection);
}

/**
 * The agent whose Terminal tab shows, or null. The one-region layout shows it
 * only while the agent region shows. The attention rule reads it together
 * with the window's system focus (0031 D9).
 */
export function terminalAgentId(state: WindowState): string | null {
  const isAgentRegionHidden =
    state.layoutMode === "one" && state.shownRegion === "middle";
  if (isAgentRegionHidden) return null;
  return state.agentTab === "terminal" ? state.selectedAgentId : null;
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
    officeStyle: stored.office_style,
    sceneCheck: stored.scene_check,
  };
}

/**
 * The `last_view` value to store; open tabs are not stored (0031/A4). The
 * project choice has its own owner, so the caller passes it in.
 */
export function toLastView(
  state: WindowState,
  projectChoice: string | null,
): LastView {
  return {
    project: projectChoice,
    agent: state.selectedAgentId,
    terminal_open: state.agentTab === "terminal",
    view: state.lastBrowseView,
    agent_tab: state.agentTab,
    office_style: state.officeStyle,
    scene_check: state.sceneCheck,
  };
}
