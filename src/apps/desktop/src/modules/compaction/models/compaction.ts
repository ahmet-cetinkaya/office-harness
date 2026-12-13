// SPDX-License-Identifier: AGPL-3.0-or-later

import { formatTimestamp } from "$shared/utils";

export interface CompactionRule {
  share_level: number | null;
  daily_time: string | null;
}

export type LevelState = "off" | "not_offered" | "armed" | "due" | "waits";

/** One run of a compaction, as `compaction.get` lists it. */
export interface CompactionRun {
  id: number;
  asked_at: number;
  /** The trigger text: "share level 70%", "daily time 09:00", "compact now". */
  trigger: string;
  actor: string;
  /** Null while the run is open. */
  result: string | null;
  reason: string | null;
  share_before: number | null;
  share_after: number | null;
}

/** The `CompactionView` of the `compaction.*` answers. */
export interface CompactionView {
  rule: CompactionRule;
  command_offered: boolean;
  command_reason: string | null;
  share_offered: boolean;
  share_reason: string | null;
  level_state: LevelState;
  due_delay: string | null;
  waits_result: string | null;
  waiting_place: number | null;
  runs: CompactionRun[];
}

export const SHARE_LEVEL_MIN = 50;
export const SHARE_LEVEL_MAX = 95;

export const RULE_GROUP_TITLE = "Compaction rule";
export const SHARE_LEVEL_LABEL = "Compact at context share (%)";
export const DAILY_TIME_LABEL = "Compact daily at";
export const SECTION_TITLE = "Compaction";
export const SHARE_LEVEL_PROBLEM = `The share level must be a whole number from ${SHARE_LEVEL_MIN} to ${SHARE_LEVEL_MAX}.`;
export const DAILY_TIME_PROBLEM =
  "The daily time must be a time of day, HH:MM.";
export const NO_COMMAND_TEXT = "No compaction command known for this CLI";
export const COMPACTION_WAITS_TEXT = "A compaction already waits.";
export const NO_RUNS_TEXT = "No compaction runs yet.";

const WHOLE_NUMBER = /^\d+$/;
const TIME_OF_DAY = /^([01]\d|2[0-3]):[0-5]\d$/;
const DAILY_TIME_POSSIBLE_TEXT = "a daily time is possible";

export type FieldReading<Value> =
  { isValid: true; value: Value | null } | { isValid: false; problem: string };

/** An empty field means no share level; anything else must be 50 to 95. */
export function readShareLevelField(text: string): FieldReading<number> {
  const trimmed = text.trim();
  if (trimmed === "") return { isValid: true, value: null };
  const level = WHOLE_NUMBER.test(trimmed) ? Number(trimmed) : Number.NaN;
  if (!(level >= SHARE_LEVEL_MIN && level <= SHARE_LEVEL_MAX)) {
    return { isValid: false, problem: SHARE_LEVEL_PROBLEM };
  }
  return { isValid: true, value: level };
}

/** An empty field means no daily time; anything else must be HH:MM. */
export function readDailyTimeField(text: string): FieldReading<string> {
  const trimmed = text.trim();
  if (trimmed === "") return { isValid: true, value: null };
  if (!TIME_OF_DAY.test(trimmed)) {
    return { isValid: false, problem: DAILY_TIME_PROBLEM };
  }
  return { isValid: true, value: trimmed };
}

const UNKNOWN_REASON_TEXT = "the reason is unknown";

export function shareNotOfferedAtSaveText(reason: string | null): string {
  return `The share level is not offered for this agent: ${reason ?? UNKNOWN_REASON_TEXT}`;
}

export function ruleText(rule: CompactionRule): string {
  const { share_level: level, daily_time: time } = rule;
  if (level !== null && time !== null) {
    return `compact at ${level}% context, and daily at ${time}`;
  }
  if (level !== null) return `compact at ${level}% context`;
  if (time !== null) return `daily at ${time}`;
  return "off";
}

export function ruleLineText(rule: CompactionRule): string {
  return `${RULE_GROUP_TITLE}: ${ruleText(rule)}`;
}

/** Why the share level is not offered, with the way out; null otherwise. */
export function shareNotOfferedText(view: CompactionView): string | null {
  if (view.share_offered) return null;
  return `${view.share_reason ?? UNKNOWN_REASON_TEXT}; ${DAILY_TIME_POSSIBLE_TEXT}`;
}

/** The state of the share level rule as text; null while it is off. */
export function levelStateText(view: CompactionView): string | null {
  switch (view.level_state) {
    case "armed":
      return "armed";
    case "due": {
      const base =
        "compaction due: asked for at the next change to waiting for input";
      return view.due_delay === null
        ? base
        : `${base}, delayed while ${view.due_delay}`;
    }
    case "waits":
      return `rule waits: last compaction ${view.waits_result ?? "unknown"}, armed again at a reading below ${view.rule.share_level ?? ""}%`;
    case "not_offered":
      return shareNotOfferedText(view);
    case "off":
      return null;
  }
}

export function waitingRunText(place: number): string {
  return `compaction waits, place ${place} in the queue`;
}

export function hasOpenRun(view: CompactionView): boolean {
  return (
    view.waiting_place !== null || view.runs.some((run) => run.result === null)
  );
}

export interface CompactNowAvailability {
  isDisabled: boolean;
  note: string | null;
}

export function compactNowAvailability(
  view: CompactionView,
): CompactNowAvailability {
  if (!view.command_offered) return { isDisabled: true, note: NO_COMMAND_TEXT };
  if (hasOpenRun(view)) {
    return { isDisabled: true, note: COMPACTION_WAITS_TEXT };
  }
  return { isDisabled: false, note: null };
}

function contextText(run: CompactionRun): string | null {
  const parts = [
    run.share_before === null ? null : `${run.share_before}% before`,
    run.share_after === null ? null : `${run.share_after}% after`,
  ].filter((part) => part !== null);
  return parts.length === 0 ? null : `context ${parts.join(", ")}`;
}

/** One run as a row; the parts that are not known are left out. */
export function runRowText(run: CompactionRun): string {
  const outcome = [run.result, run.reason]
    .filter((part) => part !== null && part !== "")
    .join(": ");
  return [formatTimestamp(run.asked_at), run.trigger, outcome, contextText(run)]
    .filter((part) => part !== null && part !== "")
    .join(" ");
}

/** What the rule fields ask to save, from the texts in the two fields. */
export type RuleChange =
  | { kind: "unchanged" }
  | { kind: "invalid"; shareProblem: string | null; timeProblem: string | null }
  | { kind: "changed"; rule: CompactionRule };

export function ruleChangeOf(
  view: CompactionView,
  shareText: string,
  timeText: string,
): RuleChange {
  const share = readShareLevelField(shareText);
  const time = readDailyTimeField(timeText);
  const shareProblem = share.isValid ? null : share.problem;
  const timeProblem = time.isValid ? null : time.problem;
  if (!share.isValid || !time.isValid) {
    return { kind: "invalid", shareProblem, timeProblem };
  }
  const rule = { share_level: share.value, daily_time: time.value };
  const isShareChanged = rule.share_level !== view.rule.share_level;
  if (!isShareChanged && rule.daily_time === view.rule.daily_time) {
    return { kind: "unchanged" };
  }
  if (isShareChanged && rule.share_level !== null && !view.share_offered) {
    return {
      kind: "invalid",
      shareProblem: shareNotOfferedAtSaveText(view.share_reason),
      timeProblem: null,
    };
  }
  return { kind: "changed", rule };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function textOrNull(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

function numberOrNull(value: unknown): number | null {
  return typeof value === "number" ? value : null;
}

function readRun(value: unknown): CompactionRun | null {
  if (!isRecord(value)) return null;
  if (typeof value.id !== "number" || typeof value.asked_at !== "number") {
    return null;
  }
  return {
    id: value.id,
    asked_at: value.asked_at,
    trigger: textOrNull(value.trigger) ?? "",
    actor: textOrNull(value.actor) ?? "",
    result: textOrNull(value.result),
    reason: textOrNull(value.reason),
    share_before: numberOrNull(value.share_before),
    share_after: numberOrNull(value.share_after),
  };
}

const LEVEL_STATES: readonly string[] = [
  "off",
  "not_offered",
  "armed",
  "due",
  "waits",
];

/** The view inside an answer, or null when the answer is unreadable. */
export function readCompactionView(value: unknown): CompactionView | null {
  if (!isRecord(value) || !isRecord(value.rule)) return null;
  if (!LEVEL_STATES.includes(String(value.level_state))) return null;
  return {
    rule: {
      share_level: numberOrNull(value.rule.share_level),
      daily_time: textOrNull(value.rule.daily_time),
    },
    command_offered: value.command_offered === true,
    command_reason: textOrNull(value.command_reason),
    share_offered: value.share_offered === true,
    share_reason: textOrNull(value.share_reason),
    level_state: value.level_state as LevelState,
    due_delay: textOrNull(value.due_delay),
    waits_result: textOrNull(value.waits_result),
    waiting_place: numberOrNull(value.waiting_place),
    runs: Array.isArray(value.runs)
      ? value.runs.flatMap((run) => readRun(run) ?? [])
      : [],
  };
}
