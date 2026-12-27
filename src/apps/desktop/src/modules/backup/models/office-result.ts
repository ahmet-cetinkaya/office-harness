// SPDX-License-Identifier: AGPL-3.0-or-later

import { visibleText } from "../../agent";
import { OFF_REASON_TEXT, type OffReason } from "../../schedule";
import {
  readBoolean,
  readNumber,
  readRecord,
  readText,
  readTextList,
} from "./office-fields";

/** The number of records of each kind (contract 0061, `counts`). */
export interface OfficeCounts {
  projects: number;
  agents: number;
  teams: number;
  templates: number;
  schedules: number;
  cards: number;
  tasks: number;
  task_sessions: number;
  memory_entries: number;
}

/** What the person is told before the file is written (FR-002). */
export interface ExportNotice {
  not_held: string[];
  environment_values_emptied: number;
  placeholders_made_nameless: number;
  written_as_is: string[];
}

/** The answer of `office.export.prepare`. */
export interface PreparedExport {
  export_id: string;
  size_bytes: number;
  notice: ExportNotice;
  counts: OfficeCounts;
  /** Why the file leaves the memory out, or null when it holds it. */
  memory_left_out: string | null;
}

/** The answer of `office.export.done`, after the file is in place. */
export type ExportResult = Pick<PreparedExport, "counts" | "memory_left_out">;

export interface AgentEnvironment {
  agent: string;
  names: string[];
}

export interface ScheduleOff {
  name: string;
  reason: string;
}

/** One link that did not come: the record, its role, and the name it had. */
export interface NotCarriedLink {
  record: string;
  role: string;
  name: string;
}

export interface HeldBy {
  set_by: string;
  reason: string | null;
}

export interface AgentHeld {
  agent: string;
  holds: HeldBy[];
}

/** What an import did and what is left to do (FR-008). */
export interface ImportResult {
  counts: OfficeCounts;
  /** The titles that agents get in their briefing from now on (0100/FR-008). */
  pinned_memory_titles: string[];
  placeholders_nameless: number;
  environment_variables_without_value: AgentEnvironment[];
  schedules_off: ScheduleOff[];
  links_not_carried: {
    cards: NotCarriedLink[];
    task_sessions: NotCarriedLink[];
    schedules: NotCarriedLink[];
  };
  agents_held: AgentHeld[];
  holds_in_force: boolean;
  secrets_not_carried: boolean;
  card_data_not_carried: string[];
  left_to_do: string[];
}

const COUNT_NAMES: [keyof OfficeCounts, string, string][] = [
  ["projects", "project", "projects"],
  ["agents", "agent", "agents"],
  ["teams", "team", "teams"],
  ["templates", "template", "templates"],
  ["schedules", "schedule", "schedules"],
  ["cards", "card", "cards"],
  ["tasks", "task", "tasks"],
  ["task_sessions", "task session", "task sessions"],
  ["memory_entries", "memory entry", "memory entries"],
];

const BYTES_PER_KIB = 1024;
const BYTES_PER_MIB = BYTES_PER_KIB * 1024;

export function readCounts(value: unknown): OfficeCounts {
  const fields = readRecord(value);
  return {
    projects: readNumber(fields.projects),
    agents: readNumber(fields.agents),
    teams: readNumber(fields.teams),
    templates: readNumber(fields.templates),
    schedules: readNumber(fields.schedules),
    cards: readNumber(fields.cards),
    tasks: readNumber(fields.tasks),
    task_sessions: readNumber(fields.task_sessions),
    memory_entries: readNumber(fields.memory_entries),
  };
}

/** The counts as one sentence part, such as "2 agents, 1 project, 0 cards". */
export function countsText(counts: OfficeCounts): string {
  return COUNT_NAMES.map(([key, one, many]) => {
    const count = counts[key];
    return `${count} ${count === 1 ? one : many}`;
  }).join(", ");
}

const LEFT_OUT_REASONS: Record<string, string> = {
  too_large: "it is too large for the file",
};

/** Why an export leaves the memory of projects and teams out (0100/FR-008),
 * from the answer before the write or after it; null when the file holds it. */
function readMemoryLeftOut(value: unknown): string | null {
  const { left_out: reason } = readRecord(readRecord(value).memory);
  return typeof reason === "string" ? visibleText(reason) : null;
}

/** What the file says of the memory of projects and teams. */
export function memoryInFileText(leftOut: string | null): string {
  return leftOut === null
    ? "Earlier versions of memory entries are not in the file."
    : `The memory of projects and teams is not in the file: ${LEFT_OUT_REASONS[leftOut] ?? leftOut.replaceAll("_", " ")}.`;
}

/** A size in bytes as the person reads it, such as "1.5 MiB". */
export function sizeText(bytes: number): string {
  if (bytes < BYTES_PER_KIB) return `${bytes} bytes`;
  if (bytes < BYTES_PER_MIB) return `${(bytes / BYTES_PER_KIB).toFixed(1)} KiB`;
  return `${(bytes / BYTES_PER_MIB).toFixed(1)} MiB`;
}

/** A link that did not come, such as "Fix login: assignee Ana". */
export function linkText(link: NotCarriedLink): string {
  return `${link.record}: ${link.role} ${link.name}`;
}

/** A list as one phrase, such as "comments, activity, and attachments". */
export function listText(items: string[]): string {
  if (items.length < 3) return items.join(" and ");
  return `${items.slice(0, -1).join(", ")}, and ${items.at(-1)}`;
}

export function readExportResult(value: unknown): ExportResult {
  return {
    counts: readCounts(readRecord(value).counts),
    memory_left_out: readMemoryLeftOut(value),
  };
}

export function readPreparedExport(value: unknown): PreparedExport {
  const fields = readRecord(value);
  const notice = readRecord(fields.notice);
  return {
    export_id: readText(fields.export_id),
    size_bytes: readNumber(fields.size_bytes),
    notice: {
      not_held: readTextList(notice.not_held).map(visibleText),
      environment_values_emptied: readNumber(notice.environment_values_emptied),
      placeholders_made_nameless: readNumber(notice.placeholders_made_nameless),
      written_as_is: readTextList(notice.written_as_is).map(visibleText),
    },
    ...readExportResult(value),
  };
}

function readList<T>(value: unknown, readItem: (item: unknown) => T): T[] {
  return Array.isArray(value) ? value.map(readItem) : [];
}

function readLink(value: unknown): NotCarriedLink {
  const fields = readRecord(value);
  return {
    record: visibleText(readText(fields.record)),
    role: readText(fields.role),
    name: visibleText(readText(fields.name)),
  };
}

function readOptionalText(value: unknown): string | null {
  return typeof value === "string" ? visibleText(value) : null;
}

/**
 * The result of a completed import. Every text of the file is shown through
 * the visible-text rule (0016/FR-009), so no control character reaches the
 * page.
 */
export function readImportResult(value: unknown): ImportResult {
  const fields = readRecord(value);
  const links = readRecord(fields.links_not_carried);
  return {
    counts: readCounts(fields.counts),
    pinned_memory_titles: readTextList(
      readRecord(fields.memory).pinned_titles,
    ).map(visibleText),
    placeholders_nameless: readNumber(fields.placeholders_nameless),
    environment_variables_without_value: readList(
      fields.environment_variables_without_value,
      (item) => {
        const entry = readRecord(item);
        return {
          agent: visibleText(readText(entry.agent)),
          names: readTextList(entry.names).map(visibleText),
        };
      },
    ),
    schedules_off: readList(fields.schedules_off, (item) => {
      const entry = readRecord(item);
      return {
        name: visibleText(readText(entry.name)),
        reason: readText(entry.reason),
      };
    }),
    links_not_carried: {
      cards: readList(links.cards, readLink),
      task_sessions: readList(links.task_sessions, readLink),
      schedules: readList(links.schedules, readLink),
    },
    agents_held: readList(fields.agents_held, (item) => {
      const entry = readRecord(item);
      return {
        agent: visibleText(readText(entry.agent)),
        holds: readList(entry.holds, (hold) => {
          const holdFields = readRecord(hold);
          return {
            set_by: readText(holdFields.set_by),
            reason: readOptionalText(holdFields.reason),
          };
        }),
      };
    }),
    holds_in_force: readBoolean(fields.holds_in_force),
    secrets_not_carried: readBoolean(fields.secrets_not_carried),
    card_data_not_carried: readTextList(fields.card_data_not_carried),
    left_to_do: readTextList(fields.left_to_do),
  };
}

function isOffReason(reason: string): reason is OffReason {
  return Object.hasOwn(OFF_REASON_TEXT, reason);
}

/** Why a schedule came in off, in the words of the schedule list. */
export function scheduleOffText(reason: string): string {
  return isOffReason(reason)
    ? OFF_REASON_TEXT[reason]
    : reason.replaceAll("_", " ");
}
