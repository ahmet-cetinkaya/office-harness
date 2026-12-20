// SPDX-License-Identifier: AGPL-3.0-or-later

import { get, writable, type Readable } from "svelte/store";
import { browserStorage } from "../../../shared/browser-storage";
import {
  DEFAULT_THEME_CHOICE,
  readSavedThemeChoice,
  saveThemeChoice,
  shownTheme,
  type Theme,
  type ThemeChoice,
} from "../models/theme-choice";

export interface ThemeChoiceState {
  choice: ThemeChoice;
  /** The last save failed; the choice holds for this session only. */
  isSaveFailed: boolean;
}

const state = writable<ThemeChoiceState>({
  choice: DEFAULT_THEME_CHOICE,
  isSaveFailed: false,
});

/** The theme choice, for the Settings card. */
export const themeChoice: Readable<ThemeChoiceState> = {
  subscribe: state.subscribe,
};

/** The latest theme that the system asked for; dark until it says (0033/FR-007). */
let systemTheme: Theme = "dark";

function showTheme(): void {
  document.documentElement.dataset.theme = shownTheme(
    get(state).choice,
    systemTheme,
  );
}

/**
 * Applies the saved choice before the window's first frame (0083/FR-006).
 * Call once, before the system theme is followed and the app mounts.
 */
export function startThemeChoice(): void {
  state.set({
    choice: readSavedThemeChoice(browserStorage()),
    isSaveFailed: false,
  });
  showTheme();
}

/** Takes a report of the system setting; it shows only under "Match system". */
export function showSystemTheme(theme: Theme): void {
  systemTheme = theme;
  showTheme();
}

/** Applies and saves a choice at once (0083/FR-006). */
export function pickThemeChoice(choice: ThemeChoice): void {
  if (get(state).choice === choice) return;
  const isSaved = saveThemeChoice(browserStorage(), choice);
  state.set({ choice, isSaveFailed: !isSaved });
  showTheme();
}
