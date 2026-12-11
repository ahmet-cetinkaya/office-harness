// SPDX-License-Identifier: AGPL-3.0-or-later

/** The cursor shapes xterm.js draws (0038/FR-002). */
export const CURSOR_STYLES = ["block", "underline", "bar"] as const;
export type CursorStyle = (typeof CURSOR_STYLES)[number];

/** The ranges the server takes (0038/FR-002). */
export const FONT_SIZE_MIN = 8;
export const FONT_SIZE_MAX = 32;
export const LINE_HEIGHT_MIN = 1;
export const LINE_HEIGHT_MAX = 2;
export const FONT_FAMILY_MAX_CHARACTERS = 200;
/**
 * Letters, digits, spaces, and the punctuation of a font list. xterm.js
 * writes the family into a style rule, so `;`, `{`, and `}` stay out.
 */
const FONT_LIST = /^[\p{L}\p{N} ,\-_.'"]*$/u;

/** The look of every terminal; an empty font family means the app's mono font. */
export interface TerminalAppearance {
  fontFamily: string;
  fontSize: number;
  lineHeight: number;
  cursorStyle: CursorStyle;
}

/** The mockup's terminal: 12px text on an 18px line. */
export const DEFAULT_APPEARANCE: TerminalAppearance = {
  fontFamily: "",
  fontSize: 12,
  lineHeight: 1.5,
  cursorStyle: "block",
};

function isCursorStyle(value: unknown): value is CursorStyle {
  return CURSOR_STYLES.some((style) => style === value);
}

/** True for a family the server takes; the reader checks a stored one again. */
function isFontFamily(value: unknown): value is string {
  return (
    typeof value === "string" &&
    value.length <= FONT_FAMILY_MAX_CHARACTERS &&
    FONT_LIST.test(value)
  );
}

function isNumberIn(value: unknown, min: number, max: number): value is number {
  return typeof value === "number" && value >= min && value <= max;
}

/**
 * Reads a stored `terminal_appearance` text. A field that is missing or
 * that this version cannot read keeps its default.
 */
export function readAppearance(text: string): TerminalAppearance {
  let stored: Record<string, unknown> = {};
  try {
    const parsed: unknown = JSON.parse(text);
    if (typeof parsed === "object" && parsed !== null) {
      stored = parsed as Record<string, unknown>;
    }
  } catch {
    return DEFAULT_APPEARANCE;
  }
  const fontSize = stored.font_size;
  const lineHeight = stored.line_height;
  return {
    fontFamily: isFontFamily(stored.font_family)
      ? stored.font_family
      : DEFAULT_APPEARANCE.fontFamily,
    fontSize:
      isNumberIn(fontSize, FONT_SIZE_MIN, FONT_SIZE_MAX) &&
      Number.isInteger(fontSize)
        ? fontSize
        : DEFAULT_APPEARANCE.fontSize,
    lineHeight: isNumberIn(lineHeight, LINE_HEIGHT_MIN, LINE_HEIGHT_MAX)
      ? lineHeight
      : DEFAULT_APPEARANCE.lineHeight,
    cursorStyle: isCursorStyle(stored.cursor_style)
      ? stored.cursor_style
      : DEFAULT_APPEARANCE.cursorStyle,
  };
}

/** The stored text: only the fields that differ from the defaults. */
export function storedAppearance(appearance: TerminalAppearance): string {
  const fields: Record<string, string | number> = {};
  const family = appearance.fontFamily.trim();
  if (family !== DEFAULT_APPEARANCE.fontFamily) fields.font_family = family;
  if (appearance.fontSize !== DEFAULT_APPEARANCE.fontSize) {
    fields.font_size = appearance.fontSize;
  }
  if (appearance.lineHeight !== DEFAULT_APPEARANCE.lineHeight) {
    fields.line_height = appearance.lineHeight;
  }
  if (appearance.cursorStyle !== DEFAULT_APPEARANCE.cursorStyle) {
    fields.cursor_style = appearance.cursorStyle;
  }
  return Object.keys(fields).length === 0 ? "" : JSON.stringify(fields);
}

/** The Terminal section's fields as the person types them. */
export interface AppearanceForm {
  fontFamily: string;
  fontSize: string;
  lineHeight: string;
  cursorStyle: string;
}

export function formOf(appearance: TerminalAppearance): AppearanceForm {
  return {
    fontFamily: appearance.fontFamily,
    fontSize: String(appearance.fontSize),
    lineHeight: String(appearance.lineHeight),
    cursorStyle: appearance.cursorStyle,
  };
}

/** The appearance a form names, or why the form cannot be saved. */
export function appearanceFromForm(
  form: AppearanceForm,
): TerminalAppearance | { problem: string } {
  const fontFamily = form.fontFamily.trim();
  if (!isFontFamily(fontFamily)) {
    return {
      problem: `The font family must be at most ${FONT_FAMILY_MAX_CHARACTERS} characters of letters, digits, spaces, commas, quotes, dots, hyphens, and underscores.`,
    };
  }
  const fontSize = Number(form.fontSize);
  if (
    !Number.isInteger(fontSize) ||
    !isNumberIn(fontSize, FONT_SIZE_MIN, FONT_SIZE_MAX)
  ) {
    return {
      problem: `The text size must be a whole number from ${FONT_SIZE_MIN} to ${FONT_SIZE_MAX}.`,
    };
  }
  const lineHeight = Number(form.lineHeight);
  if (!isNumberIn(lineHeight, LINE_HEIGHT_MIN, LINE_HEIGHT_MAX)) {
    return {
      problem: `The line height must be a number from ${LINE_HEIGHT_MIN} to ${LINE_HEIGHT_MAX}.`,
    };
  }
  const cursorStyle = form.cursorStyle;
  if (!isCursorStyle(cursorStyle)) {
    return {
      problem: `The cursor shape must be one of ${CURSOR_STYLES.join(", ")}.`,
    };
  }
  return {
    fontFamily,
    fontSize,
    lineHeight,
    cursorStyle,
  };
}

/** The one line that names a look without its form (0049). */
export function appearanceSummary(appearance: TerminalAppearance): string {
  const font =
    appearance.fontFamily === "" ? "App monospace font" : appearance.fontFamily;
  return `${font}, ${appearance.fontSize} px, line height ${appearance.lineHeight}, ${appearance.cursorStyle} cursor.`;
}
