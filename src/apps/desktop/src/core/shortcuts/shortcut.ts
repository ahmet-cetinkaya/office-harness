// SPDX-License-Identifier: AGPL-3.0-or-later

const SEPARATOR = "+";
const MODIFIER_NAMES = ["ctrl", "control", "alt", "shift", "meta", "cmd"];
const KEY_ALIASES: Record<string, string> = {
  esc: "escape",
  space: " ",
  up: "arrowup",
  down: "arrowdown",
  left: "arrowleft",
  right: "arrowright",
};
/** `KeyboardEvent.key` values of a modifier pressed alone. */
const MODIFIER_KEYS = [
  "control",
  "shift",
  "alt",
  "altgraph",
  "meta",
  "os",
  "capslock",
];
const LETTER_OR_DIGIT = /^[a-z0-9]$/;
const LETTER_CODE = /^Key([A-Z])$/;
const DIGIT_CODE = /^Digit(\d)$/;
const NUMPAD_DIGIT_CODE = /^Numpad(\d)$/;
/** Key names whose display differs from capitalizing the first letter. */
const KEY_DISPLAY: Record<string, string> = {
  " ": "Space",
  escape: "Esc",
  arrowup: "Up",
  arrowdown: "Down",
  arrowleft: "Left",
  arrowright: "Right",
};

export interface Shortcut {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
  /** The lower-case key name, as `pressedKey` reads it from an event. */
  key: string;
}

export type ShortcutEvent = Pick<
  KeyboardEvent,
  "key" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey"
> &
  Partial<Pick<KeyboardEvent, "code">>;

/**
 * Reads text such as "Ctrl+Shift+K" or "Cmd+1": modifiers first, the key
 * last. "Cmd" is another name for "Meta". Returns null when the text names
 * no key, or only a modifier.
 */
export function parseShortcut(text: string): Shortcut | null {
  const parts = text.split(SEPARATOR).map((part) => part.trim().toLowerCase());
  const key = parts.pop();
  if (key === undefined || key === "" || MODIFIER_NAMES.includes(key)) {
    return null;
  }
  return {
    ctrl: parts.includes("ctrl"),
    alt: parts.includes("alt"),
    shift: parts.includes("shift"),
    meta: parts.includes("meta") || parts.includes("cmd"),
    key: KEY_ALIASES[key] ?? key,
  };
}

/**
 * The key an event names, independent of the keyboard layout where that
 * matters: a top-row digit is its digit also when Shift or the layout
 * (AZERTY) gives another character, and a letter key that a modifier turns
 * into another character (Option on macOS, a non-Latin layout) is its
 * letter. A number-pad digit stays apart from the top row, so Alt and a
 * number-pad code on Windows never press a digit shortcut.
 */
export function pressedKey(event: ShortcutEvent): string {
  const code = event.code ?? "";
  const digit = DIGIT_CODE.exec(code);
  if (digit !== null) return digit[1] ?? "";
  const numpadDigit = NUMPAD_DIGIT_CODE.exec(code);
  if (numpadDigit !== null) return `numpad${numpadDigit[1] ?? ""}`;
  const key = event.key.toLowerCase();
  if (LETTER_OR_DIGIT.test(key)) return key;
  const letter = LETTER_CODE.exec(code);
  if (letter !== null) return (letter[1] ?? "").toLowerCase();
  return key;
}

/** True when the event has exactly the shortcut's modifiers and key. */
export function matchesShortcut(
  shortcut: Shortcut,
  event: ShortcutEvent,
): boolean {
  return (
    event.ctrlKey === shortcut.ctrl &&
    event.altKey === shortcut.alt &&
    event.shiftKey === shortcut.shift &&
    event.metaKey === shortcut.meta &&
    pressedKey(event) === shortcut.key
  );
}

/** True when both name the same modifiers and key. */
export function sameShortcut(first: Shortcut, second: Shortcut): boolean {
  return (
    first.key === second.key &&
    first.ctrl === second.ctrl &&
    first.alt === second.alt &&
    first.shift === second.shift &&
    first.meta === second.meta
  );
}

/** The shortcut a key press names, or null while only a modifier is down. */
export function shortcutFromEvent(event: ShortcutEvent): Shortcut | null {
  if (MODIFIER_KEYS.includes(event.key.toLowerCase())) return null;
  return {
    ctrl: event.ctrlKey,
    alt: event.altKey,
    shift: event.shiftKey,
    meta: event.metaKey,
    key: pressedKey(event),
  };
}

function displayKey(key: string): string {
  return KEY_DISPLAY[key] ?? key.charAt(0).toUpperCase() + key.slice(1);
}

/**
 * The text of a shortcut in the form `parseShortcut` reads back, such as
 * "Ctrl+Shift+K". Meta shows as "Cmd" on macOS and as "Meta" elsewhere.
 */
export function formatShortcut(shortcut: Shortcut, isMac: boolean): string {
  const parts: string[] = [];
  if (shortcut.ctrl) parts.push("Ctrl");
  if (shortcut.meta) parts.push(isMac ? "Cmd" : "Meta");
  if (shortcut.alt) parts.push("Alt");
  if (shortcut.shift) parts.push("Shift");
  parts.push(displayKey(shortcut.key));
  return parts.join(SEPARATOR);
}
