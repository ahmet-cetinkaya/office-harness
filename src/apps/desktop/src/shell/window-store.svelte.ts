// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentTab } from "../modules/notification";
import {
  closeView as closeViewIn,
  initialWindowState,
  openView as openViewIn,
  showAgentTab as showAgentTabIn,
  type MiddleView,
} from "./window-state";

/**
 * The window's state as runes state. The old views still own their own
 * screens, so the window starts on Agents, the view they open on.
 */
export function createWindowStore() {
  let state = $state.raw(openViewIn(initialWindowState(), "agents"));

  return {
    get state() {
      return state;
    },
    openView(view: MiddleView): void {
      state = openViewIn(state, view);
    },
    closeView(view: MiddleView): void {
      state = closeViewIn(state, view);
    },
    showAgentTab(tab: AgentTab): void {
      state = showAgentTabIn(state, tab);
    },
  };
}

export type WindowStore = ReturnType<typeof createWindowStore>;
