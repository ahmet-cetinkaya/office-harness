// SPDX-License-Identifier: AGPL-3.0-or-later

import type {
  EntryKind,
  EntryState,
  MemoryAuthor,
  MemoryFlag,
} from "./memory-item";
import type { MemoryScope } from "./memory-scope";

/** What a person or an agent writes in an entry. */
export interface EntryContent {
  title: string;
  text: string;
  kind: EntryKind;
  source: string | null;
}

/** One kept version of an entry, the current one included. */
export interface EntryVersion extends EntryContent {
  part_kind: "version";
  number: number;
  author: MemoryAuthor;
  written_at: number;
  /** The person wrote or approved this version. */
  has_person_word: boolean;
}

/** A change or a removal that an agent proposed. */
export interface EntryProposal extends EntryContent {
  part_kind: "proposal";
  item_id: string;
  action: "change" | "removal";
  state: "waiting" | "rejected";
  /** The version that the agent read. */
  base_version: number;
  reason: string | null;
  author: MemoryAuthor;
  made_at: number;
}

export type EntryPart = EntryVersion | EntryProposal;

/** One entry as the office keeps it, without its history. */
export interface EntryHead extends EntryContent {
  entry_id: string;
  state: EntryState;
  version: number;
  author: MemoryAuthor;
  changed_at: number;
  has_person_word: boolean;
  is_pinned: boolean;
  flags: MemoryFlag[];
  last_read_at: number | null;
}

/** Another entry of the office, as a link shows it. */
export interface LinkedEntry {
  entry_id: string;
  title: string;
  scope: MemoryScope;
}

/** A `[[title]]` in the text of an entry (0119 contract). */
export interface EntryLink {
  /** The words between the brackets, exactly as the text has them. */
  written: string;
  /** The entry links to itself. */
  is_self: boolean;
  /** Null when no active entry has this title. */
  target: LinkedEntry | null;
}

export interface EntryLinks {
  links: EntryLink[];
  linked_from: LinkedEntry[];
  /** How many more entries link to this one. */
  linked_from_more: number;
}

/** One entry with everything that the page of the entry shows. */
export interface MemoryEntry extends EntryHead, EntryLinks {
  /** Newest version first. */
  versions: EntryVersion[];
  /** Oldest proposal first, so that the first asked is the first decided. */
  waiting: EntryProposal[];
  /** Newest proposal first. */
  rejected: EntryProposal[];
}

/** Puts an entry together from its first page and the parts of all pages. */
export function entryOf(
  head: EntryHead & Partial<EntryLinks>,
  parts: readonly EntryPart[],
): MemoryEntry {
  const proposals = parts
    .filter((part) => part.part_kind === "proposal")
    .sort((first, second) => first.made_at - second.made_at);
  return {
    // An office from before the links sends none.
    links: [],
    linked_from: [],
    linked_from_more: 0,
    ...head,
    versions: parts
      .filter((part) => part.part_kind === "version")
      .sort((first, second) => second.number - first.number),
    waiting: proposals.filter((proposal) => proposal.state === "waiting"),
    rejected: proposals
      .filter((proposal) => proposal.state === "rejected")
      .reverse(),
  };
}

export type ContentField = keyof EntryContent;

/** The fields that differ between two contents. */
export function changedFields(
  before: EntryContent,
  after: EntryContent,
): ReadonlySet<ContentField> {
  const fields: ContentField[] = ["title", "text", "kind", "source"];
  return new Set(fields.filter((field) => before[field] !== after[field]));
}
