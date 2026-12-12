// SPDX-License-Identifier: AGPL-3.0-or-later

import { get, writable, type Readable } from "svelte/store";
import type { CoreClient } from "../api";
import {
  resolveBindings,
  type ShortcutBinding,
  type ShortcutOverrides,
} from "./bindings";
import { shortcutAction } from "./actions";
import { parseShortcut, sameShortcut } from "./shortcut";

const SHORTCUTS_SETTING = "app_shortcuts";
/** The setting that held the focus shortcut before `app_shortcuts`. */
const LEGACY_FOCUS_SETTING = "focus_shortcut";
/** The old default of `focus_shortcut`, which carries no choice of the person. */
const LEGACY_FOCUS_DEFAULT = "Ctrl+Shift+F12";
const FOCUS_ACTION_ID = "focus";
const MAC_PLATFORM = /mac|iphone|ipad/i;

export interface ShortcutState {
  overrides: ShortcutOverrides;
  bindings: ShortcutBinding[];
}

/** True on macOS, where Cmd takes the place of Ctrl and Alt. */
export function isMacPlatform(): boolean {
  if (typeof navigator === "undefined") return false;
  return MAC_PLATFORM.test(navigator.platform || navigator.userAgent);
}

function stateOf(overrides: ShortcutOverrides): ShortcutState {
  return { overrides, bindings: resolveBindings(overrides, isMacPlatform()) };
}

const store = writable<ShortcutState>(stateOf({}));

/** The shortcuts, for components that show them and follow changes. */
export const shortcutState: Readable<ShortcutState> = {
  subscribe: store.subscribe,
};

/** The shortcuts now, for key handlers. */
export function currentBindings(): ShortcutBinding[] {
  return get(store).bindings;
}

/** Shows these changes at once, before or without the server. */
export function applyOverrides(overrides: ShortcutOverrides): void {
  store.set(stateOf(overrides));
}

/**
 * Reads a stored `app_shortcuts` text; a broken text holds no changes. An
 * action the app no longer has, such as the open agent keys that 0040
 * removed, is dropped, so the next save does not name it.
 */
export function readOverrides(text: string): ShortcutOverrides {
  if (text.trim() === "") return {};
  try {
    const parsed: unknown = JSON.parse(text);
    if (
      typeof parsed !== "object" ||
      parsed === null ||
      Array.isArray(parsed)
    ) {
      return {};
    }
    return Object.fromEntries(
      Object.entries(parsed).filter(
        (entry): entry is [string, string] =>
          typeof entry[1] === "string" &&
          shortcutAction(entry[0]) !== undefined,
      ),
    );
  } catch {
    return {};
  }
}

/**
 * Carries a focus shortcut that the person stored before `app_shortcuts`
 * over as the focus change, unless `app_shortcuts` already has one or the
 * stored value is the old default.
 */
export function withLegacyFocus(
  overrides: ShortcutOverrides,
  legacyFocus: string,
): ShortcutOverrides {
  if (overrides[FOCUS_ACTION_ID] !== undefined) return overrides;
  const legacy = parseShortcut(legacyFocus);
  const oldDefault = parseShortcut(LEGACY_FOCUS_DEFAULT);
  if (
    legacy === null ||
    oldDefault === null ||
    sameShortcut(legacy, oldDefault)
  ) {
    return overrides;
  }
  return { ...overrides, [FOCUS_ACTION_ID]: legacyFocus };
}

async function readSetting(client: CoreClient, key: string): Promise<string> {
  const setting = (await client.sendRequest("settings.get", { key })) as
    { value?: unknown } | null | undefined;
  return typeof setting?.value === "string" ? setting.value : "";
}

let loading: Promise<void> | null = null;

/**
 * Reads the person's shortcuts once for the whole app. Until it ends, and
 * after a failed read, the defaults apply; a failed read is not kept, so the
 * next call reads again.
 */
export function loadShortcuts(client: CoreClient): Promise<void> {
  if (loading === null) {
    const attempt = Promise.all([
      readSetting(client, SHORTCUTS_SETTING),
      readSetting(client, LEGACY_FOCUS_SETTING),
    ]).then(([stored, legacyFocus]) => {
      applyOverrides(withLegacyFocus(readOverrides(stored), legacyFocus));
    });
    loading = attempt;
    attempt.catch(() => {
      if (loading === attempt) loading = null;
    });
  }
  return loading.catch(() => {});
}

/**
 * Stores the changes on the server and applies them. A refusal rejects and
 * leaves the shortcuts as they were.
 */
export async function saveOverrides(
  client: CoreClient,
  overrides: ShortcutOverrides,
): Promise<void> {
  await client.sendRequest("settings.set", {
    key: SHORTCUTS_SETTING,
    value: JSON.stringify(overrides),
  });
  applyOverrides(overrides);
}
