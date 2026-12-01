// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentTab } from "../modules/notification";
import {
  closeView as closeViewIn,
  forgetMissingAgent as forgetMissingAgentIn,
  initialWindowState,
  openAgent as openAgentIn,
  openView as openViewIn,
  selectAgent as selectAgentIn,
  showAgentTab as showAgentTabIn,
  terminalAgentId,
  type MiddleView,
  type Origin,
  type WindowState,
} from "./window-state";

/**
 * The window's state as runes state. It starts on Agents, because 120 of the
 * older end-to-end specs open the window and expect the agent list; the
 * Office default of 0031/US1 comes with their rewrite.
 */
export function createWindowStore() {
  let state = $state.raw(openViewIn(initialWindowState(), "agents"));
  // A view the user chose before the stored one was read wins over it.
  let hasUserSwitched = false;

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
    showAgentTab(tab: AgentTab): void {
      state = showAgentTabIn(state, tab);
    },
    openAgent(agentId: string, origin: Origin | null): void {
      state = openAgentIn(state, agentId, origin);
    },
    selectAgent(agentId: string): void {
      state = selectAgentIn(state, agentId);
    },
    forgetMissingAgent(agentIds: readonly string[]): void {
      state = forgetMissingAgentIn(state, agentIds);
    },
    /** Applies the stored state, keeping a view the user already chose. */
    restore(stored: WindowState): void {
      state = hasUserSwitched
        ? {
            ...stored,
            middleView: state.middleView,
            openTabs: state.openTabs,
            lastBrowseView: state.lastBrowseView,
          }
        : stored;
    },
  };
}

export type WindowStore = ReturnType<typeof createWindowStore>;
