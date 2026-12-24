// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ServerEvent } from "../../../core/api";
import type { ActionEntry } from "../../audit";
import type { ArchivedAgent } from "../models/archive";
import {
  readHook,
  readKeepAwakeState,
  type AdditionsView,
  type Agent,
  type AgentHook,
  type KeepAwakeState,
  type AgentTask,
} from "../models/agent";

export const EVENT_AGENT_STATUS = "agent.status";
export const EVENT_AGENT_CHANGED = "agent.changed";
export const EVENT_DEFINITION_CHANGED = "agent.definition.changed";
export const EVENT_AGENT_LINE = "agent.line";
export const EVENT_AGENT_TASK = "agent.task";
export const EVENT_KEEP_AWAKE_CHANGED = "keep_awake.changed";
export const EVENT_HOOK_CHANGED = "hook.changed";
export const EVENT_AGENT_DELETED = "agent.deleted";
export const EVENT_AGENT_ARCHIVED = "agent.archived";
export const EVENT_AGENT_RESTORED = "agent.restored";
export const EVENT_PROJECT_CHANGED = "project.changed";
export const EVENT_TREE_CHANGED = "hierarchy.changed";
export const EVENT_ADDITIONS_CHANGED = "agent.additions.changed";
export const EVENT_BRIEFING_CHANGED = "agent.briefing.changed";
export const EVENT_SYSTEM_PROMPT_CHANGED = "agent.system_prompt.changed";
export const EVENT_SESSION_NAMES_CHANGED = "agent.session_names.changed";
export const EVENT_ACTION_RECORDED = "action.recorded";
export const EVENT_STORAGE_ERROR = "storage.error";
/**
 * Made by the desktop core, never by the server: the webview missed events
 * and must reload. Its `client.` prefix cannot clash with a contract event.
 */
export const EVENT_CLIENT_RESYNC = "client.resync";

export function upsertAgent(agents: Agent[], agent: Agent): Agent[] {
  const exists = agents.some((known) => known.id === agent.id);
  return exists
    ? agents.map((known) => (known.id === agent.id ? agent : known))
    : [...agents, agent];
}

export function withStatus(
  agents: Agent[],
  agentId: string,
  status: string,
): Agent[] {
  return agents.map((agent) =>
    agent.id === agentId ? { ...agent, status } : agent,
  );
}

export function withLine(
  agents: Agent[],
  agentId: string,
  line: string,
): Agent[] {
  return agents.map((agent) =>
    agent.id === agentId ? { ...agent, last_line: line } : agent,
  );
}

/**
 * The record entries after which an agent's current task session, or a line
 * of its session list, may have changed (0052). No agent event carries the
 * task id and name, so the desktop reads them again. A start, a new task,
 * a continue, and a wake make a new latest run, which is where the label
 * comes from.
 */
const TASK_SESSION_ACTIONS: readonly string[] = [
  "start",
  "new_task",
  "continue",
  "wake",
  "task_session_opened",
  "task_session_reopened",
  "task_session_named",
  "task_name_in_office",
  "session_rename",
  // The person can withdraw the command that waits with a new name (0109).
  "entry_withdrawn",
];

export function changesTaskSession(action: string): boolean {
  return TASK_SESSION_ACTIONS.includes(action);
}

/**
 * Patches only the task id and name of each agent from a fresh list; the
 * status and last line stay as the events left them.
 */
export function withTaskLabels(agents: Agent[], fresh: Agent[]): Agent[] {
  const freshById = new Map(fresh.map((agent) => [agent.id, agent]));
  return agents.map((agent) => {
    const known = freshById.get(agent.id);
    if (known === undefined) return agent;
    return {
      ...agent,
      task_id: known.task_id ?? null,
      task_name: known.task_name ?? null,
    };
  });
}

/**
 * Patches only the task. `agent.changed` replaces the whole agent with a null
 * last line, so a task change never travels on it.
 */
export function withTask(
  agents: Agent[],
  agentId: string,
  task: AgentTask | null,
): Agent[] {
  return agents.map((agent) =>
    agent.id === agentId ? { ...agent, task } : agent,
  );
}

/**
 * Patches only the definition: name, command, working folder, project, and
 * worktree. `agent.changed` replaces the whole agent with a null last line, so
 * a definition change never travels on it (0037, PB-5). The keep-awake
 * switch travels with it; its state comes on `keep_awake.changed` (0088).
 */
export function withDefinition(agents: Agent[], changed: Agent): Agent[] {
  return agents.map((agent) =>
    agent.id === changed.id
      ? {
          ...agent,
          name: changed.name,
          command: changed.command,
          working_folder: changed.working_folder,
          project_id: changed.project_id,
          worktree: changed.worktree,
          keep_awake: changed.keep_awake,
          persona: changed.persona ?? null,
        }
      : agent,
  );
}

export function withHook(
  agents: Agent[],
  agentId: string,
  hook: AgentHook | null,
): Agent[] {
  return agents.map((agent) =>
    agent.id === agentId ? { ...agent, hook } : agent,
  );
}

/** Patches only the keep-awake state of one agent (0088, FR-005). */
export function withKeepAwake(
  agents: Agent[],
  agentId: string,
  keepAwakeState: KeepAwakeState | null,
): Agent[] {
  return agents.map((agent) =>
    agent.id === agentId
      ? { ...agent, keep_awake_state: keepAwakeState }
      : agent,
  );
}

export function readKeepAwakeEvent(event: ServerEvent) {
  return {
    agentId: event.agent_id as string,
    keepAwakeState: readKeepAwakeState(event.keep_awake_state),
  };
}

export function readHookEvent(event: ServerEvent) {
  return {
    agentId: event.agent_id as string,
    hook: readHook(event.hook),
  };
}

export function readTaskEvent(event: ServerEvent) {
  return {
    agentId: event.agent_id as string,
    task: (event.task ?? null) as AgentTask | null,
  };
}

export function readLineEvent(event: ServerEvent): string {
  return typeof event.line === "string" ? event.line : "";
}

export function withoutAgent<Row extends Agent>(
  agents: Row[],
  agentId: string,
): Row[] {
  return agents.filter((agent) => agent.id !== agentId);
}

export function readStatusEvent(event: ServerEvent) {
  return {
    agentId: event.agent_id as string,
    status: event.status as string,
    detail: typeof event.detail === "string" ? event.detail : null,
  };
}

export function readAgentChanged(event: ServerEvent): Agent {
  return event.agent as Agent;
}

export function readDefinitionChanged(event: ServerEvent): Agent {
  return event.agent as Agent;
}

export function readAgentDeleted(event: ServerEvent): string {
  return event.agent_id as string;
}

/** The ids that left the active list and the agents that joined the archive. */
export function readAgentArchived(event: ServerEvent) {
  return {
    agentIds: listOfEvent<string>(event.agent_ids),
    archivedAgents: listOfEvent<ArchivedAgent>(event.archived_agents),
  };
}

/** The agents that came back to the active list. */
export function readAgentRestored(event: ServerEvent): Agent[] {
  return listOfEvent<Agent>(event.agents);
}

function listOfEvent<Item>(value: unknown): Item[] {
  return Array.isArray(value) ? (value as Item[]) : [];
}

/** The archived agents with these ones added or replaced. */
export function withArchived(
  archivedAgents: ArchivedAgent[],
  added: ArchivedAgent[],
): ArchivedAgent[] {
  const addedIds = new Set(added.map((agent) => agent.id));
  return [
    ...archivedAgents.filter((agent) => !addedIds.has(agent.id)),
    ...added,
  ];
}

/** The agents without these ids. */
export function withoutAgents<Row extends Agent>(
  agents: Row[],
  agentIds: readonly string[],
): Row[] {
  return agents.filter((agent) => !agentIds.includes(agent.id));
}

export function readAdditionsChanged(event: ServerEvent) {
  return {
    agentId: event.agent_id as string,
    additions: event.additions as AdditionsView,
  };
}

/** The agent whose briefing was given or changed; the event carries no text (0068 D14). */
export function readBriefingChanged(event: ServerEvent): string {
  return event.agent_id as string;
}

/** The agent whose system prompt or Expert mode changed; the event carries no text (0079 contract). */
export function readSystemPromptChanged(event: ServerEvent): string {
  return event.agent_id as string;
}

/** The agent whose session names changed outside a rename; the event carries no name (0102). */
export function readSessionNamesChanged(event: ServerEvent): string {
  return event.agent_id as string;
}

export function readActionRecorded(event: ServerEvent): ActionEntry {
  return event.entry as ActionEntry;
}

export function readStorageError(event: ServerEvent): string {
  return typeof event.message === "string"
    ? event.message
    : "The office could not save its state.";
}

/** True for the bridge's lag text, which names the lost notifications. */
export function namesLostNotifications(message: string): boolean {
  return (
    message.includes("missed") && message.includes("notifications are missing")
  );
}
