// SPDX-License-Identifier: AGPL-3.0-or-later

/** The length and character rules of a text that the person writes for an agent. */
export interface TextLimit {
  /** The most characters, counted as Unicode scalar values after CRLF became LF. */
  maxCharacters: number;
  /** The rule that names a refused control character. */
  controlText: string;
  /** The rule that names the limit. */
  tooLongText: string;
}

const CRLF = /\r\n/g;
const LINE_FEED = "\n";
// \p{Cc} is C0, DEL, and C1.
const CONTROL_OTHER_THAN_LINE_FEED = /(?!\n)\p{Cc}/u;

/** The text as the office reads it: CRLF is one line break. */
function withLineFeeds(text: string): string {
  return text.replace(CRLF, LINE_FEED);
}

/** The characters of the text, as the office counts them. */
export function characterCount(text: string): number {
  return [...withLineFeeds(text)].length;
}

/** The count line of a field, for example "300 of 2,000 characters". */
export function countText(count: number, maxCharacters: number): string {
  return `${count.toLocaleString("en-US")} of ${maxCharacters.toLocaleString("en-US")} characters`;
}

/** The rule that the text breaks, or null. */
export function limitProblem(text: string, limit: TextLimit): string | null {
  if (CONTROL_OTHER_THAN_LINE_FEED.test(withLineFeeds(text))) {
    return limit.controlText;
  }
  return characterCount(text) > limit.maxCharacters ? limit.tooLongText : null;
}
