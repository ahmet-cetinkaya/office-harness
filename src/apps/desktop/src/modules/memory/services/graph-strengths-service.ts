// SPDX-License-Identifier: AGPL-3.0-or-later

import { browserStorage } from "$shared/browser-storage";
import { readStrengths, type GraphStrengths } from "../models/graph-strengths";

const STORAGE_KEY = "memory-graph-strengths";

/** The window keeps the values, and the office knows nothing of them. */
export function loadStrengths(): GraphStrengths {
  try {
    return readStrengths(browserStorage()?.getItem(STORAGE_KEY) ?? null);
  } catch {
    return readStrengths(null);
  }
}

export function keepStrengths(strengths: GraphStrengths): void {
  try {
    browserStorage()?.setItem(STORAGE_KEY, JSON.stringify(strengths));
  } catch {
    // Without storage the values hold until the window closes.
  }
}
