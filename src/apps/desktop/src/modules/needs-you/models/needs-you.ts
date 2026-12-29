// SPDX-License-Identifier: AGPL-3.0-or-later

import { taskLine, visibleText } from "../../agent";
import { readWakeResult, wakeText } from "../../sleep";
import { quotedTimeText, waitReasonText, type WaitReason } from "../../waiting";
import { readChoices, readDocument, type ItemDocument } from "./item-document";
import { viewKindOf, type ViewKind } from "./needs-you-view";

/** The event kinds of an item (contract `needs_you.list`). */
export type NeedsYouKind =
  | "failed"
  | "waiting_for_input"
  | "permission_asked"
  | "bell"
  | "auto_hold"
  | "resume_hold"
  | "leftover_kept"
  | "exited"
  | "report";

/** One item of the list, as the server sends it (contract `needs_you.list`). */
export interface NeedsYouItem {
  agent_id: string;
  kind: NeedsYouKind;
  /** The server's text for the kind, shown as sent; null when the kind has none. */
  detail: string | null;
  /** Unix ms; the wait time counts from it. */
  first_event_at: number;
  latest_at: number;
  /** The notification that made the item; null for a coalesced bell. */
  origin_notification_id: string | null;
  /** The last report the agent sent; stays while a later event changes the kind. */
  report: ItemReport | null;
  /** The id of the latest event, which Send carries (0055 contract section 2). */
  event_id?: string;
  /** What the item offers and shows of an answer. Always set by `readItems`; a hand-built item may leave it out. */
  answer?: ItemAnswer;
}

/** The answer states of an item (0055 contract section 2). */
export type AnswerState = "none" | "waits" | "typed_not_sent" | "not_delivered";

/** The `answer` object of an item, as the server sends it (0055 contract section 2). */
export interface ItemAnswer {
  /** The server's offer; the desktop also needs an answerable status. */
  offered: boolean;
  state: AnswerState;
  reason: string | null;
  undelivered_text: string | null;
  place: number | null;
  wait_reason: WaitReason | null;
  waits_for_wake: boolean;
  /** `checking`, `continued`, `new_session`, `held`, or a later word. */
  wake_result: string | null;
  /** The report that the last answer from the item quoted; `at` is Unix ms. */
  quoted: { kind: string; at: number } | null;
}

/** A report on an item (contract `report-protocol`); the text is already visible text. */
export interface ItemReport {
  /** The id that Send carries; null when the server sent none. */
  id: string | null;
  kind: string;
  text: string;
  /** Unix ms. */
  at: number;
  /** The short answers that the agent offers, in its order (0107). */
  choices: string[];
  document: ItemDocument | null;
}

/** The groups of the list, in the order of 0008/FR-003. */
export type NeedsYouGroupId = "failed" | "waiting" | "exited";

export const NEEDS_YOU_GROUPS: readonly {
  id: NeedsYouGroupId;
  name: string;
}[] = [
  { id: "failed", name: "Failed" },
  { id: "waiting", name: "Waiting" },
  { id: "exited", name: "Exited" },
];

/** What a row of the list shows of the report that its item holds. */
export interface ReportLine {
  kind: string;
  /** The text on one shortened line, in visible form. */
  text: string;
}

/** One row of the section: the item with the words the desktop writes. */
export interface NeedsYouRow {
  agentId: string;
  group: NeedsYouGroupId;
  agentName: string;
  projectName: string | null;
  event: string;
  /** Stays while a later event, as the end of the turn, changes `event`. */
  reportLine: ReportLine | null;
  wait: string;
  viewKind: ViewKind;
  /** The report that the detail shows whole; null for an office-made item. */
  report: ItemReport | null;
  reportId: string | null;
  document: ItemDocument | null;
  /** The choices of the report in visible form (0107/FR-007). */
  choices: string[];
  /** Unix ms of the first event, to place a confirmation row among the rows. */
  waitStart: number;
  /** The row's accessible name: name, project, event, wait time, and answer state. */
  label: string;
  answer: AnswerRow;
}

/** The report and the latest event as the field showed them; Send carries both. */
export interface ShownItemState {
  reportId: string | null;
  eventId: string;
}

/** What a row shows of the answer (0055 D12). */
export interface AnswerRow {
  /** The server offers Answer and the agent has an answerable status (FR-001). */
  isOffered: boolean;
  isAsleep: boolean;
  state: AnswerState;
  /** The state as a text row; null while there is no answer to show. */
  stateText: string | null;
  /** Which report an answer quotes, when the item shows a newer one. */
  quoteNote: string | null;
  /** The wake result, while the answer waits for its wake. */
  wakeText: string | null;
  /** The undelivered text in visible form; null when the office has none. */
  undeliveredText: string | null;
  /** What the field says of the report that it quotes. */
  fieldDescription: string;
  shown: ShownItemState;
}

const QUESTION_REPORT = "question";

/**
 * The item holds a question that the agent asked in a report. An open of the
 * agent does not answer it, so the item stays (0008/FR-004).
 */
export function holdsQuestion(item: NeedsYouItem): boolean {
  return item.report?.kind === QUESTION_REPORT;
}

const KINDS: readonly string[] = [
  "failed",
  "waiting_for_input",
  "permission_asked",
  "bell",
  "auto_hold",
  "resume_hold",
  "leftover_kept",
  "exited",
  "report",
];
const MS_PER_SECOND = 1_000;
const SECONDS_PER_MINUTE = 60;
const MINUTES_PER_HOUR = 60;

export const EMPTY_TEXT = "No agent needs you";
const EMPTY_COUNT_TEXT = "Needs you is empty";

function isItem(value: unknown): value is NeedsYouItem {
  if (typeof value !== "object" || value === null) return false;
  const fields = value as Record<string, unknown>;
  return (
    typeof fields.agent_id === "string" &&
    typeof fields.kind === "string" &&
    KINDS.includes(fields.kind) &&
    typeof fields.first_event_at === "number"
  );
}

function textOrNull(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

function readReport(value: unknown): ItemReport | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (
    typeof fields.kind !== "string" ||
    typeof fields.text !== "string" ||
    typeof fields.at !== "number"
  ) {
    return null;
  }
  return {
    id: textOrNull(fields.id),
    kind: fields.kind,
    text: fields.text,
    at: fields.at,
    choices: readChoices(fields.choices),
    document: readDocument(fields.document),
  };
}

const ANSWER_STATES: readonly string[] = [
  "none",
  "waits",
  "typed_not_sent",
  "not_delivered",
];

/** The answer of an item that the server sends no `answer` for. */
export const NO_ANSWER: ItemAnswer = {
  offered: false,
  state: "none",
  reason: null,
  undelivered_text: null,
  place: null,
  wait_reason: null,
  waits_for_wake: false,
  wake_result: null,
  quoted: null,
};

function readWaitReason(value: unknown): WaitReason | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (typeof fields.code !== "string") return null;
  return {
    code: fields.code,
    status: textOrNull(fields.status),
    count: typeof fields.count === "number" ? fields.count : null,
    stage: typeof fields.stage === "string" ? fields.stage : undefined,
  };
}

function readQuoted(value: unknown): ItemAnswer["quoted"] {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (typeof fields.kind !== "string" || typeof fields.at !== "number") {
    return null;
  }
  return { kind: fields.kind, at: fields.at };
}

/** The `answer` object of an item; a missing or bad one is no answer. */
export function readAnswer(value: unknown): ItemAnswer {
  if (typeof value !== "object" || value === null) return NO_ANSWER;
  const fields = value as Record<string, unknown>;
  return {
    offered: fields.offered === true,
    state: ANSWER_STATES.includes(fields.state as string)
      ? (fields.state as AnswerState)
      : "none",
    reason: textOrNull(fields.reason),
    undelivered_text: textOrNull(fields.undelivered_text),
    place: typeof fields.place === "number" ? fields.place : null,
    wait_reason: readWaitReason(fields.wait_reason),
    waits_for_wake: fields.waits_for_wake === true,
    wake_result: textOrNull(fields.wake_result),
    quoted: readQuoted(fields.quoted),
  };
}

/**
 * The items of a `needs_you.list` answer or a `needs_you.changed` event, in
 * the server's order; bad input is no items.
 */
export function readItems(value: unknown): NeedsYouItem[] {
  if (typeof value !== "object" || value === null) return [];
  const { items } = value as { items?: unknown };
  if (!Array.isArray(items)) return [];
  return items.filter(isItem).map((item) => ({
    event_id: textOrNull((item as { event_id?: unknown }).event_id) ?? "",
    answer: readAnswer((item as { answer?: unknown }).answer),
    agent_id: item.agent_id,
    kind: item.kind,
    detail: textOrNull(item.detail),
    first_event_at: item.first_event_at,
    latest_at: typeof item.latest_at === "number" ? item.latest_at : 0,
    origin_notification_id: textOrNull(item.origin_notification_id),
    report: readReport((item as { report?: unknown }).report),
  }));
}

/** The two details an exact session gives a waiting item in place of the quiet period (0024 D10). */
const TURN_DETAIL_TEXT: ReadonlyMap<string, string> = new Map([
  ["turn_stopped", "finished its turn"],
  ["turn_failed", "its turn ended with an error"],
]);

function quietText(quietPeriodMs: string | null): string {
  const seconds = Number(quietPeriodMs) / MS_PER_SECOND;
  if (quietPeriodMs === null || !Number.isFinite(seconds) || seconds <= 0) {
    return "waits for your input";
  }
  return `quiet for ${seconds} s`;
}

/**
 * The event as the office saw it, as text. The desktop writes the words from
 * the kind and shows the server's detail as sent; it never reads the detail
 * for meaning (data model, "Stored detail per kind"). The waiting detail is
 * the quiet period in ms, or one of the two turn words of an exact session.
 */
export function eventText(item: NeedsYouItem): string {
  switch (item.kind) {
    case "waiting_for_input":
      return TURN_DETAIL_TEXT.get(item.detail ?? "") ?? quietText(item.detail);
    case "permission_asked":
      return "asks permission";
    case "failed":
      return item.detail === null ? "failed" : `failed: ${item.detail}`;
    case "auto_hold":
      return item.detail === null
        ? "put on hold by the office"
        : `put on hold by the office, limit: ${item.detail}`;
    case "resume_hold":
      return item.detail === null
        ? "was put on hold"
        : `was put on hold: ${item.detail}`;
    case "leftover_kept":
      return item.detail === null
        ? "has a leftover process that could not be ended"
        : `has a leftover process that could not be ended: ${item.detail}`;
    case "bell":
      return "bell";
    case "exited":
      return "exited";
    case "report":
      return item.detail === null
        ? "sent a report"
        : `sent a report: ${item.detail}`;
  }
}

/** The wait time as text, counted from the first event. */
export function waitText(firstEventAt: number, now: number): string {
  const seconds = Math.max(0, Math.floor((now - firstEventAt) / MS_PER_SECOND));
  if (seconds < SECONDS_PER_MINUTE) return `waiting ${seconds} s`;
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  if (minutes < MINUTES_PER_HOUR) return `waiting ${minutes} min`;
  const hours = Math.floor(minutes / MINUTES_PER_HOUR);
  return `waiting ${hours} h ${minutes % MINUTES_PER_HOUR} min`;
}

/** The group of an event kind; the server orders the list by the same groups. */
function groupOf(kind: NeedsYouKind): NeedsYouGroupId {
  if (kind === "failed") return "failed";
  return kind === "exited" ? "exited" : "waiting";
}

export interface NeedsYouGroup {
  id: NeedsYouGroupId;
  name: string;
  rows: NeedsYouRow[];
}

/** The rows in their groups, in group order; a group with no row is left out. */
export function groupRows(rows: readonly NeedsYouRow[]): NeedsYouGroup[] {
  return NEEDS_YOU_GROUPS.map((group) => ({
    ...group,
    rows: rows.filter((row) => row.group === group.id),
  })).filter((group) => group.rows.length > 0);
}

/** The statuses in which the office types an answer; the server refuses the others. */
const ANSWERABLE_STATUSES: readonly string[] = [
  "starting",
  "working",
  "waiting_for_input",
  "asleep",
];
const ASLEEP_STATUS = "asleep";

const WAKE_FOR_ANSWER_TEXT = "waits for the wake";
const NO_QUOTE_DESCRIPTION = "This answer quotes no report";

const WAKE_TEXT_PREFIX = "Wake: ";

function waitingStateText(answer: ItemAnswer): string {
  const place = answer.place === null ? "" : `, place ${answer.place}`;
  const reason = answer.waits_for_wake
    ? WAKE_FOR_ANSWER_TEXT
    : answer.wait_reason === null
      ? null
      : waitReasonText(answer.wait_reason);
  return `Answer waits${place}${reason === null ? "" : `: ${reason}`}`;
}

function notDeliveredText(reason: string | null): string {
  return reason === null
    ? "Answer not delivered"
    : `Answer not delivered: ${visibleText(reason)}`;
}

/** The state of an answer as a text row; null while there is nothing to show. */
export function answerStateText(answer: ItemAnswer): string | null {
  switch (answer.state) {
    case "waits":
      return waitingStateText(answer);
    case "typed_not_sent":
      return "Answer typed but not sent: open the terminal to send or clear it";
    case "not_delivered":
      return notDeliveredText(answer.reason);
    case "none":
      return null;
  }
}

function quoteNoteOf(item: NeedsYouItem, now: number): string | null {
  const { report } = item;
  const quoted = item.answer?.quoted ?? null;
  if (report === null || quoted === null || report.at <= quoted.at) return null;
  return `This answer quotes the ${visibleText(quoted.kind)} report of ${quotedTimeText(quoted.at, now)}`;
}

function wakeTextOf(answer: ItemAnswer): string | null {
  if (answer.state !== "waits" || answer.wake_result === null) return null;
  const result = readWakeResult({
    agent_id: "",
    result: answer.wake_result,
  });
  const text =
    result === null
      ? visibleText(answer.wake_result)
      : wakeText({ kind: "result", result });
  return `${WAKE_TEXT_PREFIX}${text}`;
}

/** A line break shows as a space in the list (0015/FR-003). */
function reportLineOf(report: ItemReport): ReportLine {
  return {
    kind: visibleText(report.kind),
    text: taskLine(report.text.trim().replace(/\s+/gu, " ")),
  };
}

function fieldDescriptionOf(report: ItemReport | null, now: number): string {
  if (report === null) return NO_QUOTE_DESCRIPTION;
  return `Answers the ${visibleText(report.kind)} report of ${quotedTimeText(report.at, now)}: ${taskLine(report.text)}`;
}

function answerRowOf(
  item: NeedsYouItem,
  agentStatus: string,
  now: number,
): AnswerRow {
  const answer = item.answer ?? NO_ANSWER;
  return {
    isOffered: answer.offered && ANSWERABLE_STATUSES.includes(agentStatus),
    isAsleep: agentStatus === ASLEEP_STATUS,
    state: answer.state,
    stateText: answerStateText(answer),
    quoteNote: answer.state === "waits" ? quoteNoteOf(item, now) : null,
    wakeText: wakeTextOf(answer),
    undeliveredText:
      answer.state === "not_delivered" && answer.undelivered_text !== null
        ? visibleText(answer.undelivered_text)
        : null,
    fieldDescription: fieldDescriptionOf(item.report, now),
    shown: { reportId: item.report?.id ?? null, eventId: item.event_id ?? "" },
  };
}

export function rowOf(
  item: NeedsYouItem,
  agentName: string,
  projectName: string | null,
  now: number,
  agentStatus: string = "",
): NeedsYouRow {
  const event = eventText(item);
  const wait = waitText(item.first_event_at, now);
  const { report } = item;
  const answer = answerRowOf(item, agentStatus, now);
  const label = [
    agentName,
    ...(projectName === null ? [] : [`project ${projectName}`]),
    event,
    wait,
    ...(answer.stateText === null ? [] : [answer.stateText]),
  ].join(", ");
  return {
    agentId: item.agent_id,
    group: groupOf(item.kind),
    agentName,
    projectName,
    event,
    reportLine: report === null ? null : reportLineOf(report),
    wait,
    viewKind: viewKindOf({
      kind: item.kind,
      detail: item.detail,
      reportKind: report?.kind ?? null,
    }),
    report,
    reportId: report?.id ?? null,
    document: report?.document ?? null,
    choices: report?.choices.map(visibleText) ?? [],
    waitStart: item.first_event_at,
    label,
    answer,
  };
}

export const ANSWER_RULE_HINT = "1 to 8,192 characters on one line";
export const ANSWER_WAKE_HINT = "Sending wakes the agent";
export const ANSWER_SENDING_HINT = "Checking the answer";
export const NOT_SENT_LEAD = "Not sent:";
export const COPY_TEXT = "Copy";
export const PUT_IN_FIELD_TEXT = "Put the text in the field";
/** The words of the terminal view when the clipboard refuses. */
export const CLIPBOARD_PROBLEM_TEXT =
  "The clipboard could not be used. The system refused it or has none.";
const LINE_BREAK_LEAD = "Will be refused:";
const LINE_BREAK_RULE =
  "the answer holds a line break or another control character";

/** What the hint row under the answer field says; a lead makes it a failure. */
export interface AnswerHint {
  lead: string | null;
  text: string;
}

/** C0, DEL, and C1 characters, line breaks included: the rule of the answer text (FR-002). */
export function hasControlCharacter(text: string): boolean {
  return /\p{Cc}/u.test(text);
}

/**
 * The hint of the field by state: the office's check, the refusal, the rule
 * a paste breaks, the wake of an asleep agent, else the rule of the text. An
 * empty field always shows the rule, because it is what the person lacks.
 */
export function answerHint(field: {
  draft: string;
  isSending: boolean;
  refusal: string | null;
  isAsleep: boolean;
}): AnswerHint {
  if (field.isSending) return { lead: null, text: ANSWER_SENDING_HINT };
  if (field.refusal !== null) {
    return { lead: NOT_SENT_LEAD, text: field.refusal };
  }
  if (hasControlCharacter(field.draft)) {
    return { lead: LINE_BREAK_LEAD, text: LINE_BREAK_RULE };
  }
  if (field.isAsleep && field.draft !== "") {
    return { lead: null, text: ANSWER_WAKE_HINT };
  }
  return { lead: null, text: ANSWER_RULE_HINT };
}

/** What the live region says when the count changes. */
export function countAnnouncement(count: number): string {
  if (count === 0) return EMPTY_COUNT_TEXT;
  return `Needs you: ${count} ${count === 1 ? "item" : "items"}`;
}
