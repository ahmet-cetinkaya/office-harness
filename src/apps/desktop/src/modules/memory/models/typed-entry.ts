// SPDX-License-Identifier: AGPL-3.0-or-later

import type { EntryContent } from "./memory-entry";

/** The edit of an entry, or of what an agent proposed for it. */
export interface EntryEdit {
  /** The item whose content the person edits before the approval, or null for
   * an edit of the entry itself. */
  itemId: string | null;
  initial: EntryContent;
  /** The version that the person has seen: the one at the start, then each
   * newer one that a refused save showed. The open entry can be newer. */
  seenVersion: number;
}

/** What the person typed in the form of an entry and did not save. */
export interface TypedEntry {
  content: EntryContent;
  /** Null while the person adds an entry. */
  edit: EntryEdit | null;
}

export const isSameContent = (first: EntryContent, second: EntryContent) =>
  first.title === second.title &&
  first.text === second.text &&
  first.kind === second.kind &&
  first.source === second.source;
