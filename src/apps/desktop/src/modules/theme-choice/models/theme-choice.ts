// SPDX-License-Identifier: AGPL-3.0-or-later

/** The theme that the window shows. */
export type Theme = "light" | "dark";

/** The person's pick: a fixed theme, or the system setting (0083/FR-005). */
export type ThemeChoice = "system" | Theme;

export interface ThemeChoiceOption {
  value: ThemeChoice;
  label: string;
}

/** The choices in the order that the Theme card shows them. */
export const THEME_CHOICES: readonly ThemeChoiceOption[] = [
  { value: "system", label: "Match system" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

/** Nothing changes for a person who never picks (0083/A1). */
export const DEFAULT_THEME_CHOICE: ThemeChoice = "system";

/** Where the webview keeps the choice: per OS user, not office data. */
export const THEME_CHOICE_KEY = "office-harness.theme";

type ChoiceStorage = Pick<Storage, "getItem" | "setItem">;

function isThemeChoice(value: unknown): value is ThemeChoice {
  return THEME_CHOICES.some((choice) => choice.value === value);
}

/**
 * The saved choice, or "Match system" for a missing, empty, unreadable, or
 * unknown value (0083, Edge cases).
 */
export function readSavedThemeChoice(
  storage: ChoiceStorage | null,
): ThemeChoice {
  let text: string | null;
  try {
    text = storage?.getItem(THEME_CHOICE_KEY) ?? null;
  } catch {
    return DEFAULT_THEME_CHOICE;
  }
  if (!text) return DEFAULT_THEME_CHOICE;
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return DEFAULT_THEME_CHOICE;
  }
  const theme =
    typeof value === "object" && value !== null
      ? (value as { theme?: unknown }).theme
      : undefined;
  return isThemeChoice(theme) ? theme : DEFAULT_THEME_CHOICE;
}

/** Saves the choice; false when the storage refuses it (0083/FR-006). */
export function saveThemeChoice(
  storage: ChoiceStorage | null,
  choice: ThemeChoice,
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(THEME_CHOICE_KEY, JSON.stringify({ theme: choice }));
    return true;
  } catch {
    return false;
  }
}

/** The theme to show for a choice while the system asks for `systemTheme`. */
export function shownTheme(choice: ThemeChoice, systemTheme: Theme): Theme {
  return choice === "system" ? systemTheme : choice;
}
