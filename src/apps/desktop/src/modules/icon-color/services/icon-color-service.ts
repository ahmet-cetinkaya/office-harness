// SPDX-License-Identifier: AGPL-3.0-or-later

import { get, writable, type Readable } from "svelte/store";
import { setAppIcon } from "../../../core/api";
import { DEFAULT_PALETTE, type IconPalette } from "../models/icon-palettes";
import { paletteStyleSheet } from "../models/palette-scheme";
import { readSavedChoice, saveChoice } from "../models/saved-choice";
import { drawEveryIconInBackground, iconPngOf } from "./icon-drawing";

export interface IconColorState {
  palette: IconPalette;
  /** The last save failed; the palette holds for this session only. */
  isSaveFailed: boolean;
}

/** What a pick did: nothing for the current choice, else whether it saved. */
export type PickOutcome = "unchanged" | "saved" | "not-saved";

const SCHEME_STYLE_ID = "icon-color-schemes";

const state = writable<IconColorState>({
  palette: DEFAULT_PALETTE,
  isSaveFailed: false,
});

/** The icon color choice, for the Settings card. */
export const iconColor: Readable<IconColorState> = {
  subscribe: state.subscribe,
};

/** Counts the draws, so a slow draw never replaces the icon of a later pick. */
let latestDraw = 0;

/** The storage of the webview, or null where reading it throws. */
function browserStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

async function showRunningIcons(palette: IconPalette): Promise<void> {
  latestDraw += 1;
  const draw = latestDraw;
  let png: Uint8Array;
  try {
    png = await iconPngOf(palette);
  } catch {
    // The running icons keep their icon; the accent still changes (0071/FR-009).
    return;
  }
  if (draw === latestDraw) await setAppIcon(png);
}

function show(palette: IconPalette): void {
  document.documentElement.dataset.iconColor = palette.id;
  void showRunningIcons(palette);
}

/**
 * Applies the saved choice before the window's first frame, without the
 * office server (0071/FR-004). Call once, before the app mounts.
 */
export function startIconColor(): void {
  const style = document.createElement("style");
  style.id = SCHEME_STYLE_ID;
  style.textContent = paletteStyleSheet();
  document.head.append(style);
  const palette = readSavedChoice(browserStorage());
  state.set({ palette, isSaveFailed: false });
  show(palette);
  void drawEveryIconInBackground();
}

/** Applies and saves a palette at once (0071/FR-002). */
export function pickIconColor(palette: IconPalette): PickOutcome {
  if (get(state).palette.id === palette.id) return "unchanged";
  show(palette);
  const isSaved = saveChoice(browserStorage(), palette);
  state.set({ palette, isSaveFailed: !isSaved });
  return isSaved ? "saved" : "not-saved";
}
