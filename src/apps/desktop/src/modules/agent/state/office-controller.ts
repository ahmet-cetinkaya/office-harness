// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  conflictMemoryCount,
  fieldFailures,
  reasonText,
  toCoreRequestError,
  type CoreClient,
  type FieldFailure,
  type ServerEvent,
} from "../../../core/api";
import type { ActionEntry, ActionRecordSource } from "../../audit";
import {
  isActive,
  readKeepAwakeState,
  type Additions,
  type AdditionsView,
  type Agent,
  type NewAgent,
  type NewProject,
  type Project,
  type Session,
} from "../models/agent";
import type { ArchivedAgent } from "../models/archive";
import {
  BRIEFING_BAD_ANSWER_TEXT,
  type BriefingView,
} from "../models/briefing";
import type { SystemPromptView } from "../models/system-prompt";
import type { DefinitionChanges } from "../models/definition";
import type { PendingChange } from "../models/pending-change";
import {
  deleteResultText,
  KEEP_WORKTREES,
  failedOutcome,
  type DeleteOutcome,
  type DeleteResult,
  type WorktreeChoice,
  type WorktreeQuery,
  type WorktreeStatus,
} from "../models/worktree";
import { createAgentService } from "../services/agent-service";
import {
  changesTaskSession,
  EVENT_ACTION_RECORDED,
  EVENT_ADDITIONS_CHANGED,
  EVENT_AGENT_ARCHIVED,
  EVENT_AGENT_CHANGED,
  EVENT_AGENT_DELETED,
  EVENT_AGENT_LINE,
  EVENT_AGENT_RESTORED,
  EVENT_AGENT_STATUS,
  EVENT_AGENT_TASK,
  EVENT_BRIEFING_CHANGED,
  EVENT_SESSION_NAMES_CHANGED,
  EVENT_SYSTEM_PROMPT_CHANGED,
  EVENT_CLIENT_RESYNC,
  EVENT_DEFINITION_CHANGED,
  EVENT_HOOK_CHANGED,
  EVENT_KEEP_AWAKE_CHANGED,
  EVENT_PROJECT_CHANGED,
  EVENT_STORAGE_ERROR,
  EVENT_TREE_CHANGED,
  readActionRecorded,
  readAdditionsChanged,
  readAgentArchived,
  readAgentChanged,
  readAgentDeleted,
  readAgentRestored,
  readBriefingChanged,
  readSessionNamesChanged,
  readSystemPromptChanged,
  readDefinitionChanged,
  readHookEvent,
  readKeepAwakeEvent,
  readLineEvent,
  readStatusEvent,
  readTaskEvent,
  readStorageError,
  namesLostNotifications,
  upsertAgent,
  withArchived,
  withoutAgent,
  withoutAgents,
  withDefinition,
  withTaskLabels,
  withHook,
  withKeepAwake,
  withLine,
  withStatus,
  withTask,
} from "./office-events";

export interface Notice {
  lead: string;
  message: string;
  /** True for a result or a refusal that names a choice, not an error display (0072, Terms). */
  isNote?: boolean;
}

/** The Briefing section's own read: its failure never fails the details (0068/FR-005). */
export interface BriefingRead {
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  view: BriefingView | null;
}

/** The system prompt of the open agent, read while its field group shows (0079). */
export interface SystemPromptRead {
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  /** The last view that was read; a failed read keeps it. */
  view: SystemPromptView | null;
}

export interface AgentDetails {
  agentId: string;
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  additions: AdditionsView | null;
  sessions: Session[];
  actions: ActionEntry[];
  briefing: BriefingRead;
  /** Null until the field group asks for it. */
  systemPrompt: SystemPromptRead | null;
}

export interface OfficeSnapshot {
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  agents: Agent[];
  /**
   * The archived agents (0044). Only the Organization view, the agent region,
   * the board's assignee name, and the audit view read them; every other view
   * reads `agents` and so never sees an archived agent.
   */
  archivedAgents: ArchivedAgent[];
  projects: Project[];
  /** The text that came with a status, for example why an agent failed. */
  statusDetails: Record<string, string>;
  /** Agents with a stop request that the server has not answered yet. */
  stoppingAgentIds: ReadonlySet<string>;
  selectedAgentId: string | null;
  details: AgentDetails | null;
  notice: Notice | null;
  isBusy: boolean;
}

/** The text of a refused or failed request, or null when it succeeded. */
export type FailureText = string | null;

/** What a create form made, or the office's reason for refusing it. */
export type CreateOutcome =
  { kind: "created"; id: string } | { kind: "refused"; reason: string };

/** The answer to a definition save: kept, or refused with the failing fields and the reason. */
export type DefinitionOutcome =
  { saved: true } | { saved: false; problems: FieldFailure[]; message: string };

export const INITIAL_OFFICE: OfficeSnapshot = {
  phase: "loading",
  failure: null,
  agents: [],
  archivedAgents: [],
  projects: [],
  statusDetails: {},
  stoppingAgentIds: new Set(),
  selectedAgentId: null,
  details: null,
  notice: null,
  isBusy: false,
};

const BRIEFING_LOADING: BriefingRead = {
  phase: "loading",
  failure: null,
  view: null,
};

const SYSTEM_PROMPT_LOADING: SystemPromptRead = {
  phase: "loading",
  failure: null,
  view: null,
};

export const REQUEST_FAILED = "The request failed.";

/** The restore's word for a last-view agent that no longer exists (US3). */
export const LAST_AGENT_GONE_LEAD = "The last view's agent no longer exists.";
export const LAST_AGENT_GONE_MESSAGE =
  "The office opened without a selected agent.";

export function createOfficeController(
  client: CoreClient,
  onChange: (snapshot: OfficeSnapshot) => void,
  actionRecord: ActionRecordSource,
  /** Called when the bridge reports lost notifications (LOW-1). */
  onNotificationsLost: () => void = () => {},
) {
  const service = createAgentService(client);
  let snapshot: OfficeSnapshot = INITIAL_OFFICE;
  /** Ids of agents that this client deletes, so their event is no news. */
  const ownDeletes = new Set<string>();
  /** The views that follow the live action record, such as the scene's signals (0081). */
  const actionListeners = new Set<(entry: ActionEntry) => void>();

  function update(changes: Partial<OfficeSnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    onChange(snapshot);
  }

  /** Marks agents that this client deletes, so their events are no news.
   * The returned function takes the marks back when the request failed. */
  function markOwnDeletes(agentIds: readonly string[]): () => void {
    for (const agentId of agentIds) ownDeletes.add(agentId);
    return () => {
      for (const agentId of agentIds) ownDeletes.delete(agentId);
    };
  }

  function updateDetails(
    agentId: string,
    changes: Partial<AgentDetails>,
  ): void {
    if (snapshot.details?.agentId !== agentId) return;
    update({ details: { ...snapshot.details, ...changes } });
  }

  function describe(rejection: unknown): string {
    return toCoreRequestError(rejection).message || REQUEST_FAILED;
  }

  async function loadDetails(agentId: string): Promise<void> {
    try {
      const [additions, sessions, actions] = await Promise.all([
        service.getAdditions(agentId),
        service.listSessions(agentId),
        actionRecord.list(agentId),
      ]);
      updateDetails(agentId, {
        phase: "ready",
        failure: null,
        additions,
        sessions,
        actions,
      });
    } catch (rejection) {
      updateDetails(agentId, { phase: "failed", failure: describe(rejection) });
    }
  }

  // An older answer must not land after a newer one, for example when an
  // event asks for the briefing again while a read is open.
  let briefingReads = 0;

  /**
   * Reads the briefing of the agent whose details are open. A read that an
   * event asks for keeps the shown briefing until the answer comes, so the
   * section does not flicker (0068 D14).
   */
  async function loadBriefing(agentId: string): Promise<void> {
    const read = ++briefingReads;
    const isCurrent = () => read === briefingReads;
    try {
      const view = await service.briefing(agentId);
      if (!isCurrent()) return;
      updateDetails(agentId, {
        briefing:
          view === null
            ? { phase: "failed", failure: BRIEFING_BAD_ANSWER_TEXT, view: null }
            : { phase: "ready", failure: null, view },
      });
    } catch (rejection) {
      if (!isCurrent()) return;
      updateDetails(agentId, {
        briefing: { phase: "failed", failure: describe(rejection), view: null },
      });
    }
  }

  let systemPromptReads = 0;

  function showSystemPrompt(agentId: string, view: SystemPromptView): void {
    updateDetails(agentId, {
      systemPrompt: { phase: "ready", failure: null, view },
    });
  }

  /** Reads the system prompt; an older answer never lands after a newer one, or after a save. */
  async function loadSystemPrompt(agentId: string): Promise<void> {
    const read = ++systemPromptReads;
    try {
      const view = await service.systemPrompt(agentId);
      if (read === systemPromptReads) showSystemPrompt(agentId, view);
    } catch (rejection) {
      if (read !== systemPromptReads) return;
      updateDetails(agentId, {
        systemPrompt: {
          phase: "failed",
          failure: describe(rejection),
          view: snapshot.details?.systemPrompt?.view ?? null,
        },
      });
    }
  }

  /** Reads the system prompt again while its field group shows it. */
  function refreshSystemPrompt(agentId: string): void {
    const { details } = snapshot;
    if (details?.agentId !== agentId || details.systemPrompt === null) return;
    void loadSystemPrompt(agentId);
  }

  /** Sends a change of the system prompt and shows the kept state. */
  function changeSystemPrompt(
    agentId: string,
    send: () => Promise<SystemPromptView>,
  ): Promise<FailureText> {
    return submit(async () => {
      const view = await send();
      // The person may have opened another agent, whose read must go on.
      if (snapshot.details?.agentId !== agentId) return;
      systemPromptReads += 1;
      showSystemPrompt(agentId, view);
    });
  }

  function showDetails(agentId: string): void {
    update({
      selectedAgentId: agentId,
      details: {
        agentId,
        phase: "loading",
        failure: null,
        additions: null,
        sessions: [],
        actions: [],
        briefing: BRIEFING_LOADING,
        systemPrompt: null,
      },
    });
    void loadDetails(agentId);
    void loadBriefing(agentId);
  }

  /** The notice of a failed read that `load` makes again. */
  let readFailure: Notice | null = null;

  /** Shows why a read in the background failed, until the next `load` succeeds. */
  function showReadFailure(lead: string, rejection: unknown): void {
    readFailure = { lead, message: describe(rejection) };
    update({ notice: readFailure });
  }

  async function refreshSessions(agentId: string): Promise<void> {
    try {
      updateDetails(agentId, { sessions: await service.listSessions(agentId) });
    } catch (rejection) {
      showReadFailure("The session list did not load.", rejection);
    }
  }

  // One read of the task labels at a time: the entries of one action come in
  // a row, and an older answer must not land after a newer one. Entries that
  // arrive during a read are served by one more read.
  const agentsToRefresh = new Set<string>();
  let isRefreshingTaskSessions = false;

  /**
   * Reads the task id and name of every agent again, and the session list of
   * the agent the entry is about when its details are open (0052/FR-009).
   */
  async function refreshTaskSessions(agentId: string): Promise<void> {
    agentsToRefresh.add(agentId);
    if (isRefreshingTaskSessions) return;
    isRefreshingTaskSessions = true;
    try {
      while (agentsToRefresh.size > 0) {
        const agentIds = [...agentsToRefresh];
        agentsToRefresh.clear();
        await refreshTaskLabels();
        const selected = snapshot.selectedAgentId;
        if (selected !== null && agentIds.includes(selected))
          await refreshSessions(selected);
      }
    } finally {
      isRefreshingTaskSessions = false;
    }
  }

  async function refreshTaskLabels(): Promise<void> {
    try {
      const fresh = await service.listAgents();
      update({ agents: withTaskLabels(snapshot.agents, fresh) });
    } catch (rejection) {
      showReadFailure("The task of an agent did not load.", rejection);
    }
  }

  /**
   * Reads the project list again: another client created or deleted a
   * project, and only the server knows the current list.
   */
  async function refreshProjects(): Promise<void> {
    try {
      update({ projects: await service.listProjects() });
    } catch (rejection) {
      showReadFailure("The project list did not load.", rejection);
    }
  }

  /** Runs one request for the user. A failure shows as the notice. */
  async function perform(
    lead: string,
    work: () => Promise<void>,
  ): Promise<void> {
    update({ isBusy: true, notice: null });
    try {
      await work();
    } catch (rejection) {
      update({ notice: { lead, message: describe(rejection) } });
    } finally {
      update({ isBusy: false });
    }
  }

  /** The reason a name field shows: the rule the name broke (0040/FR-005). */
  function showProject(changed: Project): void {
    update({
      projects: snapshot.projects.map((project) =>
        project.id === changed.id ? changed : project,
      ),
    });
  }

  function describeName(rejection: unknown): string {
    return reasonText(toCoreRequestError(rejection)) || REQUEST_FAILED;
  }

  /** Runs one request for a form, which shows the failure itself. */
  async function submit(
    work: () => Promise<void>,
    explain: (rejection: unknown) => string = describe,
  ): Promise<FailureText> {
    update({ isBusy: true, notice: null });
    try {
      await work();
      return null;
    } catch (rejection) {
      return explain(rejection);
    } finally {
      update({ isBusy: false });
    }
  }

  function handleStatus(event: ServerEvent): void {
    const { agentId, status, detail } = readStatusEvent(event);
    const before = snapshot.agents.find((agent) => agent.id === agentId);
    const statusDetails = { ...snapshot.statusDetails };
    if (detail === null) delete statusDetails[agentId];
    else statusDetails[agentId] = detail;
    update({
      agents: withStatus(snapshot.agents, agentId, status),
      statusDetails,
    });
    const sessionChanged =
      before !== undefined && isActive(before.status) !== isActive(status);
    if (sessionChanged && snapshot.selectedAgentId === agentId) {
      void refreshSessions(agentId);
    }
  }

  function handleDeleted(event: ServerEvent): void {
    const agentId = readAgentDeleted(event);
    const wasSelected = snapshot.selectedAgentId === agentId;
    const wasOwn = ownDeletes.delete(agentId);
    update({
      agents: withoutAgent(snapshot.agents, agentId),
      archivedAgents: withoutAgent(snapshot.archivedAgents, agentId),
      ...(wasSelected ? { selectedAgentId: null, details: null } : {}),
      ...(wasSelected && !wasOwn
        ? {
            notice: {
              lead: "The agent was deleted.",
              message: "Another client removed the agent you had open.",
            },
          }
        : {}),
    });
  }

  /** An archive moves agents from the active list to the archived list in one update. */
  function handleArchived(event: ServerEvent): void {
    const { agentIds, archivedAgents } = readAgentArchived(event);
    update({
      agents: withoutAgents(snapshot.agents, agentIds),
      archivedAgents: withArchived(snapshot.archivedAgents, archivedAgents),
    });
  }

  /** A restore moves agents from the archived list to the active list in one update. */
  function handleRestored(event: ServerEvent): void {
    const restored = readAgentRestored(event);
    const restoredIds = restored.map((agent) => agent.id);
    update({
      agents: restored.reduce(upsertAgent, snapshot.agents),
      archivedAgents: withoutAgents(snapshot.archivedAgents, restoredIds),
    });
  }

  /**
   * A failed save shows as a notice (LOW-1). The notification bridge's lag
   * text means FR-006 rows never reached the user, so it leads with that and
   * asks for a list read again; every other storage failure keeps its lead.
   */
  function handleStorageError(event: ServerEvent): void {
    const message = readStorageError(event);
    const lost = namesLostNotifications(message);
    update({
      notice: {
        lead: lost ? "The office fell behind." : "The office cannot save.",
        message,
      },
    });
    if (lost) onNotificationsLost();
  }

  /**
   * The server tells the briefing section only about a running agent that was
   * given a briefing. The text of any other agent changes too with what it
   * names: its persona, its project, its team, and the agents around it. So
   * each change of these reads the open section again (0068/FR-005).
   */
  function refreshBriefing(): void {
    const agentId = snapshot.details?.agentId;
    if (agentId !== undefined) void loadBriefing(agentId);
  }

  /** A new place can give the agent another role, with its default text. */
  function handleTreeChanged(): void {
    refreshBriefing();
    const agentId = snapshot.details?.agentId;
    if (agentId !== undefined) refreshSystemPrompt(agentId);
  }

  function handleDefinitionChanged(event: ServerEvent): void {
    const changed = readDefinitionChanged(event);
    update({ agents: withDefinition(snapshot.agents, changed) });
    refreshBriefing();
  }

  function handleEvent(event: ServerEvent): void {
    switch (event.type) {
      case EVENT_AGENT_STATUS:
        return handleStatus(event);
      case EVENT_AGENT_CHANGED:
        return update({
          agents: upsertAgent(snapshot.agents, readAgentChanged(event)),
        });
      case EVENT_DEFINITION_CHANGED:
        return handleDefinitionChanged(event);
      case EVENT_AGENT_LINE: {
        const agentId = event.agent_id as string;
        return update({
          agents: withLine(snapshot.agents, agentId, readLineEvent(event)),
        });
      }
      case EVENT_AGENT_TASK: {
        const { agentId, task } = readTaskEvent(event);
        return update({ agents: withTask(snapshot.agents, agentId, task) });
      }
      case EVENT_KEEP_AWAKE_CHANGED: {
        const { agentId, keepAwakeState } = readKeepAwakeEvent(event);
        return update({
          agents: withKeepAwake(snapshot.agents, agentId, keepAwakeState),
        });
      }
      case EVENT_HOOK_CHANGED: {
        const { agentId, hook } = readHookEvent(event);
        return update({ agents: withHook(snapshot.agents, agentId, hook) });
      }
      case EVENT_AGENT_DELETED:
        return handleDeleted(event);
      case EVENT_AGENT_ARCHIVED:
        return handleArchived(event);
      case EVENT_AGENT_RESTORED:
        return handleRestored(event);
      case EVENT_ADDITIONS_CHANGED: {
        const { agentId, additions } = readAdditionsChanged(event);
        return updateDetails(agentId, { additions });
      }
      case EVENT_ACTION_RECORDED: {
        const entry = readActionRecorded(event);
        for (const listener of actionListeners) listener(entry);
        if (entry.agent_id !== null && changesTaskSession(entry.action))
          void refreshTaskSessions(entry.agent_id);
        const details = snapshot.details;
        if (details?.agentId !== entry.agent_id) return;
        return updateDetails(entry.agent_id, {
          actions: actionRecord.merge(details.actions, entry),
        });
      }
      case EVENT_BRIEFING_CHANGED: {
        const agentId = readBriefingChanged(event);
        if (snapshot.details?.agentId === agentId) void loadBriefing(agentId);
        // A new default text shows in the briefing only (0079 contract).
        refreshSystemPrompt(agentId);
        return;
      }
      case EVENT_SYSTEM_PROMPT_CHANGED: {
        const agentId = readSystemPromptChanged(event);
        // An agent that never ran sends no briefing event of its own.
        if (snapshot.details?.agentId === agentId) void loadBriefing(agentId);
        refreshSystemPrompt(agentId);
        return;
      }
      case EVENT_SESSION_NAMES_CHANGED: {
        const agentId = readSessionNamesChanged(event);
        if (snapshot.details?.agentId === agentId) {
          void refreshSessions(agentId);
        }
        return;
      }
      case EVENT_PROJECT_CHANGED:
        refreshBriefing();
        return void refreshProjects();
      case EVENT_TREE_CHANGED:
        return handleTreeChanged();
      case EVENT_CLIENT_RESYNC:
        return void load();
      case EVENT_STORAGE_ERROR:
        return handleStorageError(event);
    }
  }

  async function load(): Promise<void> {
    try {
      const [agentsRaw, archivedAgents, projects] = await Promise.all([
        service.listAgents(),
        service.listArchivedAgents(),
        service.listProjects(),
      ]);
      const archivedIds = new Set(archivedAgents.map((agent) => agent.id));
      const agents = agentsRaw.filter((agent) => !archivedIds.has(agent.id));
      update({
        phase: "ready",
        failure: null,
        agents,
        archivedAgents,
        projects,
        notice: snapshot.notice === readFailure ? null : snapshot.notice,
      });
      const selected = snapshot.selectedAgentId;
      if (selected === null) return;
      const isKnown = [...agents, ...archivedAgents].some(
        (agent) => agent.id === selected,
      );
      if (isKnown) {
        void loadBriefing(selected);
        refreshSystemPrompt(selected);
        await loadDetails(selected);
      } else update({ selectedAgentId: null, details: null });
    } catch (rejection) {
      update({ phase: "failed", failure: describe(rejection) });
    }
  }

  return {
    /** Listens for the server's events. Call it once. */
    async watch(): Promise<void> {
      try {
        await client.watchEvents(handleEvent);
      } catch (rejection) {
        update({
          notice: {
            lead: "Live updates are off.",
            message: describe(rejection),
          },
        });
      }
    },

    /** Loads the office. Call it each time the connection becomes ready. */
    load,

    /**
     * Calls back with each action record entry as the office records it,
     * never with an entry recorded before the call. Returns the function
     * that stops the calls.
     */
    watchActions(listener: (entry: ActionEntry) => void): () => void {
      actionListeners.add(listener);
      return () => {
        actionListeners.delete(listener);
      };
    },

    select(agentId: string): void {
      if (snapshot.selectedAgentId === agentId) return;
      showDetails(agentId);
    },

    /** Reads the briefing again, after the section's own failure (0068/FR-005). */
    retryBriefing(): void {
      const agentId = snapshot.selectedAgentId;
      if (agentId === null) return;
      updateDetails(agentId, { briefing: BRIEFING_LOADING });
      void loadBriefing(agentId);
    },

    /** Shows one note in the panel, as the failures do; a note has no Report button. */
    showNotice(lead: string, message: string): void {
      update({ notice: { lead, message, isNote: true } });
    },

    retryDetails(): void {
      const agentId = snapshot.selectedAgentId;
      if (agentId === null) return;
      updateDetails(agentId, { phase: "loading", failure: null });
      void loadDetails(agentId);
    },

    createAgent: async (input: NewAgent): Promise<CreateOutcome> => {
      let createdId = "";
      const reason = await submit(async () => {
        const agent = await service.createAgent(input);
        createdId = agent.id;
        update({ agents: upsertAgent(snapshot.agents, agent) });
        showDetails(agent.id);
      });
      return reason === null
        ? { kind: "created", id: createdId }
        : { kind: "refused", reason };
    },

    createProject: (input: NewProject): Promise<FailureText> =>
      submit(async () => {
        const project = await service.createProject(input);
        // The project.changed event can reload the list before this answer
        // arrives, and then the list holds the project already.
        const isListed = snapshot.projects.some(
          (known) => known.id === project.id,
        );
        if (!isListed) update({ projects: [...snapshot.projects, project] });
      }),

    /** Renames a project from its inline field (0040/FR-005). */
    renameProject: (
      projectId: string,
      name: string,
      expectedName: string,
    ): Promise<FailureText> =>
      submit(async () => {
        showProject(await service.renameProject(projectId, name, expectedName));
      }, describeName),

    /** Gives a project another folder; the dialog shows the failure itself (0097/FR-001). */
    setProjectFolder: (
      projectId: string,
      folder: string,
      expectedFolder: string,
    ): Promise<FailureText> =>
      submit(async () => {
        showProject(
          await service.setProjectFolder(projectId, folder, expectedFolder),
        );
      }, describeName),

    /** True only when the server looked and found no such folder (0097/FR-003). */
    isProjectFolderMissing: async (projectId: string): Promise<boolean> => {
      try {
        return (await service.projectFolderExists(projectId)) === false;
      } catch {
        return false;
      }
    },

    /** Renames an agent from its inline field (0040/FR-005). */
    renameAgent: (
      agentId: string,
      name: string,
      expectedName: string,
    ): Promise<FailureText> =>
      submit(async () => {
        const renamed = await service.renameAgent(agentId, name, expectedName);
        update({ agents: withDefinition(snapshot.agents, renamed) });
      }, describeName),

    /** Turns the keep-awake switch of a CEO on or off; a form shows the failure itself (0088, FR-001). */
    setKeepAwake: (agentId: string, on: boolean): Promise<FailureText> =>
      submit(async () => {
        const saved = await service.setKeepAwake(agentId, on);
        update({
          agents: withKeepAwake(
            withDefinition(snapshot.agents, saved),
            agentId,
            readKeepAwakeState(saved.keep_awake_state),
          ),
        });
      }),

    /** Deletes a project after its question. "recounted" when the number of
     * its memory entries is not the one that the question named
     * (0100/FR-007); every other refusal shows as a notice. */
    deleteProject: async (
      projectId: string,
      memoryEntryCount: number,
    ): Promise<"answered" | "recounted"> => {
      let isRecounted = false;
      await perform("The project was not deleted.", async () => {
        try {
          await service.deleteProject(projectId, memoryEntryCount);
        } catch (rejection) {
          isRecounted =
            conflictMemoryCount(toCoreRequestError(rejection)) !== undefined;
          if (isRecounted) return;
          throw rejection;
        }
        update({
          projects: snapshot.projects.filter(
            (project) => project.id !== projectId,
          ),
        });
      });
      return isRecounted ? "recounted" : "answered";
    },

    startAgent: (agentId: string): Promise<void> =>
      perform("The agent did not start.", async () => {
        await service.startAgent(agentId);
        await refreshSessions(agentId);
      }),

    stopAgent: async (agentId: string): Promise<void> => {
      if (snapshot.stoppingAgentIds.has(agentId)) return;
      update({
        stoppingAgentIds: new Set(snapshot.stoppingAgentIds).add(agentId),
      });
      await perform("The agent did not stop.", () =>
        service.stopAgent(agentId),
      );
      const stillStopping = new Set(snapshot.stoppingAgentIds);
      stillStopping.delete(agentId);
      update({ stoppingAgentIds: stillStopping });
    },

    startNewTask: (agentId: string): Promise<void> =>
      perform("The new task did not start.", async () => {
        await service.startNewTask(agentId);
        await refreshSessions(agentId);
      }),

    continueSession: (agentId: string, sessionId: string): Promise<void> =>
      perform("The session was not continued.", async () => {
        await service.continueSession(sessionId);
        await refreshSessions(agentId);
      }),

    /**
     * Renames the current session (0102). The answer waits until the CLI
     * shows the name, so only its own field is busy, not the whole window.
     */
    renameSession: async (
      agentId: string,
      name: string | null,
    ): Promise<FailureText> => {
      try {
        await service.renameSession(agentId, name);
      } catch (rejection) {
        return describe(rejection);
      }
      await refreshSessions(agentId);
      return null;
    },

    /** Deletes one agent. A failure shows as the notice; a worktree that
     * changed after the question comes back as "changed" so the view asks
     * again (0010, FR-006). */
    deleteAgent: async (
      agentId: string,
      choice?: WorktreeChoice,
    ): Promise<DeleteOutcome> => {
      let outcome: DeleteOutcome = { kind: "refused", message: "" };
      await perform("The agent was not deleted.", async () => {
        const unmarkOwnDelete = markOwnDeletes([agentId]);
        let result: DeleteResult;
        try {
          result = await service.deleteAgent(agentId, choice);
        } catch (rejection) {
          unmarkOwnDelete();
          const failed = failedOutcome(rejection, choice ?? KEEP_WORKTREES);
          outcome = failed;
          if (failed.kind === "refused") throw rejection;
          update({
            notice: {
              lead: "The agent was not deleted.",
              message: failed.message,
            },
          });
          return;
        }
        handleDeleted({ type: EVENT_AGENT_DELETED, agent_id: agentId });
        outcome = { kind: "deleted", result };
        const text = deleteResultText(result);
        if (text !== null)
          update({ notice: { lead: "The agent was deleted.", message: text } });
      });
      return outcome;
    },

    markOwnDeletes,

    /** The worktree request of a form (0010, FR-001). It rejects, and the
     * form hides the choice. */
    worktreeInfo: (query: WorktreeQuery) => service.worktreeInfo(query),

    /** The worktrees among these agents, or null after a notice when the
     * read failed. */
    worktreeStatus: async (
      agentIds: string[],
    ): Promise<WorktreeStatus[] | null> => {
      try {
        return await service.worktreeStatus(agentIds);
      } catch (rejection) {
        update({
          notice: {
            lead: "The worktrees could not be read.",
            message: describe(rejection),
          },
        });
        return null;
      }
    },

    saveAdditions: (
      agentId: string,
      additions: Additions,
    ): Promise<FailureText> =>
      submit(async () => {
        const saved = await service.setAdditions(agentId, additions);
        updateDetails(agentId, { additions: saved });
      }),

    /** Saves the changed fields of the definition. A refusal comes back with its failing fields (0037, FR-004). */
    saveDefinition: async (
      agentId: string,
      changes: DefinitionChanges,
    ): Promise<DefinitionOutcome> => {
      update({ isBusy: true, notice: null });
      try {
        const saved = await service.updateDefinition(agentId, changes);
        update({ agents: withDefinition(snapshot.agents, saved) });
        return { saved: true };
      } catch (rejection) {
        const error = toCoreRequestError(rejection);
        return {
          saved: false,
          problems: fieldFailures(error),
          message: error.message || REQUEST_FAILED,
        };
      } finally {
        update({ isBusy: false });
      }
    },

    /** Sets the persona; blank text clears it. A refusal names the rule and the old persona stays (0068/FR-006). */
    savePersona: (agentId: string, persona: string): Promise<FailureText> =>
      submit(async () => {
        const saved = await service.setPersona(agentId, persona);
        update({ agents: withDefinition(snapshot.agents, saved) });
      }),

    /** Reads the system prompt for its field group; also the retry after a failed read. */
    loadSystemPrompt(agentId: string): void {
      updateDetails(agentId, { systemPrompt: SYSTEM_PROMPT_LOADING });
      void loadSystemPrompt(agentId);
    },

    /** Saves a custom text; a refusal names the rule and the earlier text stays (0079/FR-006). */
    saveSystemPrompt: (agentId: string, text: string): Promise<FailureText> =>
      changeSystemPrompt(agentId, () => service.setSystemPrompt(agentId, text)),

    restoreSystemPrompt: (agentId: string): Promise<FailureText> =>
      changeSystemPrompt(agentId, () => service.restoreSystemPrompt(agentId)),

    setExpertMode: (agentId: string, isOn: boolean): Promise<FailureText> =>
      changeSystemPrompt(agentId, () => service.setExpertMode(agentId, isOn)),

    /** The pending own change of an agent; null when the read failed. */
    readPendingChange: async (
      agentId: string,
    ): Promise<PendingChange | null> => {
      try {
        return await service.pendingChange(agentId);
      } catch {
        return null;
      }
    },

    /** Cancels the pending own change; resolves to the refusal text, or null. */
    cancelPendingChange: (agentId: string): Promise<FailureText> =>
      submit(() => service.cancelPendingChange(agentId)),

    /** Sets the task text; blank text clears it (FR-003). */
    saveTask: (agentId: string, text: string): Promise<FailureText> =>
      submit(async () => {
        const saved = await service.setTask(agentId, text);
        update({
          agents: withTask(snapshot.agents, agentId, saved.task ?? null),
        });
      }),
  };
}

export type OfficeController = ReturnType<typeof createOfficeController>;
