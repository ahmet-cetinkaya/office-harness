// SPDX-License-Identifier: AGPL-3.0-or-later

import type { FieldFailure } from "../../../core/api";

export type RepeatKind = "once" | "daily" | "weekly" | "every_hours";
export type WeekdayCode = "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";

/** The repeat of a schedule, as the wire carries it (0025 contract). */
export interface Repeat {
  kind: RepeatKind;
  /** "YYYY-MM-DD", for a once repeat. */
  date?: string;
  /** "HH:MM" in the server's zone, for a once, daily, or weekly repeat. */
  time?: string;
  days?: WeekdayCode[];
  hours?: number;
}

export type OffReason =
  | "target_deleted"
  | "time_missed"
  | "parent_removed"
  | "agent_switch_off"
  | "maker_gone"
  | "maker_role"
  | "out_of_subtree"
  | "changed_by_agent"
  | "switched_off_by_person"
  | "template_refused"
  | "agent_archived"
  | "imported"
  | "scope_archived";

/** Who made a schedule: the person, or an agent by id, shown by its name. */
export type Maker =
  { kind: "person" } | { kind: "agent"; agent_id: string; name: string };

/** Who last changed a schedule: a maker, or the office itself. */
export type Changer = Maker | { kind: "office" };

/** What a schedule runs: a directive to an agent, or a new temp (0034). */
export type TargetKind = "agent" | "new_temp";

/** The temp that a run made, by its id and name (0034). */
export interface TempRef {
  id: string;
  name: string;
}

/** One schedule, as `schedule.list` and `schedule.changed` answer it. */
export interface Schedule {
  id: string;
  name: string;
  text: string;
  /** Absent in an answer of the 0025 shape, which reads as "agent". */
  target_kind?: TargetKind;
  /** Null for a new-temp schedule. */
  target_agent_id: string | null;
  /** The team lead a new temp is made under; new-temp schedules only. */
  parent_agent_id?: string | null;
  cli_command?: string | null;
  working_folder?: string | null;
  own_worktree?: boolean;
  repeat: Repeat;
  on: boolean;
  /** Unix milliseconds; null while the schedule is off or done. */
  next_due: number | null;
  last_handled_due: number | null;
  last_missed: number | null;
  off_reason: OffReason | null;
  /** The temp of the newest run that made one, or null. */
  last_temp?: TempRef | null;
  /** Absent in an answer of the older shape, which reads as the person (0035). */
  maker?: Maker;
  last_changer?: Changer;
  /** The count of kept changes; the person's save names the one it read. */
  version?: number;
  /** The memory that this schedule reviews; its text is then fixed (0101/FR-010). */
  memory_scope?: ReviewedScope | null;
}

/** The project or the team whose memory a schedule reviews. */
export interface ReviewedScope {
  kind: "project" | "team";
  id: string;
  name: string;
}

export type ChangeKind = "made" | "edited" | "switched_on" | "switched_off";

/** One kept change of a schedule, as `schedule.history` lists it (0035). */
export interface ChangeRecord {
  /** Unix milliseconds. */
  at: number;
  changer: Changer;
  kind: ChangeKind;
  /** The names of the fields that the change changed; empty for a make. */
  fields: string[];
}

/** What `schedule.history` answers: the runs and the changes, newest first. */
export interface ScheduleHistory {
  runs: RunRecord[];
  changes: ChangeRecord[];
}

/** One row of a schedule's history, as `schedule.history` answers it. */
export interface RunRecord {
  id: number;
  schedule_id: string;
  due: number;
  started: number;
  /** "due" for a run at its time, "now" for Run now. */
  via: "due" | "now";
  /** Null while the run is open. */
  result: string | null;
  reason: string | null;
  /** The temp this run made, or null. */
  temp?: TempRef | null;
}

export interface ScheduleList {
  schedules: Schedule[];
  /** The zone the server computes due times in. */
  zone: string;
}

export const EMPTY_SCHEDULE_LIST: ScheduleList = { schedules: [], zone: "" };

export const NO_SCHEDULES_TEXT = "No schedules.";
export const NO_HISTORY_TEXT = "This schedule has not run yet.";
export const NEVER_RAN_TEXT = "never ran";
export const NOT_SCHEDULED_TEXT = "none";
export const HISTORY_SHOWN = 20;
export const NO_CHANGES_TEXT = "No change is recorded.";

export const WEEKDAYS: readonly { code: WeekdayCode; label: string }[] = [
  { code: "mon", label: "Monday" },
  { code: "tue", label: "Tuesday" },
  { code: "wed", label: "Wednesday" },
  { code: "thu", label: "Thursday" },
  { code: "fri", label: "Friday" },
  { code: "sat", label: "Saturday" },
  { code: "sun", label: "Sunday" },
];

export const REPEAT_KINDS: readonly { value: RepeatKind; label: string }[] = [
  { value: "once", label: "Once" },
  { value: "daily", label: "Every day" },
  { value: "weekly", label: "On chosen days of the week" },
  { value: "every_hours", label: "Every N hours" },
];

const ONLY_PERSON_SWITCHES_ON = "only you can switch it on again";

export const OFF_REASON_TEXT: Record<OffReason, string> = {
  target_deleted:
    "its target agent was deleted; edit it to name another target",
  time_missed:
    "its time was missed while the office was off; edit it to name a new time",
  parent_removed:
    "its parent was deleted or removed; edit it to name another parent",
  agent_switch_off: `agents may no longer manage schedules; ${ONLY_PERSON_SWITCHES_ON}`,
  maker_gone: `the agent that made it is gone; ${ONLY_PERSON_SWITCHES_ON}`,
  maker_role: `the agent that made it is no longer a CEO or team lead; ${ONLY_PERSON_SWITCHES_ON}`,
  out_of_subtree: `its target or parent is no longer under the agent that made it; ${ONLY_PERSON_SWITCHES_ON}`,
  changed_by_agent: `an agent changed its target, parent, or text; ${ONLY_PERSON_SWITCHES_ON}`,
  switched_off_by_person: `it was made by an agent and you switched it off; ${ONLY_PERSON_SWITCHES_ON}`,
  template_refused: `its parent, command, or folder no longer passes the rules of a new schedule; ${ONLY_PERSON_SWITCHES_ON}`,
  agent_archived: `its target, parent, or maker was archived; ${ONLY_PERSON_SWITCHES_ON}`,
  imported: `it came in off with an imported office; ${ONLY_PERSON_SWITCHES_ON}`,
  scope_archived: `its team was archived; ${ONLY_PERSON_SWITCHES_ON}`,
};

const RESULT_TEXT: Record<string, string> = {
  submitted: "Submitted",
  waiting: "Waiting for the agent",
  unsubmitted: "Not submitted",
  withdrawn: "Withdrawn",
  refused: "Refused",
  skipped: "Skipped",
  failed: "Failed",
  missed: "Missed",
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/** The `schedule.list` answer; a malformed answer reads as an empty list. */
export function readScheduleList(result: unknown): ScheduleList {
  if (!isRecord(result)) return EMPTY_SCHEDULE_LIST;
  return {
    schedules: Array.isArray(result.schedules)
      ? (result.schedules as Schedule[])
      : [],
    zone: typeof result.zone === "string" ? result.zone : "",
  };
}

/** The schedule inside an answer or an event, or null when there is none. */
export function readSchedule(value: unknown): Schedule | null {
  if (!isRecord(value) || typeof value.id !== "string") return null;
  return value as unknown as Schedule;
}

/** The `schedule.history` answer, newest first, at most the shown count. */
export function readHistory(result: unknown): ScheduleHistory {
  if (!isRecord(result)) return { runs: [], changes: [] };
  const list = <Item>(value: unknown): Item[] =>
    Array.isArray(value) ? (value as Item[]).slice(0, HISTORY_SHOWN) : [];
  return {
    runs: list<RunRecord>(result.runs),
    changes: list<ChangeRecord>(result.changes),
  };
}

/** "the person", "Ana", or "the office". */
export function changerText(changer: Changer | undefined): string {
  if (changer === undefined || changer.kind === "person") return "the person";
  return changer.kind === "office" ? "the office" : changer.name;
}

/** "the person" or the name an agent had when it made the schedule. */
export function makerText(maker: Maker | undefined): string {
  return changerText(maker);
}

const CHANGE_KIND_TEXT: Record<ChangeKind, string> = {
  made: "Made",
  edited: "Edited",
  switched_on: "Switched on",
  switched_off: "Switched off",
};

/** The wire names of the fields a change lists, in words. */
const CHANGED_FIELD_TEXT: Record<string, string> = {
  name: "name",
  text: "text",
  repeat: "repeat",
  target: "target",
  temp_parent: "parent",
  temp_cli_command: "CLI command",
  temp_working_folder: "working folder",
  temp_own_worktree: "own worktree",
  switched_on: "switch",
};

/** One change as a line: "Edited by Ana: name, repeat". */
export function changeText(change: ChangeRecord): string {
  const head = `${CHANGE_KIND_TEXT[change.kind] ?? change.kind} by ${changerText(change.changer)}`;
  if (change.fields.length === 0) return head;
  const names = change.fields.map(
    (field) => CHANGED_FIELD_TEXT[field] ?? field.replaceAll("_", " "),
  );
  return `${head}: ${names.join(", ")}`;
}

export const STALE_SAVE_TEXT =
  "This schedule changed since this window read it. Nothing was saved. Close this form to see the new version, then make your change again.";
export const GONE_SCHEDULE_TEXT =
  "This schedule was deleted since this window read it. Nothing was saved.";

// The server's words for a request that names an old version.
const STALE_MESSAGE = "the schedule changed since it was read";
const DELETED_MESSAGE = "the schedule was deleted";

/** The refused-stale text for a conflict of the server, or null for another. */
export function staleText(code: string, message: string): string | null {
  if (code !== "conflict") return null;
  if (message.includes(STALE_MESSAGE)) return STALE_SAVE_TEXT;
  if (message.includes(DELETED_MESSAGE)) return GONE_SCHEDULE_TEXT;
  return null;
}

/** A time of the day for a locale-neutral reading, "09:00". */
function timeText(time: string | undefined): string {
  return time ?? "";
}

/** "Mon, 24 Nov 2025" for a "YYYY-MM-DD" date; the date itself when it is none. */
export function dateText(date: string, locale?: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(date);
  if (match === null) return date;
  const [, year, month, day] = match;
  const moment = new Date(
    Date.UTC(Number(year), Number(month) - 1, Number(day)),
  );
  return new Intl.DateTimeFormat(locale, {
    weekday: "short",
    year: "numeric",
    month: "short",
    day: "numeric",
    timeZone: "UTC",
  }).format(moment);
}

/** The repeat in words: "every day at 09:00", "every 6 hours". */
export function repeatWords(repeat: Repeat, locale?: string): string {
  switch (repeat.kind) {
    case "once":
      return `once on ${dateText(repeat.date ?? "", locale)} at ${timeText(repeat.time)}`;
    case "daily":
      return `every day at ${timeText(repeat.time)}`;
    case "weekly": {
      const names = WEEKDAYS.filter((day) =>
        (repeat.days ?? []).includes(day.code),
      ).map((day) => day.label);
      return `every ${names.join(", ")} at ${timeText(repeat.time)}`;
    }
    case "every_hours": {
      const hours = repeat.hours ?? 0;
      return hours === 1 ? "every hour" : `every ${hours} hours`;
    }
  }
}

/**
 * A due time as weekday, date, and time in the machine's zone, or in the
 * given zone (the tests use it); null reads as "none" (0025 D20).
 */
export function dueText(
  millis: number | null,
  timeZone?: string,
  locale?: string,
): string {
  if (millis === null) return NOT_SCHEDULED_TEXT;
  return new Intl.DateTimeFormat(locale, {
    weekday: "short",
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    timeZone,
  }).format(new Date(millis));
}

export function switchText(schedule: Schedule): "on" | "off" {
  return schedule.on ? "on" : "off";
}

/** Why the office switched a schedule off, as a sentence, or null. */
export function offReasonText(schedule: Schedule): string | null {
  return schedule.off_reason === null
    ? null
    : offReasonSentence(schedule.off_reason);
}

export function offReasonSentence(reason: OffReason): string {
  const by = reason === "switched_off_by_person" ? "you" : "the office";
  return `Switched off by ${by}: ${OFF_REASON_TEXT[reason]}.`;
}

/** "the memory of the team Web": what a review schedule looks through. */
export function reviewedScopeText({ kind, name }: ReviewedScope): string {
  return `the memory of the ${kind} ${name}`;
}

export function resultText(result: string | null): string {
  if (result === null) return "Running";
  return RESULT_TEXT[result] ?? result.replaceAll("_", " ");
}

/** The last run of a schedule: its result and its due time. */
export function lastRunText(last: RunRecord | null, timeZone?: string): string {
  if (last === null) return NEVER_RAN_TEXT;
  return `${resultText(last.result)}, due ${dueText(last.due, timeZone)}`;
}

/** "Made by Ana. Last changed by the person." for a row and its description. */
export function authorshipText(schedule: Schedule): string {
  return `Made by ${makerText(schedule.maker)}. Last changed by ${changerText(schedule.last_changer)}.`;
}

/** The accessible name of a row: name, switch, and next run (0025 D19). */
export function rowName(schedule: Schedule, timeZone?: string): string {
  return `${schedule.name}, ${switchText(schedule)}, next run ${dueText(schedule.next_due, timeZone)}`;
}

/** The accessible description of a row: action, repeat, and last result. */
export function rowDescription(
  schedule: Schedule,
  targetName: string,
  last: RunRecord | null,
  timeZone?: string,
): string {
  const reason = offReasonText(schedule);
  const why = reason === null ? "" : ` ${reason}`;
  return `Sends "${schedule.text}" to ${targetName}, ${repeatWords(schedule.repeat)}. Last run: ${lastRunText(last, timeZone)}. ${authorshipText(schedule)}${why}`;
}

export const GONE_AGENT_TEXT = "an agent that is gone";

/** Whom a schedule acts on: its target agent, or the parent of its new temp. */
export function targetText(
  schedule: Schedule,
  agents: readonly { id: string; name: string }[],
): string {
  const nameOf = (id: string | null | undefined): string =>
    agents.find((agent) => agent.id === id)?.name ?? GONE_AGENT_TEXT;
  return schedule.target_kind === "new_temp"
    ? `New temp under ${nameOf(schedule.parent_agent_id)}`
    : nameOf(schedule.target_agent_id);
}

/** One team lead the parent select offers, with the name of its team. */
export interface LeadOption {
  value: string;
  label: string;
}

/** The teams whose leads a new temp can be made under. The shape is named here,
 * because the hierarchy module depends on this one through the memory. */
export interface TeamsWithLeads {
  teams: readonly { name: string; lead: { id: string } | null }[];
}

/** The team leads of the tree, "Ana (Platform)", in the tree's order. */
export function leadOptions(
  tree: TeamsWithLeads,
  agents: readonly { id: string; name: string }[],
): LeadOption[] {
  return tree.teams.flatMap((team) => {
    const lead = agents.find((agent) => agent.id === team.lead?.id);
    return lead === undefined
      ? []
      : [{ value: lead.id, label: `${lead.name} (${team.name})` }];
  });
}

/** The via of a history row as words. */
export function viaText(via: RunRecord["via"]): string {
  return via === "now" ? "Run now" : "Due";
}

// ---- the form ------------------------------------------------------------

export const NAME_MAX_CHARACTERS = 100;
export const TEXT_MAX_CHARACTERS = 8192;
export const MIN_HOURS = 1;
export const MAX_HOURS = 168;

export type FieldName =
  | "name"
  | "text"
  | "repeat"
  | "target"
  | "target_kind"
  | "parent_agent_id"
  | "cli_command"
  | "working_folder";

export const FIELD_LABELS: Record<FieldName, string> = {
  name: "Name",
  text: "Text",
  repeat: "Repeat",
  target: "Target",
  target_kind: "Target kind",
  parent_agent_id: "Parent",
  cli_command: "CLI command",
  working_folder: "Working folder",
};

export const TARGET_KINDS: readonly { value: TargetKind; label: string }[] = [
  { value: "agent", label: "Existing agent" },
  { value: "new_temp", label: "New temp" },
];

export const NO_TEAM_LEAD_TEXT = "A new temp needs a team lead as its parent.";

/** The values of the form, as the person typed them. */
export interface ScheduleDraft {
  name: string;
  text: string;
  targetAgentId: string;
  targetKind: TargetKind;
  parentAgentId: string;
  cliCommand: string;
  workingFolder: string;
  ownWorktree: boolean;
  kind: RepeatKind;
  date: string;
  time: string;
  days: WeekdayCode[];
  hours: string;
  on: boolean;
  /** The memory that the schedule reviews; it fixes the text, the kind of
   * target, and a repeat on one day of the week. */
  reviewedScope: ReviewedScope | null;
}

export function emptyDraft(
  targetAgentId: string,
  parentAgentId = "",
): ScheduleDraft {
  return {
    name: "",
    text: "",
    targetAgentId,
    targetKind: "agent",
    parentAgentId,
    cliCommand: "",
    workingFolder: "",
    ownWorktree: true,
    kind: "daily",
    date: "",
    time: "09:00",
    days: [],
    hours: "6",
    on: true,
    reviewedScope: null,
  };
}

export function draftOf(schedule: Schedule): ScheduleDraft {
  const { repeat } = schedule;
  return {
    name: schedule.name,
    text: schedule.text,
    targetAgentId: schedule.target_agent_id ?? "",
    targetKind: schedule.target_kind ?? "agent",
    parentAgentId: schedule.parent_agent_id ?? "",
    cliCommand: schedule.cli_command ?? "",
    workingFolder: schedule.working_folder ?? "",
    ownWorktree: schedule.own_worktree ?? true,
    kind: repeat.kind,
    date: repeat.date ?? "",
    time: repeat.time ?? "09:00",
    days: [...(repeat.days ?? [])],
    hours: String(repeat.hours ?? 6),
    on: schedule.on,
    reviewedScope: schedule.memory_scope ?? null,
  };
}

function repeatOf(draft: ScheduleDraft): Repeat {
  switch (draft.kind) {
    case "once":
      return { kind: "once", date: draft.date, time: draft.time };
    case "daily":
      return { kind: "daily", time: draft.time };
    case "weekly":
      return { kind: "weekly", days: [...draft.days], time: draft.time };
    case "every_hours":
      return { kind: "every_hours", hours: Number(draft.hours) };
  }
}

/** The fields that say what a schedule runs; an agent target is the default. */
function targetFields(draft: ScheduleDraft): Record<string, unknown> {
  if (draft.targetKind === "agent") {
    return { target_agent_id: draft.targetAgentId };
  }
  return {
    target_kind: "new_temp",
    parent_agent_id: draft.parentAgentId,
    cli_command: draft.cliCommand.trim(),
    working_folder: draft.workingFolder.trim(),
    own_worktree: draft.ownWorktree,
  };
}

/**
 * The fields of `schedule.save`; an edit names its schedule and the version
 * the form was opened on, so a change made since then is refused (0035).
 */
export function saveFields(
  draft: ScheduleDraft,
  scheduleId: string | null,
  version?: number,
): Record<string, unknown> {
  return {
    ...(scheduleId === null ? {} : { schedule_id: scheduleId }),
    ...(scheduleId === null || version === undefined
      ? {}
      : { expected_version: version }),
    name: draft.name.trim(),
    text: draft.text,
    ...targetFields(draft),
    repeat: repeatOf(draft),
    on: draft.on,
  };
}

/** One failing field and the rule it broke, as the server words them. */
export type FieldProblem = FieldFailure;

const RULE_MESSAGES = {
  blank: "must not be blank",
  control_character: "must not have control characters",
  format_character: "must not have invisible or direction-changing characters",
  no_day: "a weekly repeat needs at least one day",
  hours_out_of_range: `hours must be a whole number from ${MIN_HOURS} to ${MAX_HOURS}`,
  bad_time: "a time must be hours and minutes, HH:MM",
  bad_date: "a date must be a real calendar date, YYYY-MM-DD",
  target_missing: "must name an agent that exists",
  parent_missing: "must name a team lead",
} as const;

function problem(
  field: FieldName,
  rule: keyof typeof RULE_MESSAGES | "too_long",
  max = 0,
): FieldProblem {
  const message =
    rule === "too_long"
      ? `must have at most ${max} characters`
      : RULE_MESSAGES[rule];
  return { field, rule, message };
}

// A line break counts as a control character, as in a directive's text.
const CONTROL_CHARACTER = /\p{Cc}/u;
// The names the server refuses (0025 follow-up): zero-width and bidi format
// characters. A directive's text may keep them (an emoji joiner).
const FORMAT_CHARACTER =
  /\u034F|[\u00AD\u0600-\u0605\u061C\u06DD\u070F\u0890\u0891\u08E2\u115F\u1160\u180E\u200B-\u200F\u202A-\u202E\u2060-\u2064\u2066-\u206F\u2800\u3164\uFEFF\uFFA0\uFFF9-\uFFFB\u{110BD}\u{110CD}\u{13430}-\u{1343F}\u{1BCA0}-\u{1BCA3}\u{1D173}-\u{1D17A}\u{E0001}\u{E0020}-\u{E007F}]/u;
const TIME_PATTERN = /^([01]\d|2[0-3]):[0-5]\d$/;
const DATE_PATTERN = /^\d{4}-\d{2}-\d{2}$/;
const WHOLE_NUMBER = /^\d+$/;

function textProblem(
  field: "name" | "text",
  value: string,
  max: number,
): FieldProblem | null {
  if (value.trim() === "") return problem(field, "blank");
  if ([...value].length > max) return problem(field, "too_long", max);
  if (CONTROL_CHARACTER.test(value)) return problem(field, "control_character");
  if (field === "name" && FORMAT_CHARACTER.test(value)) {
    return problem(field, "format_character");
  }
  return null;
}

function isRealDate(date: string): boolean {
  if (!DATE_PATTERN.test(date)) return false;
  const [year, month, day] = date.split("-").map(Number);
  const moment = new Date(Date.UTC(year, month - 1, day));
  return (
    moment.getUTCFullYear() === year &&
    moment.getUTCMonth() === month - 1 &&
    moment.getUTCDate() === day
  );
}

function repeatProblem(draft: ScheduleDraft): FieldProblem | null {
  const needsTime = draft.kind !== "every_hours";
  if (draft.kind === "once" && !isRealDate(draft.date)) {
    return problem("repeat", "bad_date");
  }
  if (needsTime && !TIME_PATTERN.test(draft.time)) {
    return problem("repeat", "bad_time");
  }
  if (draft.kind === "weekly" && draft.days.length === 0) {
    return problem("repeat", "no_day");
  }
  if (draft.kind === "every_hours") {
    const hours = draft.hours.trim();
    const isInRange =
      WHOLE_NUMBER.test(hours) &&
      Number(hours) >= MIN_HOURS &&
      Number(hours) <= MAX_HOURS;
    if (!isInRange) return problem("repeat", "hours_out_of_range");
  }
  return null;
}

function targetProblems(draft: ScheduleDraft): FieldProblem[] {
  if (draft.targetKind === "agent") {
    return draft.targetAgentId === ""
      ? [problem("target", "target_missing")]
      : [];
  }
  const found = [
    draft.parentAgentId === ""
      ? problem("parent_agent_id", "parent_missing")
      : null,
    draft.cliCommand.trim() === "" ? problem("cli_command", "blank") : null,
    draft.workingFolder.trim() === ""
      ? problem("working_folder", "blank")
      : null,
  ];
  return found.filter((item): item is FieldProblem => item !== null);
}

/**
 * The quick checks before a save. They mirror the server's rules for each
 * field; the server decides, and its answer replaces these (0025 D19). A
 * once time in the past and a name that another schedule has are the
 * server's to judge.
 */
export function draftProblems(draft: ScheduleDraft): FieldProblem[] {
  const found = [
    textProblem("name", draft.name, NAME_MAX_CHARACTERS),
    // The office fixed the text of a review; the person cannot repair it.
    draft.reviewedScope === null
      ? textProblem("text", draft.text, TEXT_MAX_CHARACTERS)
      : null,
    repeatProblem(draft),
  ].filter((item): item is FieldProblem => item !== null);
  return [...found, ...targetProblems(draft)];
}

/** The failing fields of a refused save, from the server's `fields`. */
export function fieldProblemsOf(
  fields: FieldFailure[] | undefined,
): FieldProblem[] {
  return fields ?? [];
}

/** One failing field as a sentence: "Name must not be blank". */
export function problemText(item: FieldProblem): string {
  const label = FIELD_LABELS[item.field as FieldName] ?? item.field;
  return `${label} ${item.message}`;
}

/** The problems of one field, in the order given. */
export function problemsOfField(
  problems: readonly FieldProblem[],
  field: FieldName,
): FieldProblem[] {
  return problems.filter((item) => item.field === field);
}
