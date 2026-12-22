// SPDX-License-Identifier: AGPL-3.0-or-later

/** What the office answers for the CEO guide (0073 contract). */
export interface CeoGuideView {
  source: "default" | "custom";
  text: string;
  length: number;
  saved_at: number | null;
  has_newer_default: boolean;
  default_text: string;
}

export const GUIDE_MAX_CHARS = 4000;
/** The count is spoken once when the text passes this length (0073 UX). */
export const NEAR_LIMIT_CHARS = 3800;

/** The rules of a save, in the words of the office (0073 FR-005). */
export const RULE_CONTROL_CHARACTER =
  "A guide holds line breaks and no other control character";
export const RULE_TOO_LONG = "A guide has at most 4,000 characters";
export const RULE_BLANK = "A guide cannot be blank";

export const GUIDE_SUMMARY =
  "What every CEO is told about the office, first in its briefing.";
export const GUIDE_HELP_TEXT =
  "The guide teaches each CEO what the office is, which requests it may send, what it does on its own, what it asks you to confirm, and what only you do. Each CEO gets it at its start and each running CEO gets a change within seconds.";
export const APPROVAL_RISK_TEXT =
  "A wrong edit can make every CEO misread the office. The CEO guide is told to each CEO at its start and to each running CEO within seconds.";
export const RESET_EFFECT_TEXT =
  "Every CEO gets the default guide at its next briefing update. Your text is not kept.";
export const RESET_OFF_REASON = "The guide is already the default";
export const NEAR_LIMIT_SPOKEN_TEXT =
  "The guide is near the limit of 4,000 characters.";
export const NEWER_DEFAULT_TEXT = "A newer default guide exists";

const LINE_FEED = 0x0a;
const LAST_C0 = 0x1f;
const FIRST_DEL_OR_C1 = 0x7f;
const LAST_C1 = 0x9f;

/** C0 except the line feed, DEL, and C1: the office refuses them in a save. */
function isForbiddenControl(character: string): boolean {
  const code = character.codePointAt(0) ?? 0;
  const isC0 = code <= LAST_C0 && code !== LINE_FEED;
  return isC0 || (code >= FIRST_DEL_OR_C1 && code <= LAST_C1);
}

const numberFormat = new Intl.NumberFormat("en-US");

/** The characters of a text as the office counts them: Unicode scalar values. */
export function guideLength(text: string): number {
  return [...text].length;
}

export function sourceText(view: CeoGuideView): string {
  return view.source === "default"
    ? "Source: Default"
    : `Source: Custom, ${numberFormat.format(view.length)} of ${numberFormat.format(GUIDE_MAX_CHARS)} characters`;
}

export function countText(text: string): string {
  return `${numberFormat.format(guideLength(text))} of ${numberFormat.format(GUIDE_MAX_CHARS)}`;
}

export function isNearLimit(text: string): boolean {
  return guideLength(text) > NEAR_LIMIT_CHARS;
}

/** The rule that a text breaks, or null; the office checks the same rules. */
export function draftProblem(text: string): string | null {
  const lineFeedText = text.replace(/\r\n/g, "\n");
  if ([...lineFeedText].some(isForbiddenControl)) return RULE_CONTROL_CHARACTER;
  if (guideLength(lineFeedText) > GUIDE_MAX_CHARS) return RULE_TOO_LONG;
  if (lineFeedText.trim() === "") return RULE_BLANK;
  return null;
}

/** Why "Reset to default" is off, or null while it is on. */
export function resetOffReason(view: CeoGuideView): string | null {
  return view.source === "default" ? RESET_OFF_REASON : null;
}

export function showsNewerDefault(view: CeoGuideView): boolean {
  return view.source === "custom" && view.has_newer_default;
}

/**
 * Whether a save of this text has an effect. A save of the shown text would
 * only turn a default guide into a custom one, or keep a placeholder in place
 * of a stored secret value. With a newer default it says that the person keeps
 * the own text, and the note goes.
 */
export function hasSomethingToSave(view: CeoGuideView, draft: string): boolean {
  return draft !== view.text || showsNewerDefault(view);
}
