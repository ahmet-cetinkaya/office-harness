// SPDX-License-Identifier: AGPL-3.0-or-later

import type { GraphEntry } from "./memory-graph";
import type { MemoryItem } from "./memory-item";

/** An item for the unit tests: a plain entry of an agent. */
export function memoryItem(
  id: string,
  changes: Partial<MemoryItem> = {},
): MemoryItem {
  return {
    item_id: id,
    entry_id: id,
    proposal_id: null,
    item_kind: "entry",
    title: `Title of ${id}`,
    text: `Text of ${id}`,
    kind: "fact",
    source: null,
    state: "active",
    version: 1,
    author: { kind: "agent", id: "a", name: "Ada" },
    changed_at: 1,
    reason: null,
    base_version: null,
    marks: [],
    flags: [],
    ...changes,
  };
}

/** An active entry of the graph, with the fields that a test names. */
export function graphEntry(
  entryId: string,
  fields: Partial<GraphEntry> = {},
): GraphEntry {
  return {
    entry_id: entryId,
    scope: { kind: "team", id: "web" },
    title: `Entry ${entryId}`,
    kind: "how-to",
    state: "active",
    author: { kind: "agent", id: "a1", name: "Lena" },
    changed_at: 0,
    marks: [],
    links: [],
    ...fields,
  };
}
