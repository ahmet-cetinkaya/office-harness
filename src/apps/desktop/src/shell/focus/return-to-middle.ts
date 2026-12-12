// SPDX-License-Identifier: AGPL-3.0-or-later

import { tick } from "svelte";
import type { WindowStore } from "../window-store.svelte";
import { focusOrigin } from "./focus-targets";

/**
 * Takes the user back to the middle region: from the agent region in full
 * (the one-region layout) and from a terminal alike. Focus goes to the origin
 * of the opened agent, as the focus shortcut does (0033/FR-002).
 */
export async function returnToMiddleRegion(
  windowStore: WindowStore,
): Promise<void> {
  if (windowStore.state.shownRegion === "agent") {
    windowStore.showMiddleRegion();
    await tick();
  }
  const { origin, selectedAgentId, selectedPlace } = windowStore.state;
  focusOrigin(origin, selectedAgentId, selectedPlace);
}
