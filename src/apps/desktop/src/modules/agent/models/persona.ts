// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  characterCount,
  countText,
  limitProblem,
  type TextLimit,
} from "./text-limit";

/** The most characters a persona holds, counted as Unicode scalar values after CRLF became LF (0068/FR-006). */
export const PERSONA_MAX_CHARACTERS = 2000;
/** The count at which the field starts to speak its count to a screen reader (0068/SC-008). */
export const PERSONA_NEAR_LIMIT = 1900;

export const PERSONA_CONTROL_TEXT =
  "A persona holds line breaks and no other control character";
export const PERSONA_TOO_LONG_TEXT = `A persona has at most ${PERSONA_MAX_CHARACTERS.toLocaleString("en-US")} characters`;

const PERSONA_LIMIT: TextLimit = {
  maxCharacters: PERSONA_MAX_CHARACTERS,
  controlText: PERSONA_CONTROL_TEXT,
  tooLongText: PERSONA_TOO_LONG_TEXT,
};

/** The characters of the persona, as the office counts them. */
export const personaCount = characterCount;

/** True when the count is close enough to the limit to say it aloud. */
export function isNearPersonaLimit(count: number): boolean {
  return count > PERSONA_NEAR_LIMIT;
}

/** The count line of the field, for example "300 of 2,000 characters". */
export function personaCountText(count: number): string {
  return countText(count, PERSONA_MAX_CHARACTERS);
}

/** The rule that a persona breaks, or null when the office keeps it (the same rules as the server's). */
export function personaProblem(text: string): string | null {
  return limitProblem(text, PERSONA_LIMIT);
}

/** A blank persona is no persona: the field sends nothing for it. */
export function hasPersona(text: string): boolean {
  return text.trim() !== "";
}
