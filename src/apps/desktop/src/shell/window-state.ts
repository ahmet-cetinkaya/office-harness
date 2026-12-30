// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  DEFAULT_AGENT_TAB,
  resolveLastView,
  type AgentTab,
  type LastView,
  type SceneCheck,
} from "../modules/notification";
import type { SelectedPlace, StatusFilter } from "../modules/organization";
import type { LayoutMode } from "./layout-mode";
import { moveToSlot, normalizeOrder, placeInOrder } from "./tab-order";

export type { SelectedPlace, StatusFilter };

/** The middle views, in the order of the navigation column (0031 D6). */
export const MIDDLE_VIEWS = [
  "office",
  "organization",
  "needs-you",
  "tasks",
  "memory",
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

/** A file of an agent opened in a tab of the middle region. */
export interface FileOfAgentTab {
  kind: "file";
  agentId: string;
  path: string;
}

/** The files of an agent: its changes and its comparison (0091/FR-001). */
export interface WorkspaceTab {
  kind: "workspace";
  agentId: string;
}

/** A tab of the middle region's file group; never stored. */
export type FileTab = FileOfAgentTab | WorkspaceTab;

export interface WindowState {
  middleView: MiddleView;
  /** In the tab order; Office is always present. */
  openTabs: readonly MiddleView[];
  /**
   * Every middle view once, in the order the person set for the view tabs;
   * navigation order until a tab moves (0082/FR-007).
   */
  tabOrder: readonly MiddleView[];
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
  /** True while the card page takes the agent region's place (0104). */
  isCardPageShown: boolean;
  /** True while the middle view has a detail to show (0107/FR-009). */
  hasDetail: boolean;
  /** True from an open or a use of an agent until an item is shown again. */
  isAgentOverDetail: boolean;
  /** The stored speed check result of the Isometric office (0051/FR-006). */
  sceneCheck: SceneCheck | null;
}

export function initialWindowState(): WindowState {
  return {
    middleView: HOME_VIEW,
    openTabs: [HOME_VIEW],
    tabOrder: MIDDLE_VIEWS,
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
    isCardPageShown: false,
    hasDetail: false,
    isAgentOverDetail: false,
    sceneCheck: null,
  };
}

/** The browse view a middle view stores as the last view. */
function browseViewOf(view: MiddleView): BrowseView | null {
  return view === "office" || view === "organization" ? view : null;
}

function inTabOrder(
  order: readonly MiddleView[],
  views: readonly MiddleView[],
): MiddleView[] {
  return order.filter((view) => views.includes(view));
}

/** The tab order from a stored one; see `normalizeOrder`. */
export function tabOrderOf(stored: readonly string[] | null): MiddleView[] {
  return normalizeOrder(stored, MIDDLE_VIEWS);
}

/** The state with the tab order set and the open tabs placed by it. */
export function withTabOrder(
  state: WindowState,
  tabOrder: readonly MiddleView[],
): WindowState {
  return { ...state, tabOrder, openTabs: inTabOrder(tabOrder, state.openTabs) };
}

/** Shows a view; the view gets its tab, by the tab order, when it has none. */
export function openView(state: WindowState, view: MiddleView): WindowState {
  return {
    ...state,
    middleView: view,
    openTabs: inTabOrder(state.tabOrder, [...state.openTabs, view]),
    shownFileTab: null,
    lastBrowseView: browseViewOf(view) ?? state.lastBrowseView,
    shownRegion: "middle",
    isAgentOverDetail: false,
  };
}

/** One key per kind, agent, and path; a line feed cannot appear in an agent id. */
export function fileTabKey(tab: FileTab): string {
  return tab.kind === "file"
    ? `file\n${tab.agentId}\n${tab.path}`
    : `workspace\n${tab.agentId}`;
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

/**
 * Shows the workspace tab of an agent; it gets its tab at the front of the
 * file group when it has none (0091/FR-001).
 */
export function openWorkspaceTab(
  state: WindowState,
  agentId: string,
): WindowState {
  const tab: WorkspaceTab = { kind: "workspace", agentId };
  const existing = state.fileTabs.find((open) => isSameFileTab(open, tab));
  return {
    ...state,
    fileTabs:
      existing === undefined ? [tab, ...state.fileTabs] : state.fileTabs,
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

/**
 * Moves an open view tab into a slot among the view tabs and keeps the new
 * place in the tab order; the shown tab stays (0082/FR-003, FR-007).
 */
export function moveViewTab(
  state: WindowState,
  view: MiddleView,
  slot: number,
): WindowState {
  const from = state.openTabs.indexOf(view);
  if (from === -1) return state;
  const openTabs = moveToSlot(state.openTabs, from, slot);
  return {
    ...state,
    openTabs,
    tabOrder: placeInOrder(state.tabOrder, openTabs, view),
  };
}

/** Moves a file tab into a slot among the file tabs (0082/FR-008). */
export function moveFileTab(
  state: WindowState,
  tab: FileTab,
  slot: number,
): WindowState {
  const from = state.fileTabs.findIndex((open) => isSameFileTab(open, tab));
  if (from === -1) return state;
  return { ...state, fileTabs: moveToSlot(state.fileTabs, from, slot) };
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
    hasUnsavedSettings: false,
    agentTab: "terminal",
    shouldFocusTerminal: true,
    origin,
    shownRegion: "agent",
    isAgentOverDetail: true,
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
    hasUnsavedSettings:
      state.selectedAgentId === agentId && state.hasUnsavedSettings,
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
    isAgentOverDetail: true,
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

export function setCardPageShown(
  state: WindowState,
  isCardPageShown: boolean,
): WindowState {
  return state.isCardPageShown === isCardPageShown
    ? state
    : { ...state, isCardPageShown };
}

/** The views whose detail takes the agent region (0107/FR-009, 0119/FR-013). */
const DETAIL_VIEWS: readonly MiddleView[] = ["needs-you", "memory"];

/** True while the detail of the middle view takes the agent region. */
export function isDetailShown(state: WindowState): boolean {
  return (
    DETAIL_VIEWS.includes(state.middleView) &&
    state.shownFileTab === null &&
    state.hasDetail &&
    !state.isAgentOverDetail
  );
}

export function setHasDetail(
  state: WindowState,
  hasDetail: boolean,
): WindowState {
  return state.hasDetail === hasDetail ? state : { ...state, hasDetail };
}

/** Shows the detail again, in one region as well (0107/FR-009). */
export function showDetail(state: WindowState): WindowState {
  return { ...state, shownRegion: "agent", isAgentOverDetail: false };
}

/**
 * The person uses the agent in the agent region, so an item that arrives does
 * not take its place (0107/FR-009). The region has no use under the detail.
 */
export function useAgent(state: WindowState): WindowState {
  return state.isAgentOverDetail || isDetailShown(state)
    ? state
    : { ...state, isAgentOverDetail: true };
}

/**
 * The agent whose Terminal tab shows, or null. The one-region layout shows it
 * only while the agent region shows, and the card page hides that region. The
 * attention rule reads it together with the window's system focus (0031 D9).
 */
export function terminalAgentId(state: WindowState): string | null {
  const isAgentRegionHidden =
    state.isCardPageShown ||
    isDetailShown(state) ||
    (state.layoutMode === "one" && state.shownRegion === "middle");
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
  const ordered = withTabOrder(
    initialWindowState(),
    tabOrderOf(stored.tab_order),
  );
  return {
    ...openView(ordered, stored.view),
    selectedAgentId: plan.agent.kind === "present" ? plan.agent.agentId : null,
    agentTab: stored.agent_tab,
    sceneCheck: stored.scene_check,
  };
}

/**
 * The `last_view` value to store; open tabs are not stored (0031/A4), their
 * order is (0082/FR-007). The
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
    scene_check: state.sceneCheck,
    tab_order: [...state.tabOrder],
  };
}
