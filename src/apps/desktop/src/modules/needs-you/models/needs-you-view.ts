// SPDX-License-Identifier: AGPL-3.0-or-later

// What the Needs you view shows (0107/FR-008 to FR-011): the view kinds, the
// project groups, the filters, the next item, and a change of the shown item.

import type { ConfirmationRow } from "./confirmation";
import type { NeedsYouKind, NeedsYouRow } from "./needs-you";

export type ViewKind = "problems" | "decisions" | "reports";

export const VIEW_KINDS: readonly { id: ViewKind; name: string }[] = [
  { id: "problems", name: "Problems" },
  { id: "decisions", name: "Decisions" },
  { id: "reports", name: "Reports" },
];

export const NO_PROJECT_NAME = "No project";

const PROBLEM_KINDS: readonly NeedsYouKind[] = [
  "failed",
  "exited",
  "auto_hold",
  "resume_hold",
  "leftover_kept",
];
const DECISION_REPORT_KINDS: readonly string[] = ["question", "blocked"];
const FAILED_TURN_DETAIL = "turn_failed";

/** The first rule of the table of FR-008 that holds. */
export function viewKindOf(item: {
  kind: NeedsYouKind;
  detail: string | null;
  reportKind: string | null;
}): ViewKind {
  const isFailedTurn =
    item.kind === "waiting_for_input" && item.detail === FAILED_TURN_DETAIL;
  if (PROBLEM_KINDS.includes(item.kind) || isFailedTurn) return "problems";
  const asks =
    item.kind === "permission_asked" ||
    DECISION_REPORT_KINDS.includes(item.reportKind ?? "");
  return asks ? "decisions" : "reports";
}

interface Placed {
  key: string;
  agentId: string;
  projectName: string | null;
  viewKind: ViewKind;
}

/** One place of the view: an agent's item or a confirmation item. */
export type ViewEntry = Placed &
  (
    | { type: "item"; row: NeedsYouRow }
    | { type: "confirmation"; row: ConfirmationRow }
  );

/** The entries in queue order, each with what the view sorts and filters by. */
export function viewEntries(
  queue: readonly (
    | { type: "item"; row: NeedsYouRow }
    | { type: "confirmation"; row: ConfirmationRow }
  )[],
  projectNameOfAgent: (agentId: string) => string | null,
): ViewEntry[] {
  return queue.map((entry) =>
    entry.type === "item"
      ? {
          ...entry,
          key: entry.row.agentId,
          agentId: entry.row.agentId,
          projectName: entry.row.projectName,
          viewKind: entry.row.viewKind,
        }
      : {
          ...entry,
          key: `confirmation:${entry.row.itemId}`,
          agentId: entry.row.askerId,
          projectName: projectNameOfAgent(entry.row.askerId),
          viewKind: "decisions",
        },
  );
}

export interface ViewFilters {
  /** A project name, `NO_PROJECT_NAME`, or null for "All". */
  project: string | null;
  kind: ViewKind | null;
}

export const NO_FILTERS: ViewFilters = { project: null, kind: null };

const projectOf = (entry: ViewEntry) => entry.projectName ?? NO_PROJECT_NAME;

export function matches(entry: ViewEntry, filters: ViewFilters): boolean {
  return (
    (filters.project === null || projectOf(entry) === filters.project) &&
    (filters.kind === null || entry.viewKind === filters.kind)
  );
}

export interface ProjectGroup {
  name: string;
  entries: ViewEntry[];
}

/** Project names in order, "No project" last. */
function projectNames(entries: readonly ViewEntry[]): string[] {
  const names = [...new Set(entries.map(projectOf))];
  return names.sort((left, right) => {
    if (left === NO_PROJECT_NAME) return 1;
    if (right === NO_PROJECT_NAME) return -1;
    return left.localeCompare(right);
  });
}

/** The shown entries in their project groups; inside one, in queue order. */
export function projectGroups(
  entries: readonly ViewEntry[],
  filters: ViewFilters,
): ProjectGroup[] {
  const shown = entries.filter((entry) => matches(entry, filters));
  return projectNames(shown).map((name) => ({
    name,
    entries: shown.filter((entry) => projectOf(entry) === name),
  }));
}

export interface FilterChoice<Value> {
  value: Value | null;
  name: string;
  count: number;
}

const countOf = (entries: readonly ViewEntry[], filters: ViewFilters) =>
  entries.filter((entry) => matches(entry, filters)).length;

/** Each project choice with what it would show under the other filter. */
export function projectChoices(
  entries: readonly ViewEntry[],
  filters: ViewFilters,
): FilterChoice<string>[] {
  const names = projectNames(entries);
  if (filters.project !== null && !names.includes(filters.project)) {
    names.push(filters.project);
  }
  return [null, ...names].map((project) => ({
    value: project,
    name: project ?? "All",
    count: countOf(entries, { ...filters, project }),
  }));
}

/** Each view kind choice with what it would show under the other filter. */
export function kindChoices(
  entries: readonly ViewEntry[],
  filters: ViewFilters,
): FilterChoice<ViewKind>[] {
  return [{ id: null, name: "All" }, ...VIEW_KINDS].map(({ id, name }) => ({
    value: id,
    name,
    count: countOf(entries, { ...filters, kind: id }),
  }));
}

const hasWaitingAnswer = (entry: ViewEntry) =>
  entry.type === "item" && entry.row.answer.state === "waits";

/**
 * The item after the one the person acted on (FR-010): the first below it
 * with no waiting answer, else the first such of the list, else none. The
 * place comes from the list before the action, because the acted item and
 * others can leave the list while the office takes the action.
 */
export function nextEntry(
  shownBefore: readonly ViewEntry[],
  actedKey: string,
  shownNow: readonly ViewEntry[],
): ViewEntry | null {
  const position = shownBefore.findIndex((entry) => entry.key === actedKey);
  const keysBelow = new Set(
    shownBefore.slice(position + 1).map((entry) => entry.key),
  );
  const candidates = shownNow.filter(
    (entry) => entry.key !== actedKey && !hasWaitingAnswer(entry),
  );
  return (
    candidates.find((entry) => keysBelow.has(entry.key)) ??
    candidates[0] ??
    null
  );
}

export type ItemChange = "changed" | "gone" | null;

/**
 * What happened to the report or the request that the detail holds (FR-011).
 * Another event on the same report is no change.
 */
export function changeOf(
  held: ViewEntry,
  entries: readonly ViewEntry[],
): ItemChange {
  const live = entries.find((entry) => entry.key === held.key);
  if (live !== undefined) {
    const isReplaced =
      live.type === "item" &&
      held.type === "item" &&
      // A first report replaces nothing that the person was reading.
      held.row.reportId !== null &&
      live.row.reportId !== held.row.reportId;
    return isReplaced ? "changed" : null;
  }
  if (held.type !== "confirmation") return "gone";
  return newerRequestOf(held, entries) === null ? "gone" : "changed";
}

/** The request that took the place of a confirmation item, or null. */
export function newerRequestOf(
  held: ViewEntry,
  entries: readonly ViewEntry[],
): ViewEntry | null {
  if (held.type !== "confirmation") return null;
  return (
    entries.find(
      (entry) =>
        entry.type === "confirmation" &&
        entry.key !== held.key &&
        entry.row.askerId === held.row.askerId &&
        entry.row.actionText === held.row.actionText,
    ) ?? null
  );
}

export const CHANGE_TEXT: Record<"changed" | "gone", string> = {
  changed: "The item changed.",
  gone: "The item is gone.",
};

/**
 * The answer field after a pick of a choice (FR-007): the choice takes the
 * place of nothing or of an earlier pick, and otherwise follows the text.
 */
export function choiceIntoDraft(
  draft: string,
  choice: string,
  offeredChoices: ReadonlySet<string>,
): string {
  if (draft === "" || offeredChoices.has(draft)) return choice;
  return `${draft} ${choice}`;
}

/** The accessible name of an item in the list. */
export function entryName(entry: ViewEntry): string {
  const kind = VIEW_KINDS.find(({ id }) => id === entry.viewKind)?.name ?? "";
  const { row } = entry;
  const answer = entry.type === "item" ? entry.row.answer.stateText : null;
  const report = entry.type === "item" ? entry.row.reportLine : null;
  return [
    entry.type === "item" ? entry.row.agentName : entry.row.askerName,
    entry.projectName === null
      ? NO_PROJECT_NAME
      : `project ${entry.projectName}`,
    kind,
    entry.type === "item" ? entry.row.event : entry.row.actionText,
    row.wait,
    ...(row.document === null ? [] : ["has a document"]),
    ...(answer === null ? [] : [answer]),
    ...(report === null ? [] : [`${report.kind}: ${report.text}`]),
  ].join(", ");
}
