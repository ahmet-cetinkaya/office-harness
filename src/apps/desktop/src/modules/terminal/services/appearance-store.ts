// SPDX-License-Identifier: AGPL-3.0-or-later

import { writable, type Readable } from "svelte/store";
import type { CoreClient } from "../../../core/api";
import {
  DEFAULT_APPEARANCE,
  readAppearance,
  storedAppearance,
  type TerminalAppearance,
} from "../models/terminal-appearance";

const APPEARANCE_SETTING = "terminal_appearance";

const store = writable<TerminalAppearance>(DEFAULT_APPEARANCE);

/** The look of every terminal, for views that follow changes (0038/FR-003). */
export const terminalAppearance: Readable<TerminalAppearance> = {
  subscribe: store.subscribe,
};

let loading: Promise<void> | null = null;

/**
 * Reads the stored appearance once for the whole app. Until it ends, and
 * after a failed read, the defaults apply; a failed read is not kept, so the
 * next call reads again.
 */
export function loadAppearance(client: CoreClient): Promise<void> {
  if (loading === null) {
    const attempt = client
      .sendRequest("settings.get", { key: APPEARANCE_SETTING })
      .then((setting) => {
        const value = (setting as { value?: unknown } | null)?.value;
        store.set(readAppearance(typeof value === "string" ? value : ""));
      });
    loading = attempt;
    attempt.catch(() => {
      if (loading === attempt) loading = null;
    });
  }
  return loading.catch(() => {});
}

/**
 * Stores the appearance on the server and applies it to every terminal. A
 * refusal rejects and leaves the appearance as it was.
 */
export async function saveAppearance(
  client: CoreClient,
  appearance: TerminalAppearance,
): Promise<void> {
  const value = storedAppearance(appearance);
  await client.sendRequest("settings.set", { key: APPEARANCE_SETTING, value });
  store.set(readAppearance(value));
}
