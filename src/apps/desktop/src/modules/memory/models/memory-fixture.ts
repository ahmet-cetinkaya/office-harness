// SPDX-License-Identifier: AGPL-3.0-or-later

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
