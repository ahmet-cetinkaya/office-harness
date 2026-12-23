// SPDX-License-Identifier: AGPL-3.0-or-later

const FOLDER_REFUSAL =
  /^(?:invalid: )?(?:the |an agent needs a )?working[ _]folder\b/i;

/**
 * Whether the office refused the working folder of the CEO, by the start of
 * its sentence: a name can hold the word "folder" too.
 */
export function isFolderRefusal(message: string): boolean {
  return FOLDER_REFUSAL.test(message);
}
