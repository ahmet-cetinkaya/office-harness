// SPDX-License-Identifier: AGPL-3.0-or-later

/** The light that the Office view shows: by the clock, or fixed (0092/FR-007). */
export type OfficeLight = "follow" | "day" | "night";

export interface OfficeLightOption {
  value: OfficeLight;
  label: string;
}

/** The choices in the order that the Office light card shows them. */
export const OFFICE_LIGHT_CHOICES: readonly OfficeLightOption[] = [
  { value: "follow", label: "Follow the time of day" },
  { value: "day", label: "Always day" },
  { value: "night", label: "Always night" },
];

/** Nothing changes for a person who never picks (0092/FR-007). */
export const DEFAULT_OFFICE_LIGHT: OfficeLight = "follow";

/** Where the webview keeps the choice: per OS user, not office data. */
export const OFFICE_LIGHT_KEY = "office-harness.office-light";

type ChoiceStorage = Pick<Storage, "getItem" | "setItem">;

function isOfficeLight(value: unknown): value is OfficeLight {
  return OFFICE_LIGHT_CHOICES.some((choice) => choice.value === value);
}

/**
 * The saved choice, or "Follow the time of day" for a missing, empty,
 * unreadable, or unknown value (0092/FR-008).
 */
export function readSavedOfficeLight(
  storage: ChoiceStorage | null,
): OfficeLight {
  let text: string | null;
  try {
    text = storage?.getItem(OFFICE_LIGHT_KEY) ?? null;
  } catch {
    return DEFAULT_OFFICE_LIGHT;
  }
  if (!text) return DEFAULT_OFFICE_LIGHT;
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return DEFAULT_OFFICE_LIGHT;
  }
  const officeLight =
    typeof value === "object" && value !== null
      ? (value as { officeLight?: unknown }).officeLight
      : undefined;
  return isOfficeLight(officeLight) ? officeLight : DEFAULT_OFFICE_LIGHT;
}

/** Saves the choice; false when the storage refuses it (0092/FR-008). */
export function saveOfficeLight(
  storage: ChoiceStorage | null,
  choice: OfficeLight,
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(OFFICE_LIGHT_KEY, JSON.stringify({ officeLight: choice }));
    return true;
  } catch {
    return false;
  }
}
