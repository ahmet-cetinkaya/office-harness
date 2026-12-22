// SPDX-License-Identifier: AGPL-3.0-or-later

import { escapeText, visibleText } from "../../agent";

const TAB = "\t";

/**
 * Characters that show nothing or join words without a sign. The set is the
 * kernel's format-character set (`format_char.rs`) without the bidirectional
 * characters, which `visibleText` signs, and without the emoji variation
 * selectors U+FE00 to U+FE0F, which emoji need.
 */
const INVISIBLE =
  /\u{034F}|[\u{00AD}\u{0600}-\u{0605}\u{06DD}\u{070F}\u{0890}\u{0891}\u{08E2}\u{115F}\u{1160}\u{180E}\u{200B}-\u{200D}\u{2060}-\u{2064}\u{206A}-\u{206F}\u{2800}\u{3164}\u{FEFF}\u{FFA0}\u{FFF9}-\u{FFFB}\u{110BD}\u{110CD}\u{13430}-\u{1343F}\u{1BCA0}-\u{1BCA3}\u{1D173}-\u{1D17A}\u{E0001}\u{E0020}-\u{E007F}]/gu;

function escapeInvisible(character: string): string {
  return escapeText(character.codePointAt(0) ?? 0);
}

/**
 * The text of a body or a comment in visible form (0090/FR-005): every control
 * and bidirectional format character of `visibleText` and every invisible
 * character shows as a sign. Line feed and tab stay, because a body needs
 * them to keep its lines and its code.
 */
export function visibleBodyText(text: string): string {
  return text
    .split(TAB)
    .map(visibleText)
    .join(TAB)
    .replace(INVISIBLE, escapeInvisible);
}

/** A character of a text that `visibleBodyText` signs, and its sign. */
export interface HiddenCharacter {
  /** The place of the character in the text, in UTF-16 units. */
  offset: number;
  /** The length of the character, in UTF-16 units. */
  length: number;
  sign: string;
}

/**
 * The characters that `visibleBodyText` would sign, in order, for an editor
 * that shows the signs beside the kept text without changing it (0090/FR-005).
 */
export function hiddenCharacters(text: string): HiddenCharacter[] {
  const found: HiddenCharacter[] = [];
  let offset = 0;
  for (const character of text) {
    const sign = visibleBodyText(character);
    if (sign !== character)
      found.push({ offset, length: character.length, sign });
    offset += character.length;
  }
  return found;
}
