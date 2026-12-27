// SPDX-License-Identifier: AGPL-3.0-or-later

import { visibleText } from "../../agent";
import { deletedEntriesText } from "../../memory";
import { quotedTimeText } from "../../waiting";
import { readDocument, type ItemDocument } from "./item-document";
import { waitText } from "./needs-you";

/** The states of a confirmation item (contract `structure-protocol`). */
export type ConfirmationState =
  "open" | "deciding" | "accepted" | "declined" | "stale" | "refused";

/** The mark of a grant target's value (0074/FR-010). */
export type ValueMark = "none" | "changed_by_agent" | "never_approved";

/** One confirmation entry of the list, as the server sends it. */
export interface ConfirmationEntry {
  itemId: string;
  askerId: string;
  askerName: string;
  action: string;
  targetKind: string;
  targetId: string;
  targetName: string;
  expectedAgentIds: string[];
  expectedTempIds: string[];
  expectedTeamIds: string[];
  expectedTeamId: string | null;
  /** The memory entries that a delete takes, or null (0100/FR-007). */
  expectedMemoryEntries: number | null;
  secretName: string | null;
  currentCommand: string | null;
  newCommand: string | null;
  currentFolder: string | null;
  newFolder: string | null;
  shownCommand: string | null;
  shownFolder: string | null;
  commandMark: ValueMark;
  folderMark: ValueMark;
  markDetail: string | null;
  /** The document that the request named (0107). */
  document: ItemDocument | null;
  state: ConfirmationState;
  reason: string | null;
  /** Unix ms; the wait time counts from it. */
  createdAt: number;
}

/** The answer of `needs_you.confirm`. */
export interface ConfirmationDecision {
  state: string;
  reason: string | null;
}

/** One value line of a row: a label, the value, and an optional mark as text. */
export interface ValueLine {
  label: string;
  value: string;
  mark: string | null;
}

/** An own change: the field with its current and new value. */
export interface ChangeLine {
  field: string;
  current: string;
  next: string;
}

/** One row of a confirmation item, with the words the desktop writes. */
export interface ConfirmationRow {
  itemId: string;
  /** A confirmation waits for the person, so it sits in the waiting group. */
  group: "waiting";
  askerId: string;
  askerName: string;
  /** "asks to archive agent Bo"; the asker's name is not part of it. */
  actionText: string;
  /** The agents, temps, and teams the action also ends or restores, and the
   * memory entries that go with a delete. */
  alsoLines: string[];
  secretText: string | null;
  changes: ChangeLine[];
  grantValues: ValueLine[];
  state: ConfirmationState;
  stateText: string;
  /** True while Accept and Decline are offered. */
  isOpen: boolean;
  document: ItemDocument | null;
  wait: string;
  /** Unix ms of the request, to place the row among the others. */
  waitStart: number;
  /** The row's accessible name. */
  label: string;
}

const STATES: readonly string[] = [
  "open",
  "deciding",
  "accepted",
  "declined",
  "stale",
  "refused",
];
const MARKS: readonly string[] = ["none", "changed_by_agent", "never_approved"];

function textOrNull(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

function textList(value: unknown): string[] {
  if (!Array.isArray(value)) return [];
  return value.filter((entry): entry is string => typeof entry === "string");
}

function markOf(value: unknown): ValueMark {
  return MARKS.includes(value as string) ? (value as ValueMark) : "none";
}

function isEntry(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null) return false;
  const fields = value as Record<string, unknown>;
  return (
    fields.kind === "confirmation" &&
    typeof fields.item_id === "string" &&
    typeof fields.asker_id === "string" &&
    typeof fields.action === "string" &&
    STATES.includes(fields.state as string) &&
    typeof fields.created_at === "number"
  );
}

/** The confirmation entries of a list answer or event, in the server's order. */
export function readConfirmations(value: unknown): ConfirmationEntry[] {
  if (typeof value !== "object" || value === null) return [];
  const { items } = value as { items?: unknown };
  if (!Array.isArray(items)) return [];
  return items.filter(isEntry).map((entry) => ({
    itemId: entry.item_id as string,
    askerId: entry.asker_id as string,
    askerName: textOrNull(entry.asker_name) ?? "",
    action: entry.action as string,
    targetKind: textOrNull(entry.target_kind) ?? "",
    targetId: textOrNull(entry.target_id) ?? "",
    targetName: textOrNull(entry.target_name) ?? "",
    expectedAgentIds: textList(entry.expected_agent_ids),
    expectedTempIds: textList(entry.expected_temp_ids),
    expectedTeamIds: textList(entry.expected_team_ids),
    expectedTeamId: textOrNull(entry.expected_team_id),
    expectedMemoryEntries:
      typeof entry.expected_memory_entries === "number"
        ? entry.expected_memory_entries
        : null,
    secretName: textOrNull(entry.secret_name),
    currentCommand: textOrNull(entry.current_command),
    newCommand: textOrNull(entry.new_command),
    currentFolder: textOrNull(entry.current_folder),
    newFolder: textOrNull(entry.new_folder),
    shownCommand: textOrNull(entry.shown_command),
    shownFolder: textOrNull(entry.shown_folder),
    commandMark: markOf(entry.command_mark),
    folderMark: markOf(entry.folder_mark),
    markDetail: textOrNull(entry.mark_detail),
    document: readDocument(entry.document),
    state: entry.state as ConfirmationState,
    reason: textOrNull(entry.reason),
    createdAt: entry.created_at as number,
  }));
}

/** What an action says it wants, after "asks to". */
const ACTION_WORDS: ReadonlyMap<string, string> = new Map([
  ["archive_agent", "archive agent"],
  ["restore_agent", "restore agent"],
  ["delete_agent", "delete for good agent"],
  ["delete_team", "delete team"],
  ["delete_project", "delete project"],
  ["change_project_folder", "change the folder of project"],
  ["grant_secret", "grant a secret to agent"],
]);
const OWN_CHANGE_ACTION = "own_change";
export const PROJECT_FOLDER_ACTION = "change_project_folder";
const OWN_CHANGE_TEXT = "asks to change its own settings";

/** The lead of the line that names what an action also touches. */
const ALSO_LEADS: ReadonlyMap<string, string> = new Map([
  ["archive_agent", "Also archives"],
  ["restore_agent", "Also restores"],
  ["delete_team", "Also takes out of the team"],
  ["change_project_folder", "Affects"],
]);
const DEFAULT_ALSO_LEAD = "Also affects";

const GONE_AGENT_TEXT = "an agent that is gone";
const GONE_TEAM_TEXT = "a team that is gone";
const PROJECT_FOLDER_TEXT = "the project folder";
const NOT_SET_TEXT = "none";

export const NEVER_APPROVED_TEXT = "set by an agent, never approved";

const STATE_TEXT: ReadonlyMap<ConfirmationState, string> = new Map([
  ["open", "Waiting for you"],
  ["deciding", "Being decided"],
  ["accepted", "Accepted"],
  ["declined", "Declined"],
  ["stale", "Stale"],
  ["refused", "Refused"],
]);

/** The state as text; a stale or refused item adds its reason. */
export function confirmationStateText(
  state: ConfirmationState,
  reason: string | null,
): string {
  const base = STATE_TEXT.get(state) ?? state;
  return reason === null ? base : `${base}: ${visibleText(reason)}`;
}

/**
 * The outcome of a decision as one line: who asked what, and how it ended.
 * The decided row has left the list, so the line is the person's only sign.
 */
export function decisionText(
  row: Pick<ConfirmationRow, "askerName" | "actionText">,
  decision: ConfirmationDecision,
): string {
  const state = confirmationStateText(
    decision.state as ConfirmationState,
    decision.reason,
  );
  return `${row.askerName} ${row.actionText}: ${state}`;
}

/** What the person is asked: "asks to archive agent Bo". */
export function confirmationActionText(entry: ConfirmationEntry): string {
  if (entry.action === OWN_CHANGE_ACTION) return OWN_CHANGE_TEXT;
  const words = ACTION_WORDS.get(entry.action) ?? entry.action;
  const target = visibleText(entry.targetName);
  return `asks to ${words} ${target}`;
}

function namesOf(
  ids: readonly string[],
  names: ReadonlyMap<string, string>,
  fallback: string,
): string {
  return ids.map((id) => visibleText(names.get(id) ?? fallback)).join(", ");
}

/** The lines that name what an action also touches. */
export function alsoLinesOf(
  entry: ConfirmationEntry,
  names: ReadonlyMap<string, string>,
): string[] {
  const lead = ALSO_LEADS.get(entry.action) ?? DEFAULT_ALSO_LEAD;
  const groups: [string, string[], string][] = [
    ["agents", entry.expectedAgentIds, GONE_AGENT_TEXT],
    ["temps", entry.expectedTempIds, GONE_AGENT_TEXT],
    ["teams", entry.expectedTeamIds, GONE_TEAM_TEXT],
  ];
  const lines = groups.flatMap(([kind, ids, fallback]) =>
    ids.length === 0
      ? []
      : [`${lead} ${kind}: ${namesOf(ids, names, fallback)}`],
  );
  if (entry.expectedTeamId !== null) {
    lines.push(
      `${lead} team: ${namesOf([entry.expectedTeamId], names, GONE_TEAM_TEXT)}`,
    );
  }
  if (entry.expectedMemoryEntries !== null) {
    lines.push(deletedEntriesText(entry.expectedMemoryEntries));
  }
  return lines;
}

const MARK_DETAIL = /^(.*) at (\d+)$/s;

/**
 * The mark of a value as text, or null when the person approved it. The
 * detail is "<agent name> at <Unix ms>"; one that does not match is shown as
 * sent.
 */
export function markText(
  mark: ValueMark,
  markDetail: string | null,
  now: number,
): string | null {
  if (mark === "never_approved") return NEVER_APPROVED_TEXT;
  if (mark !== "changed_by_agent") return null;
  if (markDetail === null) return "changed by an agent";
  const parts = MARK_DETAIL.exec(markDetail);
  if (parts === null) return `changed by an agent: ${visibleText(markDetail)}`;
  return `changed by an agent: ${visibleText(parts[1])}, ${quotedTimeText(Number(parts[2]), now)}`;
}

function valueText(folder: string | null, isFolder: boolean): string {
  if (folder === null) return NOT_SET_TEXT;
  if (isFolder && folder === "") return PROJECT_FOLDER_TEXT;
  return visibleText(folder);
}

function changeLinesOf(entry: ConfirmationEntry): ChangeLine[] {
  const lines: ChangeLine[] = [];
  if (entry.newCommand !== null) {
    lines.push({
      field: "command",
      current: valueText(entry.currentCommand, false),
      next: valueText(entry.newCommand, false),
    });
  }
  if (entry.newFolder !== null) {
    lines.push({
      field:
        entry.action === PROJECT_FOLDER_ACTION ? "folder" : "working folder",
      current: valueText(entry.currentFolder, true),
      next: valueText(entry.newFolder, true),
    });
  }
  return lines;
}

function grantValuesOf(entry: ConfirmationEntry, now: number): ValueLine[] {
  const lines: ValueLine[] = [];
  if (entry.shownCommand !== null) {
    lines.push({
      label: "Command",
      value: valueText(entry.shownCommand, false),
      mark: markText(entry.commandMark, entry.markDetail, now),
    });
  }
  if (entry.shownFolder !== null) {
    lines.push({
      label: "Working folder",
      value: valueText(entry.shownFolder, true),
      mark: markText(entry.folderMark, entry.markDetail, now),
    });
  }
  return lines;
}

/**
 * The row of an entry. `names` maps agent, temp, and team ids to names; an
 * id it lacks reads as gone.
 */
export function confirmationRowOf(
  entry: ConfirmationEntry,
  names: ReadonlyMap<string, string>,
  now: number,
): ConfirmationRow {
  const asker = visibleText(entry.askerName);
  const actionText = confirmationActionText(entry);
  const stateText = confirmationStateText(entry.state, entry.reason);
  const wait = waitText(entry.createdAt, now);
  return {
    itemId: entry.itemId,
    group: "waiting",
    askerId: entry.askerId,
    askerName: asker,
    actionText,
    alsoLines: alsoLinesOf(entry, names),
    secretText:
      entry.secretName === null
        ? null
        : `Secret: ${visibleText(entry.secretName)}`,
    changes: changeLinesOf(entry),
    grantValues: grantValuesOf(entry, now),
    state: entry.state,
    stateText,
    isOpen: entry.state === "open",
    document: entry.document,
    wait,
    waitStart: entry.createdAt,
    label: [asker, actionText, stateText, wait].join(", "),
  };
}

/** One place of the list: an agent row or a confirmation row. */
export type NeedsYouEntry<Row extends { group: string; waitStart: number }> =
  { type: "item"; row: Row } | { type: "confirmation"; row: ConfirmationRow };

/**
 * The item rows with the confirmation rows added, each by its wait time, as
 * the server orders its list: a confirmation goes before the first row that
 * is not a failed agent and that is an exited agent or began to wait later.
 */
export function mergeEntries<Row extends { group: string; waitStart: number }>(
  rows: readonly Row[],
  confirmations: readonly ConfirmationRow[],
): NeedsYouEntry<Row>[] {
  const entries: NeedsYouEntry<Row>[] = rows.map((row) => ({
    type: "item",
    row,
  }));
  for (const confirmation of confirmations) {
    const place = entries.findIndex(
      ({ row }) =>
        row.group !== "failed" &&
        (row.group === "exited" || row.waitStart > confirmation.waitStart),
    );
    const at = place === -1 ? entries.length : place;
    entries.splice(at, 0, { type: "confirmation", row: confirmation });
  }
  return entries;
}
