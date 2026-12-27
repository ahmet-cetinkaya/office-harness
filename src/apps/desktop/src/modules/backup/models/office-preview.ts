// SPDX-License-Identifier: AGPL-3.0-or-later

import { visibleText } from "../../agent";
import {
  readBoolean,
  readNumber,
  readRecord,
  readText,
  readTextList,
} from "./office-fields";

export interface PreviewHold {
  set_by: string;
  reason: string | null;
}

export interface PreviewAgent {
  name: string;
  command: string;
  working_folder: string | null;
  flags: string[];
  env_names: string[];
  startup_prompt: string | null;
  holds: PreviewHold[];
  worktree_branch: string | null;
}

/** An agent by name, or a new temp with its parent, command, and folder. */
export type PreviewTarget =
  | { kind: "agent"; name: string }
  | {
      kind: "new_temp";
      parent: string;
      command: string;
      working_folder: string | null;
      own_worktree: boolean;
    };

export interface PreviewSchedule {
  name: string;
  text: string;
  target: PreviewTarget;
}

/** What the file holds, before anything is written (FR-003). */
export interface OfficePreview {
  counts: {
    teams: number;
    cards: number;
    tasks: number;
    task_sessions: number;
    memory_entries: number;
  };
  /** The titles that stand in each briefing of their scope (0100/FR-008). */
  pinned_memory_titles: string[];
  projects: { name: string; folder: string }[];
  agents: PreviewAgent[];
  schedules: PreviewSchedule[];
  templates: { kind: string; name: string; body: string }[];
  /** Only settings that differ from this office, the permission switches first. */
  settings: { key: string; value: string }[];
  warnings: string[];
}

/** The two settings that let agents act for the person, shown first. */
export const PERMISSION_SWITCHES: readonly string[] = [
  "agents_manage_schedules",
  "agents_edit_definitions",
];

const SETTING_NAMES: Record<string, string> = {
  agents_manage_schedules: "Agents may manage schedules",
  agents_edit_definitions: "Agents may edit definitions",
};

function readList<T>(value: unknown, readItem: (item: unknown) => T): T[] {
  return Array.isArray(value) ? value.map(readItem) : [];
}

function shownText(value: unknown): string {
  return visibleText(readText(value));
}

function shownOptionalText(value: unknown): string | null {
  return typeof value === "string" ? visibleText(value) : null;
}

function shownTextList(value: unknown): string[] {
  return readTextList(value).map(visibleText);
}

function readAgent(value: unknown): PreviewAgent {
  const fields = readRecord(value);
  return {
    name: shownText(fields.name),
    command: shownText(fields.command),
    working_folder: shownOptionalText(fields.working_folder),
    flags: shownTextList(fields.flags),
    env_names: shownTextList(fields.env_names),
    startup_prompt: shownOptionalText(fields.startup_prompt),
    holds: readList(fields.holds, (hold) => {
      const holdFields = readRecord(hold);
      return {
        set_by: readText(holdFields.set_by),
        reason: shownOptionalText(holdFields.reason),
      };
    }),
    worktree_branch: shownOptionalText(fields.worktree_branch),
  };
}

/** The server writes a target as `{ "agent": name }` or `{ "new_temp": {...} }`. */
function readTarget(value: unknown): PreviewTarget {
  const fields = readRecord(value);
  if (typeof fields.agent === "string") {
    return { kind: "agent", name: visibleText(fields.agent) };
  }
  const temp = readRecord(fields.new_temp);
  return {
    kind: "new_temp",
    parent: shownText(temp.parent),
    command: shownText(temp.command),
    working_folder: shownOptionalText(temp.working_folder),
    own_worktree: readBoolean(temp.own_worktree),
  };
}

function isPermissionSwitch(setting: { key: string }): boolean {
  return PERMISSION_SWITCHES.includes(setting.key);
}

/**
 * The preview that the core joined from its pages. Every text of the file is
 * shown through the visible-text rule (0016/FR-009). The server already puts
 * the permission switches first; the reader keeps that order whatever the
 * answer holds.
 */
export function readOfficePreview(value: unknown): OfficePreview {
  const fields = readRecord(value);
  const counts = readRecord(fields.counts);
  const settings = readList(fields.settings, (item) => {
    const setting = readRecord(item);
    return { key: readText(setting.key), value: shownText(setting.value) };
  });
  return {
    counts: {
      teams: readNumber(counts.teams),
      cards: readNumber(counts.cards),
      tasks: readNumber(counts.tasks),
      task_sessions: readNumber(counts.task_sessions),
      memory_entries: readNumber(counts.memory_entries),
    },
    pinned_memory_titles: shownTextList(
      readRecord(fields.memory).pinned_titles,
    ),
    projects: readList(fields.projects, (item) => {
      const project = readRecord(item);
      return {
        name: shownText(project.name),
        folder: shownText(project.folder),
      };
    }),
    agents: readList(fields.agents, readAgent),
    schedules: readList(fields.schedules, (item) => {
      const schedule = readRecord(item);
      return {
        name: shownText(schedule.name),
        text: shownText(schedule.text),
        target: readTarget(schedule.target),
      };
    }),
    templates: readList(fields.templates, (item) => {
      const template = readRecord(item);
      return {
        kind: readText(template.kind),
        name: shownText(template.name),
        body: shownText(template.body),
      };
    }),
    settings: [
      ...settings.filter(isPermissionSwitch),
      ...settings.filter((setting) => !isPermissionSwitch(setting)),
    ],
    warnings: shownTextList(fields.warnings),
  };
}

/** A setting key as the person reads it. */
export function settingName(key: string): string {
  return SETTING_NAMES[key] ?? key.replaceAll("_", " ");
}

const SET_BY_TEXT: Record<string, string> = {
  person: "you",
  office: "the office",
};

/** The holds of an agent as one line, each with who set it and why. */
export function holdsText(
  holds: readonly { set_by: string; reason: string | null }[],
): string {
  if (holds.length === 0) return "none";
  return holds
    .map((hold) => {
      const setBy = SET_BY_TEXT[hold.set_by] ?? hold.set_by;
      return hold.reason === null
        ? `set by ${setBy}`
        : `set by ${setBy}: ${hold.reason}`;
    })
    .join("; ");
}

/** A schedule's target as one line. */
export function targetText(target: PreviewTarget): string {
  if (target.kind === "agent") return target.name;
  const folder = target.working_folder ?? "no folder";
  const worktree = target.own_worktree ? ", own worktree" : "";
  return `a new temp under ${target.parent}: ${target.command} in ${folder}${worktree}`;
}
