// SPDX-License-Identifier: AGPL-3.0-or-later

import { isBidiFormat, taskAge, taskLine, visibleText } from "../../agent";

/** One wait reason of the list answer (contract section 3). */
export interface WaitReason {
  code: string;
  /** The status word of `not_running`. */
  status: string | null;
  /** The number of entries ahead, for `behind`. */
  count: number | null;
  /** The stage of the wake, for `being_woken`. */
  stage?: string;
}

export interface WaitingSender {
  /** `agent`, `schedule`, `person`, `office`, or a later kind. */
  kind: string;
  id: string | null;
  name: string;
}

/** One entry of `directive.waiting.list` (contract section 2). */
export interface WaitingEntry {
  entryId: string;
  version: number;
  place: number;
  /** The server's kind word, shown raw when the desktop does not know it. */
  kind: string;
  reportKind: string | null;
  /** The quoted report's accept time of an `answer` entry (Unix ms); null for every other kind. */
  quotedAt: number | null;
  taskId: string | null;
  taskName: string | null;
  sender: WaitingSender;
  /** Wall clock, Unix ms. */
  acceptedAt: number;
  /** The raw text; every shown form goes through a visible form. */
  text: string;
  beingTyped: boolean;
  /** False for an unknown kind, whatever the server said. */
  editable: boolean;
  reason: WaitReason;
}

export interface WaitingList {
  agentId: string;
  entries: WaitingEntry[];
}

/** The answer of `directive.waiting.withdraw`; `list` is null when it could not be read. */
export type WithdrawAnswer =
  | { withdrawn: true; list: WaitingList | null }
  | { withdrawn: false; refusal: string; list: WaitingList | null };

/** The answer of `directive.waiting.edit`; `list` is null when it could not be read. */
export type EditAnswer =
  | { edited: true; version: number; list: WaitingList | null }
  | {
      edited: false;
      refusal: string;
      rule: string | null;
      list: WaitingList | null;
    };

export const LOADING_TEXT = "Loading waiting entries";
export const ERROR_TEXT = "The waiting list could not be read";
export const RETRY_TEXT = "Retry";
export const EMPTY_TEXT = "No directives or reports wait for this agent.";
export const HEADING_TEXT = "Waiting entries";
export const SHOW_WHOLE_TEXT = "Show whole text";
export const HIDE_WHOLE_TEXT = "Hide whole text";
export const WITHDRAW_TEXT = "Withdraw";
export const EDIT_TEXT = "Edit";
export const SAVE_TEXT = "Save";
export const CANCEL_TEXT = "Cancel";
export const EDIT_HINT = "One line, 1 to 8,192 characters";
export const EDIT_HINT_ESCAPED =
  "One line, 1 to 8,192 characters. A backslash shows as two, and \\u202E and the like stand for direction characters.";
export const DIRECTION_ENTERED_TEXT =
  "The field now shows direction characters as escape text.";
export const LINE_BREAK_TEXT = "the text has a line break";
export const TEMP_OBJECTIVE_NOTE =
  "The temp then has no job until its idle limit ends it.";

/** The sign that stands for a line feed outside the edit field. */
export const LINE_FEED_SIGN = "␊";

const UNKNOWN_REASON_PREFIX = "waits: ";
const NOT_RUNNING_PREFIX = "the agent does not run";
const REASON_NOT_RUNNING = "not_running";
const REASON_BEHIND = "behind";
const TWO_DIGITS = 2;
const NOT_DONE_PREFIX = "Not done: ";

/** The wait texts that need no extra field (contract section 3). */
const FIXED_REASON_TEXTS: ReadonlyMap<string, string> = new Map([
  ["being_typed", "being typed"],
  ["working_on_turn", "the agent works on a turn"],
  ["person_typed", "a person typed in the last 30 seconds"],
  ["unsent_person_text", "unsent person text waits"],
  ["pending_office_text", "pending office text waits"],
  ["question_on_screen", "a question shows on the screen"],
  ["permission_ask_open", "a permission ask is open"],
  ["compaction_runs", "a compaction runs"],
  ["resume_check", "a resume checks the agent"],
  ["ready", "ready to be typed"],
]);

const REASON_BEING_WOKEN = "being_woken";
const BEING_WOKEN_TEXT = "the agent is being woken";
const BEING_WOKEN_STAGE_TEXTS: ReadonlyMap<string, string> = new Map([
  ["going_to_sleep", "going to sleep"],
  ["waking", "waking"],
  ["checking", "checking"],
]);

/** The refusal texts (contract section 4); `invalid` is built with its rule. */
const REFUSAL_TEXTS: ReadonlyMap<string, string> = new Map([
  ["typing_begun", "The typing has begun."],
  ["left_queue", "The entry has left the queue."],
  ["changed", "The entry changed after the list showed it."],
  ["not_editable", "This kind of entry can only be withdrawn."],
  ["not_kept", "The office could not save the change."],
]);
const REFUSAL_INVALID = "invalid";
const INVALID_PREFIX = "Not saved: ";

const KIND_TEMP_OBJECTIVE = "temp_objective";
const KIND_ANSWER = "answer";

/** One row per kind the desktop knows; a later change adds its row here. */
const KIND_LABELS: ReadonlyMap<
  string,
  (entry: WaitingEntry, now: number) => string
> = new Map<string, (entry: WaitingEntry, now: number) => string>([
  ["directive", () => "directive"],
  [
    "task_directive",
    (entry) => `task directive ${waitingVisibleText(entry.taskId ?? "")}`,
  ],
  [
    "report",
    (entry) => `report (${waitingVisibleText(entry.reportKind ?? "")})`,
  ],
  [KIND_TEMP_OBJECTIVE, () => "temp objective"],
  ["end_notice", () => "end notice"],
  ["office_notice", () => "office notice"],
  ["startup_report", () => "startup report"],
  ["scheduled_directive", () => "scheduled directive"],
  [KIND_ANSWER, answerLabel],
  ["briefing_update", () => "briefing update"],
  ["references", () => "References"],
  ["session_rename", () => "session name"],
  ["memory_review", () => "memory review"],
]);

/** One row per sender kind: how the sender reads. */
const SENDER_TEXTS: ReadonlyMap<string, (sender: WaitingSender) => string> =
  new Map<string, (sender: WaitingSender) => string>([
    ["agent", (sender) => waitingVisibleText(sender.name)],
    ["schedule", (sender) => waitingVisibleText(sender.name)],
    ["person", () => "the person"],
    ["office", () => "the office"],
  ]);

/**
 * The one visible form of an agent-supplied string in the list: control and
 * direction characters as symbols, and a line feed as its own sign.
 */
export function waitingVisibleText(text: string): string {
  return visibleText(text).replaceAll("\n", LINE_FEED_SIGN);
}

function twoDigits(value: number): string {
  return String(value).padStart(TWO_DIGITS, "0");
}

/**
 * "HH:MM" of a moment in the local time, with " on YYYY-MM-DD" when it is not
 * on the day of `now`.
 */
export function quotedTimeText(unixMs: number, now: number): string {
  const moment = new Date(unixMs);
  const today = new Date(now);
  const isToday =
    moment.getFullYear() === today.getFullYear() &&
    moment.getMonth() === today.getMonth() &&
    moment.getDate() === today.getDate();
  if (isToday) return clockText(unixMs);
  const day = `${moment.getFullYear()}-${twoDigits(moment.getMonth() + 1)}-${twoDigits(moment.getDate())}`;
  return `${clockText(unixMs)} on ${day}`;
}

/** The answer's label names the report it quotes, when it quotes one. */
function answerLabel(entry: WaitingEntry, now: number): string {
  if (entry.reportKind === null || entry.quotedAt === null) return "answer";
  const kind = waitingVisibleText(entry.reportKind);
  return `answer to the ${kind} report of ${quotedTimeText(entry.quotedAt, now)}`;
}

/** `now` only matters for the answer, whose time carries the day when it is not today. */
export function kindLabel(
  entry: WaitingEntry,
  now: number = Date.now(),
): string {
  const label = KIND_LABELS.get(entry.kind);
  return label === undefined
    ? waitingVisibleText(entry.kind)
    : label(entry, now);
}

export function senderText(sender: WaitingSender): string {
  const text = SENDER_TEXTS.get(sender.kind);
  return text === undefined ? waitingVisibleText(sender.kind) : text(sender);
}

function behindText(count: number | null): string {
  return count === 1
    ? "waits behind 1 entry"
    : `waits behind ${count ?? 0} entries`;
}

function beingWokenText(stage: string | undefined): string {
  if (stage === undefined) return BEING_WOKEN_TEXT;
  const stageText =
    BEING_WOKEN_STAGE_TEXTS.get(stage) ?? waitingVisibleText(stage);
  return `${BEING_WOKEN_TEXT}: ${stageText}`;
}

/** The text of a wait reason; a code the desktop does not know reads `waits: <code>`. */
export function waitReasonText(reason: WaitReason): string {
  if (reason.code === REASON_BEHIND) return behindText(reason.count);
  if (reason.code === REASON_BEING_WOKEN) return beingWokenText(reason.stage);
  if (reason.code === REASON_NOT_RUNNING) {
    return reason.status === null
      ? NOT_RUNNING_PREFIX
      : `${NOT_RUNNING_PREFIX}: ${waitingVisibleText(reason.status)}`;
  }
  return (
    FIXED_REASON_TEXTS.get(reason.code) ??
    `${UNKNOWN_REASON_PREFIX}${waitingVisibleText(reason.code)}`
  );
}

/** An action that did not happen, as the announcer says it. */
export function notDoneText(reason: string): string {
  return `${NOT_DONE_PREFIX}${reason}`;
}

/** The refusal of an action as the announcer says it. */
export function refusalText(code: string, rule: string | null): string {
  if (code === REFUSAL_INVALID) {
    return notDoneText(`${INVALID_PREFIX}${waitingVisibleText(rule ?? "")}`);
  }
  return notDoneText(REFUSAL_TEXTS.get(code) ?? waitingVisibleText(code));
}

export function withdrawnText(entry: WaitingEntry): string {
  return `Withdrawn: place ${entry.place}, ${kindLabel(entry)} from ${senderText(entry.sender)}.`;
}

export function savedText(entry: WaitingEntry): string {
  return `Saved the new text of place ${entry.place}.`;
}

export function editLabel(entry: WaitingEntry): string {
  return `New text of place ${entry.place}`;
}

/** The withdraw question, with the extra line a temp objective needs. */
export function withdrawConfirmation(entry: WaitingEntry): {
  message: string;
  extraLine: string | null;
} {
  const message = `Withdraw place ${entry.place}, ${kindLabel(entry)} from ${senderText(entry.sender)}: "${taskLine(entry.text)}"? The office does not type it.`;
  const isTempObjective = entry.kind === KIND_TEMP_OBJECTIVE;
  return { message, extraLine: isTempObjective ? TEMP_OBJECTIVE_NOTE : null };
}

/** "HH:MM" in the local time. */
export function clockText(unixMs: number): string {
  const moment = new Date(unixMs);
  return `${twoDigits(moment.getHours())}:${twoDigits(moment.getMinutes())}`;
}

/** Everything a line shows, ready to render; `now` moves the age. */
export interface WaitingLine {
  place: number;
  kindLabel: string;
  senderText: string;
  acceptedClock: string;
  age: string;
  /** The first line, cut at 80 graphemes; also the line of the confirmation. */
  lineText: string;
  wholeText: string;
  taskName: string | null;
  reasonText: string;
  ariaLabel: string;
}

export function describeEntry(entry: WaitingEntry, now: number): WaitingLine {
  const label = kindLabel(entry, now);
  const sender = senderText(entry.sender);
  const age = taskAge(entry.acceptedAt, now);
  const reason = waitReasonText(entry.reason);
  return {
    place: entry.place,
    kindLabel: label,
    senderText: sender,
    acceptedClock: clockText(entry.acceptedAt),
    age,
    lineText: taskLine(entry.text),
    wholeText: waitingVisibleText(entry.text),
    taskName:
      entry.taskName === null ? null : waitingVisibleText(entry.taskName),
    reasonText: reason,
    ariaLabel: `Place ${entry.place}, ${label}, from ${sender}, ${age}, ${reason}`,
  };
}

// The edit field (D12): an injective map between an entry's text and the
// field text, in one of two modes picked when the field opens.

export type FieldMode = "raw" | "escaped";

const BACKSLASH = "\\";
const ESCAPE_LENGTH = 6;
const HEX_DIGITS = 4;
const ESCAPE_PATTERN = /^\\u[0-9a-fA-F]{4}$/;
const HEX_RADIX = 16;

function escapeOf(character: string): string {
  const code = character.charCodeAt(0).toString(HEX_RADIX).toUpperCase();
  return `${BACKSLASH}u${code.padStart(HEX_DIGITS, "0")}`;
}

/** The character that a bidi escape text names, or null when it names none. */
function escapedCharacterAt(field: string, index: number): string | null {
  const candidate = field.slice(index, index + ESCAPE_LENGTH);
  if (!ESCAPE_PATTERN.test(candidate)) return null;
  const character = String.fromCharCode(
    Number.parseInt(candidate.slice(2), HEX_RADIX),
  );
  return isBidiFormat(character) ? character : null;
}

function hasBidiFormat(text: string): boolean {
  return Array.from(text).some(isBidiFormat);
}

/** Raw mode when the text has no bidi format character; escaped mode otherwise. */
export function fieldModeFor(text: string): FieldMode {
  return hasBidiFormat(text) ? "escaped" : "raw";
}

/** The field text for an entry's text. */
export function load(text: string, mode: FieldMode): string {
  if (mode === "raw") return text;
  return Array.from(text, (character) => {
    if (character === BACKSLASH) return BACKSLASH + BACKSLASH;
    return isBidiFormat(character) ? escapeOf(character) : character;
  }).join("");
}

/** The entry's text for a field text. */
export function save(field: string, mode: FieldMode): string {
  if (mode === "raw") return field;
  let text = "";
  let index = 0;
  while (index < field.length) {
    const character = field[index];
    const escaped =
      character === BACKSLASH ? escapedCharacterAt(field, index) : null;
    if (character === BACKSLASH && field[index + 1] === BACKSLASH) {
      text += BACKSLASH;
      index += 2;
    } else if (escaped !== null) {
      text += escaped;
      index += ESCAPE_LENGTH;
    } else {
      text += character;
      index += 1;
    }
  }
  return text;
}

/** What the field holds after the person opens it on an entry. */
export function openField(text: string): { mode: FieldMode; field: string } {
  const mode = fieldModeFor(text);
  return { mode, field: load(text, mode) };
}

export interface ConvertedInput {
  field: string;
  mode: FieldMode;
  caret: number;
  /** True when the field changed from raw to escaped mode. */
  hasModeChanged: boolean;
}

/**
 * Makes a field that holds a real direction character safe: the text the
 * field means stays, the mode becomes escaped, and the field shows `load` of
 * that text. A field without such a character is returned as it is.
 */
export function convertInput(
  field: string,
  mode: FieldMode,
  caret: number = field.length,
): ConvertedInput {
  if (!hasBidiFormat(field)) {
    return { field, mode, caret, hasModeChanged: false };
  }
  const converted = load(save(field, mode), "escaped");
  const convertedCaret = load(
    save(field.slice(0, caret), mode),
    "escaped",
  ).length;
  return {
    field: converted,
    mode: "escaped",
    caret: convertedCaret,
    hasModeChanged: mode === "raw",
  };
}

/**
 * The field after a paste or a drop at the selection. In escaped mode the
 * pasted text is loaded first, so `\\server` is not read as one backslash.
 */
export function insertPasted(
  field: string,
  selection: { start: number; end: number },
  pasted: string,
  mode: FieldMode,
): { field: string; caret: number } {
  const inserted = load(pasted, mode);
  return {
    field:
      field.slice(0, selection.start) + inserted + field.slice(selection.end),
    caret: selection.start + inserted.length,
  };
}

/** True when a pasted or dropped text has a carriage return or a line feed. */
export function hasLineBreak(text: string): boolean {
  return /[\r\n]/.test(text);
}

/** Reads the list answer (contract section 2); a malformed answer throws. */
export function readWaitingList(answer: unknown): WaitingList {
  const record = asRecord(answer);
  return {
    agentId: readString(record, "agent_id"),
    entries: readArray(record, "entries").map(readEntry),
  };
}

/** Reads a list that may be null (the server could not read it after an action). */
function readOptionalList(value: unknown): WaitingList | null {
  return value === null || value === undefined ? null : readWaitingList(value);
}

export function readWithdrawAnswer(answer: unknown): WithdrawAnswer {
  const record = asRecord(answer);
  const list = readOptionalList(record.list);
  if (record.withdrawn === true) return { withdrawn: true, list };
  return { withdrawn: false, refusal: readString(record, "refusal"), list };
}

export function readEditAnswer(answer: unknown): EditAnswer {
  const record = asRecord(answer);
  const list = readOptionalList(record.list);
  if (record.edited === true) {
    return { edited: true, version: readNumber(record, "version"), list };
  }
  return {
    edited: false,
    refusal: readString(record, "refusal"),
    rule: typeof record.rule === "string" ? record.rule : null,
    list,
  };
}

function readEntry(value: unknown): WaitingEntry {
  const record = asRecord(value);
  const kind = readString(record, "kind");
  const sender = asRecord(record.sender);
  return {
    entryId: readString(record, "entry_id"),
    version: readNumber(record, "version"),
    place: readNumber(record, "place"),
    kind,
    reportKind: readNullableString(record, "report_kind"),
    quotedAt: typeof record.quoted_at === "number" ? record.quoted_at : null,
    taskId: readNullableString(record, "task_id"),
    taskName: readNullableString(record, "task_name"),
    sender: {
      kind: readString(sender, "kind"),
      id: readNullableString(sender, "id"),
      name: typeof sender.name === "string" ? sender.name : "",
    },
    acceptedAt: readNumber(record, "accepted_at"),
    text: readString(record, "text"),
    beingTyped: record.being_typed === true,
    editable: record.editable === true && KIND_LABELS.has(kind),
    reason: readWaitReason(record.reason),
  };
}

/** Reads a wait reason of the list answer or of a request that queues an entry. */
export function readWaitReason(value: unknown): WaitReason {
  const reason = asRecord(value);
  return {
    code: readString(reason, "code"),
    status: readNullableString(reason, "status"),
    count: typeof reason.count === "number" ? reason.count : null,
    stage: typeof reason.stage === "string" ? reason.stage : undefined,
  };
}

function asRecord(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("the waiting answer is malformed");
  }
  return value as Record<string, unknown>;
}

function readString(record: Record<string, unknown>, key: string): string {
  const value = record[key];
  if (typeof value !== "string") throw new Error(`the field ${key} is missing`);
  return value;
}

function readNullableString(
  record: Record<string, unknown>,
  key: string,
): string | null {
  const value = record[key];
  return typeof value === "string" ? value : null;
}

function readNumber(record: Record<string, unknown>, key: string): number {
  const value = record[key];
  if (typeof value !== "number") throw new Error(`the field ${key} is missing`);
  return value;
}

function readArray(record: Record<string, unknown>, key: string): unknown[] {
  const value = record[key];
  if (!Array.isArray(value)) throw new Error(`the field ${key} is missing`);
  return value;
}
