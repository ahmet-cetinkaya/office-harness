// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MemoryAuthor } from "./memory-item";
import { authorText } from "./memory-text";

/** An agent or a temp that wrote in the scope, a deleted one too. */
export interface MemoryWriter {
  agent_id: string;
  name: string;
  kind: "agent" | "temp";
}

/** An entry that the undo leaves as it is, and why. */
export interface KeptEntry {
  entry_id: string;
  title: string;
  reason: "changed_later" | "title_in_use" | "version_gone";
  /** Who changed the entry later. */
  changed_by: MemoryAuthor | null;
}

/** What an undo would do, before anything changes (0101/FR-004). */
export interface UndoPreview {
  writers: MemoryWriter[];
  /** Names exactly this list for the run; null when there is nothing to undo. */
  plan_id: string | null;
  archived: { entry_id: string; title: string }[];
  reverted: { entry_id: string; title: string }[];
  rejected: { item_id: string; title: string }[];
  kept: KeptEntry[];
}

/** One group of the list: what happens, and the titles it happens to. */
export interface UndoGroup {
  heading: string;
  titles: string[];
}

const TIME_PATTERN = /^([01]\d|2[0-3]):[0-5]\d$/;
const DATE_PATTERN = /^\d{4}-\d{2}-\d{2}$/;

/** "2026-03-15" of a moment, in the zone of the window. */
export function dateFieldText(moment: Date): string {
  const parts = [moment.getMonth() + 1, moment.getDate()];
  return [
    String(moment.getFullYear()).padStart(4, "0"),
    ...parts.map((part) => String(part).padStart(2, "0")),
  ].join("-");
}

/** The moment that the two fields name, or null while they name none. */
export function sinceOf(date: string, time: string): number | null {
  if (!DATE_PATTERN.test(date) || !TIME_PATTERN.test(time)) return null;
  const moment = new Date(`${date}T${time}:00`);
  // A day that the month does not have rolls over into the next month.
  return dateFieldText(moment) === date ? moment.getTime() : null;
}

export function undoCount(preview: UndoPreview): number {
  return (
    preview.archived.length + preview.reverted.length + preview.rejected.length
  );
}

/** "1 change", "3 changes". */
export function changeCountText(count: number): string {
  return `${count} ${count === 1 ? "change" : "changes"}`;
}

function keptReasonText({ reason, changed_by }: KeptEntry): string {
  switch (reason) {
    case "changed_later":
      return changed_by === null
        ? "somebody else changed it later"
        : `${authorText(changed_by)} changed it later`;
    case "title_in_use":
      return "another active entry has its earlier title now";
    case "version_gone":
      return "its earlier version is not kept any more";
  }
}

/** The list of the undo in groups, without the empty ones. */
export function undoGroups(preview: UndoPreview): UndoGroup[] {
  const titlesOf = (rows: readonly { title: string }[]) =>
    rows.map((row) => row.title);
  const { archived, reverted, rejected, kept } = preview;
  const groups = [
    {
      heading:
        archived.length === 1
          ? "1 entry is archived"
          : `${archived.length} entries are archived`,
      titles: titlesOf(archived),
    },
    {
      heading:
        reverted.length === 1
          ? "1 entry gets its earlier text"
          : `${reverted.length} entries get their earlier text`,
      titles: titlesOf(reverted),
    },
    {
      heading:
        rejected.length === 1
          ? "1 waiting proposal is rejected"
          : `${rejected.length} waiting proposals are rejected`,
      titles: titlesOf(rejected),
    },
  ];
  for (const reason of new Set(kept.map(keptReasonText))) {
    const rows = kept.filter((entry) => keptReasonText(entry) === reason);
    groups.push({
      heading:
        rows.length === 1
          ? `1 entry stays: ${reason}`
          : `${rows.length} entries stay: ${reason}`,
      titles: titlesOf(rows),
    });
  }
  return groups.filter((group) => group.titles.length > 0);
}
