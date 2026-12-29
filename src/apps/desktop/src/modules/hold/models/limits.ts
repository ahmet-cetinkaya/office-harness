// SPDX-License-Identifier: AGPL-3.0-or-later

/** One rate limit of the office settings (contract: settings keys, FR-009). */
export interface LimitSetting {
  key: string;
  label: string;
  defaultValue: number;
}

export const LIMIT_MIN = 1;
export const LIMIT_MAX = 1000;
export const LIMIT_INVALID_MESSAGE =
  "a limit is a whole number of at least 1 and at most 1000";

/** The eight limits, in the order the dialog lists them. */
export const LIMIT_SETTINGS: readonly LimitSetting[] = [
  {
    key: "limit_directives_per_agent",
    label: "Directives sent by one agent",
    defaultValue: 10,
  },
  {
    key: "limit_directives_per_target",
    label: "Directives sent to one target agent",
    defaultValue: 3,
  },
  {
    key: "limit_creates_per_agent",
    label: "Agents created by one agent",
    defaultValue: 5,
  },
  {
    key: "limit_lifecycle_per_agent",
    label: "Starts, stops, new tasks, sleeps, and wakes by one agent",
    defaultValue: 10,
  },
  {
    key: "limit_reports_per_agent",
    label: "Reports sent by one agent",
    defaultValue: 5,
  },
  {
    key: "limit_secret_reads_per_agent",
    label: "Reads of secrets by one agent",
    defaultValue: 20,
  },
  {
    key: "limit_board_changes_per_agent",
    label: "Board changes by one agent",
    defaultValue: 20,
  },
  {
    key: "limit_schedule_changes_per_agent",
    label: "Schedule changes by one agent",
    defaultValue: 10,
  },
];

/** A temporary agent setting: a whole number in its own range (0020, D2). */
export interface TempSetting {
  key: string;
  label: string;
  defaultValue: number;
  min: number;
  max: number;
  invalidMessage: string;
}

/** The two settings of temporary agents, in the order the dialog lists them. */
export const TEMP_SETTINGS: readonly TempSetting[] = [
  {
    key: "temp_cap",
    label: "Temp cap",
    defaultValue: 8,
    min: 1,
    max: 100,
    invalidMessage: "temp_cap is a whole number from 1 to 100",
  },
  {
    key: "temp_idle_minutes",
    label: "Temp idle limit, minutes",
    defaultValue: 30,
    min: 5,
    max: 1440,
    invalidMessage:
      "temp_idle_minutes is a whole number of minutes from 5 to 1440",
  },
];

/**
 * The schedule cap: how many schedules the office keeps (0025), and how many
 * schedules one agent keeps (0035).
 */
export const SCHEDULE_SETTINGS: readonly TempSetting[] = [
  {
    key: "schedule_cap",
    label: "Schedule cap",
    defaultValue: 50,
    min: 1,
    max: 200,
    invalidMessage: "schedule_cap is a whole number from 1 to 200",
  },
  {
    key: "limit_schedules_per_agent",
    label: "Schedules kept by one agent",
    defaultValue: 10,
    min: 1,
    max: 50,
    invalidMessage: "limit_schedules_per_agent is a whole number from 1 to 50",
  },
];

/** The limit of structure changes that one agent makes (0074). */
export const STRUCTURE_SETTINGS: readonly TempSetting[] = [
  {
    key: "limit_structure_changes_per_agent",
    label: "Structure changes by one agent",
    defaultValue: 20,
    min: 1,
    max: 100,
    invalidMessage:
      "limit_structure_changes_per_agent is a whole number from 1 to 100",
  },
];

/** The limit of entries that one agent adds, replaces, or proposes (0100). */
export const MEMORY_SETTINGS: readonly TempSetting[] = [
  {
    key: "limit_memory_writes_per_agent",
    label: "Memory writes by one agent",
    defaultValue: 20,
    min: 1,
    max: 100,
    invalidMessage:
      "limit_memory_writes_per_agent is a whole number from 1 to 100",
  },
];

/** The settings with a range of their own, by heading, as the section shows them. */
export const SETTING_GROUPS: readonly {
  heading: string;
  settings: readonly TempSetting[];
}[] = [
  { heading: "Temporary agents", settings: TEMP_SETTINGS },
  { heading: "Schedules", settings: SCHEDULE_SETTINGS },
  { heading: "Office structure", settings: STRUCTURE_SETTINGS },
  { heading: "Memory", settings: MEMORY_SETTINGS },
];

const RANGED_SETTINGS = SETTING_GROUPS.flatMap((group) => group.settings);

/** The switch that lets CEO and team lead agents manage schedules (0035). */
export const AGENTS_MANAGE_SCHEDULES_KEY = "agents_manage_schedules";
export const AGENTS_MANAGE_SCHEDULES_HELP_TEXT =
  "CEO and team lead agents may make, edit, switch, and delete schedules of their own subtree. Your own schedules stay yours: an agent that changes the target, parent, or text of one switches it off. Turning this off switches off every schedule that an agent made, and only the person can switch such a schedule on again.";
export const AGENTS_MANAGE_SCHEDULES_ON_TEXT =
  "On: agents may manage schedules.";
export const AGENTS_MANAGE_SCHEDULES_OFF_TEXT =
  "Off: agents cannot manage schedules.";

/** The switch that lets CEO and team lead agents edit agent definitions (0037, FR-010). */
export const AGENTS_EDIT_DEFINITIONS_KEY = "agents_edit_definitions";
export const AGENTS_EDIT_DEFINITIONS_HELP_TEXT =
  "CEO and team lead agents may change the name, command, working folder, and project of agents in their own subtree, except the command, folder, and project of an agent that holds a secret. Each change adds an entry to the action record and a notification. Your own changes are not limited by this setting.";
export const AGENTS_EDIT_DEFINITIONS_ON_TEXT =
  "On: agents may edit agent definitions.";
export const AGENTS_EDIT_DEFINITIONS_OFF_TEXT =
  "Off: agents cannot edit agent definitions.";

/** The switch that lets a CEO and team lead agents change the office structure (0074, D2). */
export const AGENTS_CHANGE_STRUCTURE_KEY = "agents_change_structure";
export const AGENTS_CHANGE_STRUCTURE_HELP_TEXT =
  "A CEO may make and rename projects and teams, move teams and agents, and change team leads. Deletes, archives, grants of secrets, and a change of the agent's own command or folder wait for your Accept. Turning this off stops all of this. A team lead can still create members of its own team, and a CEO can still create members below a team lead.";
export const AGENTS_CHANGE_STRUCTURE_ON_TEXT =
  "On: agents may change the office structure.";
export const AGENTS_CHANGE_STRUCTURE_OFF_TEXT =
  "Off: agents cannot change the office structure.";

/** A stored value that is not "off" reads as on, the default. */
export function agentsManageSchedulesOf(stored: string): boolean {
  return stored !== "off";
}

export function agentsEditDefinitionsOf(stored: string): boolean {
  return stored !== "off";
}

export function agentsChangeStructureOf(stored: string): boolean {
  return stored !== "off";
}

export function agentsChangeStructureValue(isOn: boolean): string {
  return isOn ? "on" : "off";
}

export function agentsEditDefinitionsValue(isOn: boolean): string {
  return isOn ? "on" : "off";
}

export function agentsManageSchedulesValue(isOn: boolean): string {
  return isOn ? "on" : "off";
}

/** Every setting that the limits dialog stores, rate limits first. */
export const ALL_LIMIT_SETTINGS: readonly {
  key: string;
  defaultValue: number;
}[] = [...LIMIT_SETTINGS, ...RANGED_SETTINGS];

const WHOLE_NUMBER = /^\d+$/;

/** The message that refuses the text as a limit, or null when it is one. */
export function limitProblem(text: string): string | null {
  const trimmed = text.trim();
  if (!WHOLE_NUMBER.test(trimmed)) return LIMIT_INVALID_MESSAGE;
  const value = Number(trimmed);
  return value >= LIMIT_MIN && value <= LIMIT_MAX
    ? null
    : LIMIT_INVALID_MESSAGE;
}

/** The message that refuses the text as the temp setting, or null. */
export function tempProblem(text: string, setting: TempSetting): string | null {
  const trimmed = text.trim();
  if (!WHOLE_NUMBER.test(trimmed)) return setting.invalidMessage;
  const value = Number(trimmed);
  return value >= setting.min && value <= setting.max
    ? null
    : setting.invalidMessage;
}

/** The first setting whose text is refused, with the reason, or null. */
export function firstLimitProblem(
  values: Record<string, string>,
): { limit: { key: string; label: string }; problem: string } | null {
  for (const limit of LIMIT_SETTINGS) {
    const problem = limitProblem(values[limit.key]);
    if (problem !== null) return { limit, problem };
  }
  for (const setting of RANGED_SETTINGS) {
    const problem = tempProblem(values[setting.key], setting);
    if (problem !== null) return { limit: setting, problem };
  }
  return null;
}
