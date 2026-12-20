// SPDX-License-Identifier: AGPL-3.0-or-later

import { get, writable, type Readable } from "svelte/store";
import { browserStorage } from "../../../shared/browser-storage";
import {
  DEFAULT_OFFICE_LIGHT,
  readSavedOfficeLight,
  saveOfficeLight,
  type OfficeLight,
} from "../models/office-light";

export interface OfficeLightState {
  choice: OfficeLight;
  /** The last save failed; the choice holds for this session only. */
  isSaveFailed: boolean;
}

const state = writable<OfficeLightState>({
  choice: DEFAULT_OFFICE_LIGHT,
  isSaveFailed: false,
});

/** The Office light choice, for the Settings card and the Office view. */
export const officeLight: Readable<OfficeLightState> = {
  subscribe: state.subscribe,
};

/** Reads the saved choice. Call once, before the app mounts (0092/FR-008). */
export function startOfficeLight(): void {
  state.set({
    choice: readSavedOfficeLight(browserStorage()),
    isSaveFailed: false,
  });
}

/** Applies and saves a choice at once (0092/FR-008). */
export function pickOfficeLight(choice: OfficeLight): void {
  if (get(state).choice === choice) return;
  const isSaved = saveOfficeLight(browserStorage(), choice);
  state.set({ choice, isSaveFailed: !isSaved });
}
