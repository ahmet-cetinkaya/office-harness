// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentTab, SceneCheck } from "../modules/notification";
import type { LayoutMode } from "./layout-mode";
import {
  closeFileTab as closeFileTabIn,
  closeView as closeViewIn,
  forgetMissingAgent as forgetMissingAgentIn,
  initialWindowState,
  moveFileTab as moveFileTabIn,
  moveViewTab as moveViewTabIn,
  openAgent as openAgentIn,
  openFileTab as openFileTabIn,
  openView as openViewIn,
  openWorkspaceTab as openWorkspaceTabIn,
  selectAgent as selectAgentIn,
  selectPlace as selectPlaceIn,
  setCardPageShown as setCardPageShownIn,
  setHasDetail as setHasDetailIn,
  showDetail as showDetailIn,
  setLayoutMode as setLayoutModeIn,
  setSearch as setSearchIn,
  setStatusFilter as setStatusFilterIn,
  setUnsavedSettings as setUnsavedSettingsIn,
  showAgentTab as showAgentTabIn,
  showMiddleRegion as showMiddleRegionIn,
  terminalAgentId,
  withTabOrder,
  type FileTab,
  type MiddleView,
  type Origin,
  type SelectedPlace,
  type StatusFilter,
  type WindowState,
  useAgent as useAgentIn,
} from "./window-state";

/** The window's state as runes state. It starts on the Office view (0031/US1). */
export function createWindowStore() {
  let state = $state.raw(initialWindowState());
  // A view the user chose before the stored one was read wins over it, and so
  // does a check result that came before it (0051).
  let hasUserSwitched = false;
  let hasUserMovedTab = false;
  let hasOwnSceneCheck = false;

  return {
    get state() {
      return state;
    },
    /** The agent whose Terminal tab shows, for the attention rule (D9). */
    get terminalAgentId(): string | null {
      return terminalAgentId(state);
    },
    openView(view: MiddleView): void {
      hasUserSwitched = true;
      state = openViewIn(state, view);
    },
    closeView(view: MiddleView): void {
      hasUserSwitched = true;
      state = closeViewIn(state, view);
    },
    openFileTab(tab: FileTab): void {
      hasUserSwitched = true;
      state = openFileTabIn(state, tab);
    },
    openWorkspaceTab(agentId: string): void {
      hasUserSwitched = true;
      state = openWorkspaceTabIn(state, agentId);
    },
    closeFileTab(tab: FileTab): void {
      state = closeFileTabIn(state, tab);
    },
    moveViewTab(view: MiddleView, slot: number): void {
      hasUserMovedTab = true;
      state = moveViewTabIn(state, view, slot);
    },
    moveFileTab(tab: FileTab, slot: number): void {
      state = moveFileTabIn(state, tab, slot);
    },
    showAgentTab(tab: AgentTab): void {
      state = showAgentTabIn(state, tab);
    },
    openAgent(agentId: string, origin: Origin | null): void {
      state = openAgentIn(state, agentId, origin);
    },
    showMiddleRegion(): void {
      state = showMiddleRegionIn(state);
    },
    setCardPageShown(isShown: boolean): void {
      state = setCardPageShownIn(state, isShown);
    },
    setHasDetail(hasDetail: boolean): void {
      state = setHasDetailIn(state, hasDetail);
    },
    showDetail(): void {
      state = showDetailIn(state);
    },
    useAgent(): void {
      state = useAgentIn(state);
    },
    setLayoutMode(mode: LayoutMode): void {
      state = setLayoutModeIn(state, mode);
    },
    selectAgent(agentId: string): void {
      state = selectAgentIn(state, agentId);
    },
    selectPlace(place: SelectedPlace): void {
      state = selectPlaceIn(state, place);
    },
    setUnsavedSettings(hasUnsavedSettings: boolean): void {
      state = setUnsavedSettingsIn(state, hasUnsavedSettings);
    },
    setStatusFilter(statusFilter: StatusFilter): void {
      state = setStatusFilterIn(state, statusFilter);
    },
    /** The one search for an agent by name, for Office and Agents (0031/A5). */
    setSearch(search: string): void {
      state = setSearchIn(state, search);
    },
    forgetMissingAgent(
      agentIds: readonly string[],
      archivedAgentIds: readonly string[],
    ): void {
      state = forgetMissingAgentIn(state, agentIds, archivedAgentIds);
    },
    /** The result of a speed check, stored with the last view (0051/FR-006). */
    setSceneCheck(check: SceneCheck): void {
      hasOwnSceneCheck = true;
      state = { ...state, sceneCheck: check };
    },
    /**
     * Applies the stored state, keeping a view, a search, and a tab order the
     * user already chose.
     */
    restore(stored: WindowState): void {
      const tabOrder = hasUserMovedTab ? state.tabOrder : stored.tabOrder;
      const restored = {
        ...stored,
        search: state.search,
        fileTabs: state.fileTabs,
        shownFileTab: state.shownFileTab,
        shownRegion: state.shownRegion,
        layoutMode: state.layoutMode,
        hasDetail: state.hasDetail,
        isAgentOverDetail: state.isAgentOverDetail,
        sceneCheck: hasOwnSceneCheck ? state.sceneCheck : stored.sceneCheck,
      };
      const kept = hasUserSwitched
        ? {
            ...restored,
            middleView: state.middleView,
            openTabs: state.openTabs,
            lastBrowseView: state.lastBrowseView,
          }
        : restored;
      state = withTabOrder(kept, tabOrder);
    },
  };
}

export type WindowStore = ReturnType<typeof createWindowStore>;
