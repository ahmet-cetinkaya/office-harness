// SPDX-License-Identifier: AGPL-3.0-or-later

import { visibleText } from "./task-text";

/** The status words the server sends (FR-014). */
const STATUS_TEXT: Record<string, string> = {
  starting: "starting",
  working: "working",
  waiting_for_input: "waiting for input",
  exited: "exited",
  failed: "failed",
  stopped: "stopped",
  interrupted: "interrupted",
  asleep: "asleep",
};

const ACTIVE_STATUSES: readonly string[] = [
  "starting",
  "working",
  "waiting_for_input",
];

const DEFINITION_LOCKING_STATUSES: readonly string[] = [
  "starting",
  "working",
  "waiting_for_input",
  "asleep",
];

/** True while the command, working folder, and project cannot change (0037, FR-003); the same set as the server's `locks_definition`. */
export function locksDefinition(status: string): boolean {
  return DEFINITION_LOCKING_STATUSES.includes(status);
}

/** True for an agent that starts in the folder of its project: it has neither a working folder nor a worktree of its own (0097 Terms, folder agent). */
export function startsInProjectFolder(
  agent: Pick<Agent, "working_folder" | "worktree" | "project_id">,
): boolean {
  return (
    agent.project_id !== null &&
    agent.working_folder === null &&
    (agent.worktree ?? null) === null
  );
}

/** The last task the office gave an agent, or a user set (0011). */
export interface AgentTask {
  text: string;
  /** Unix ms, from the server clock. */
  set_at: number;
  source: "directive" | "user";
}

/** The own worktree of an agent (0010, FR-003). */
export interface AgentWorktree {
  repository: string;
  base: string;
  branch: string;
  folder: string;
}

/** What marks a temporary agent: its one job and who created it (0020). */
export interface AgentTemp {
  objective: string;
  /** "user", or the id of the agent that created it. */
  creator: string;
  /** The name of the schedule that made it, kept after the schedule is gone; null otherwise. */
  creator_label?: string | null;
  /** The name of the agent that made that schedule; null when the person made it. */
  creator_maker?: string | null;
}

/** Where an agent's status comes from (0024 FR-019). */
export type HookSource = "estimated" | "exact" | "late";

/** The hook state of an agent with a running session (0024 D9). */
export interface AgentHook {
  source: HookSource;
  /** Why the status is not exact; null for an exact one. */
  reason: string | null;
  ask_open: boolean;
  compacting: boolean;
  /** Why the office cannot continue the session, or did not as expected; null for none (0053 D12). */
  note: string | null;
}

/** What the office does about a kept-awake CEO now (0088, FR-005). */
export type KeepAwakeStateName =
  | "awake"
  | "starting"
  | "retry_wait"
  | "stopped_by_person"
  | "held"
  | "office_held"
  | "gave_up"
  | "may_still_run";

export interface KeepAwakeState {
  state: KeepAwakeStateName;
  /** 0 to 3. */
  short_runs: number;
  /** Unix ms of the next start for `retry_wait`; null otherwise. */
  next_start_at: number | null;
  /** The reason of the hold for `held` and `office_held`; null otherwise. */
  hold_reason: string | null;
}

export interface Agent {
  id: string;
  name: string;
  command: string;
  working_folder: string | null;
  project_id: string | null;
  machine_id: string;
  status: string;
  created_at: number;
  /** The agent's last output line, plain text, or null before any output. */
  last_line: string | null;
  /** Absent or null when the agent has no task text. */
  task?: AgentTask | null;
  /** The task of the current task session; null when the latest run holds none (0052). */
  task_id?: string | null;
  task_name?: string | null;
  /** Absent or null when the agent works in its own folder. */
  worktree?: AgentWorktree | null;
  /** Null, or absent, for an agent that is not a temp. */
  temp?: AgentTemp | null;
  /** The person's text for the agent's briefing; null, or absent, for none (0068). */
  persona?: string | null;
  /** Null, or absent, for an agent with no running session. */
  hook?: AgentHook | null;
  /** The keep-awake switch; only a CEO has it on (0088). */
  keep_awake?: boolean;
  /** Null, or absent, unless the agent is a CEO with the switch on. */
  keep_awake_state?: KeepAwakeState | null;
}

export interface Project {
  id: string;
  name: string;
  folder: string;
}

/** A null value is "no value": the CLI does not get the variable (0009/FR-011). */
export interface EnvironmentEntry {
  name: string;
  value: string | null;
}

/** What office-harness adds when it starts one agent (FR-022). */
export interface Additions {
  flags: string[];
  env: EnvironmentEntry[];
  startup_prompt: string | null;
}

export interface AdditionsView extends Additions {
  updated_at: number;
  applies_next_session: boolean;
}

/** When the CLI gets a name that it does not show yet (0109). */
export type NameArrival =
  "when_free" | "with_next_message" | "at_next_continue";

export interface Session {
  id: string;
  agent_id: string;
  cli_session_id: string | null;
  continued_from: string | null;
  additions_snapshot: Additions;
  started_at: number;
  ended_at: number | null;
  exit_result: string | null;
  can_continue: boolean;
  reason?: string;
  /** The name and whether the CLI shows it; absent for a session with no name (0102). */
  session_name?: string;
  name_in_cli?: boolean;
  /** Absent when the CLI shows the name or does not get it. */
  name_arrival?: NameArrival;
  /** The fields of a task session; absent for a run that holds none (0052). */
  task_id?: string;
  task_name?: string;
  last_used_at?: number;
  can_reopen?: boolean;
}

export interface NewAgent {
  name: string;
  command: string;
  working_folder?: string;
  project_id?: string;
  /** The own worktree choice; `base` and `branch_name` need it (0010). */
  own_worktree?: boolean;
  base?: string;
  branch_name?: string;
  /** A temporary agent needs an objective (0020). */
  temp?: boolean;
  objective?: string;
  /** Left out for no persona (0068). */
  persona?: string;
  /** The place in the tree; left out for an agent without a role (0002/FR-003). */
  role?: NewAgentRole;
}

/** The `role` object of `agent.create`: the team gives the parent (0098). */
export type NewAgentRole =
  { kind: "ceo" } | { kind: "lead" | "member"; team_id: string };

export const OBJECTIVE_MAX_CHARACTERS = 8192;
export const OBJECTIVE_HINT = `The one job of the temp. It must not be blank and has at most ${OBJECTIVE_MAX_CHARACTERS.toLocaleString("en-US")} characters, on one line.`;
export const OBJECTIVE_REQUIRED_TEXT = "A temp needs an objective";
export const OBJECTIVE_ONE_LINE_TEXT = "The objective must be one line.";
const LINE_BREAK = /[\r\n]/;
export const OBJECTIVE_TOO_LONG_TEXT = `The objective has at most ${OBJECTIVE_MAX_CHARACTERS.toLocaleString("en-US")} characters`;

/** The refusal of a temp objective, or null when it can be sent. */
export function objectiveProblem(objective: string): string | null {
  const sent = objective.trim();
  if (sent === "") return OBJECTIVE_REQUIRED_TEXT;
  if (LINE_BREAK.test(sent)) return OBJECTIVE_ONE_LINE_TEXT;
  if (objective.length > OBJECTIVE_MAX_CHARACTERS) {
    return OBJECTIVE_TOO_LONG_TEXT;
  }
  return null;
}

const SCHEDULE_CREATOR_PREFIX = "schedule:";
const SCHEDULE_ID_SHORT_LENGTH = 8;

/** The creator of a temp as text: the person, the agent's name, a schedule by its label and maker, or an id. */
export function creatorText(
  creator: string,
  agents: readonly Pick<Agent, "id" | "name">[],
  creatorLabel: string | null = null,
  creatorMaker: string | null = null,
): string {
  if (creator === "user") return "the person";
  if (creator === "office") return "the office";
  if (creator.startsWith(SCHEDULE_CREATOR_PREFIX)) {
    if (creatorLabel !== null) {
      return `${creatorLabel} (schedule, made by ${creatorMaker ?? "the person"})`;
    }
    const id = creator.slice(SCHEDULE_CREATOR_PREFIX.length);
    return `schedule ${id.slice(0, SCHEDULE_ID_SHORT_LENGTH)}`;
  }
  return agents.find((agent) => agent.id === creator)?.name ?? creator;
}

export interface NewProject {
  name: string;
  folder: string;
}

/** A status as text. A word that this app does not know is shown as sent. */
export function statusText(status: string): string {
  return STATUS_TEXT[status] ?? status.replaceAll("_", " ");
}

/** True while a session runs: starting, working, or waiting for input. */
export function isActive(status: string): boolean {
  return ACTIVE_STATUSES.includes(status);
}

/** What the app shows for an agent while its stop request is open. */
export const STOPPING_TEXT = "Stopping";

/** The status text to show: "Stopping" while a stop request is open. */
export function shownStatusText(agent: Agent, isStopping: boolean): string {
  return isStopping ? STOPPING_TEXT : statusText(agent.status);
}

const HOOK_SOURCES: readonly unknown[] = ["estimated", "exact", "late"];
export const ASKS_PERMISSION_TEXT = "asks permission";
export const COMPACTING_TEXT = "compacting";

/** The hook state from the wire; a missing or badly shaped one is null. */
export function readHook(value: unknown): AgentHook | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (!HOOK_SOURCES.includes(fields.source)) return null;
  return {
    source: fields.source as HookSource,
    reason: typeof fields.reason === "string" ? fields.reason : null,
    ask_open: fields.ask_open === true,
    compacting: fields.compacting === true,
    note: typeof fields.note === "string" ? fields.note : null,
  };
}

/** The words next to the status while a permission ask or a compaction applies; the ask wins. */
function hookNote(agent: Agent): string | null {
  const hook = readHook(agent.hook);
  if (hook?.ask_open) return ASKS_PERMISSION_TEXT;
  return hook?.compacting ? COMPACTING_TEXT : null;
}

/** The status text of a list row: the status, then the hook note when one applies. */
export function listStatusText(agent: Agent, isStopping: boolean): string {
  const status = shownStatusText(agent, isStopping);
  const note = hookNote(agent);
  return note === null ? status : `${status}, ${note}`;
}

/** The session note line of the details; null when the session has none. */
export function sessionNoteText(agent: Agent): string | null {
  return readHook(agent.hook)?.note ?? null;
}

/** The status source line of the details; null without a running session. */
export function statusSourceText(agent: Agent): string | null {
  const hook = readHook(agent.hook);
  if (hook === null) return null;
  return hook.source !== "exact" && hook.reason !== null
    ? `${hook.source} (${hook.reason})`
    : hook.source;
}

const KEEP_AWAKE_STATES: readonly unknown[] = [
  "awake",
  "starting",
  "retry_wait",
  "stopped_by_person",
  "held",
  "office_held",
  "gave_up",
  "may_still_run",
];
const KEEP_AWAKE_MAX_SHORT_RUNS = 3;
const MILLISECONDS_PER_SECOND = 1000;

const KEEP_AWAKE_FIXED_TEXT: Partial<Record<KeepAwakeStateName, string>> = {
  awake: "awake",
  starting: "starting",
  stopped_by_person: "stopped by you",
  gave_up: `stopped trying after ${KEEP_AWAKE_MAX_SHORT_RUNS} short runs`,
  may_still_run: "waiting for you: a process of the last session may still run",
};

const KEEP_AWAKE_HOLD_TEXT: Partial<Record<KeepAwakeStateName, string>> = {
  office_held: "waiting: office on hold",
  held: "waiting: on hold",
};

/** The keep-awake state from the wire; a missing, badly shaped, or unknown one is null. */
export function readKeepAwakeState(value: unknown): KeepAwakeState | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (!KEEP_AWAKE_STATES.includes(fields.state)) return null;
  return {
    state: fields.state as KeepAwakeStateName,
    short_runs: typeof fields.short_runs === "number" ? fields.short_runs : 0,
    next_start_at:
      typeof fields.next_start_at === "number" ? fields.next_start_at : null,
    hold_reason:
      typeof fields.hold_reason === "string" ? fields.hold_reason : null,
  };
}

function retryWaitText(state: KeepAwakeState, now: number): string {
  const run = `(short run ${state.short_runs} of ${KEEP_AWAKE_MAX_SHORT_RUNS})`;
  if (state.next_start_at === null) return `starting again soon ${run}`;
  const seconds = Math.max(
    0,
    Math.ceil((state.next_start_at - now) / MILLISECONDS_PER_SECOND),
  );
  return `starting again in ${seconds} ${seconds === 1 ? "second" : "seconds"} ${run}`;
}

/** The keep-awake state as text (0088, FR-005); `now` is Unix ms, for the countdown. */
export function keepAwakeText(state: KeepAwakeState, now: number): string {
  if (state.state === "retry_wait") return retryWaitText(state, now);
  const holdText = KEEP_AWAKE_HOLD_TEXT[state.state];
  if (holdText !== undefined) {
    return state.hold_reason === null
      ? holdText
      : `${holdText} (${visibleText(state.hold_reason)})`;
  }
  return KEEP_AWAKE_FIXED_TEXT[state.state] ?? state.state;
}

/** The keep-awake text of an agent; null unless it is a CEO with the switch on. */
export function agentKeepAwakeText(agent: Agent, now: number): string | null {
  const state = readKeepAwakeState(agent.keep_awake_state);
  return state === null ? null : keepAwakeText(state, now);
}
