// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import type {
  Additions,
  AdditionsView,
  Agent,
  NewAgent,
  NewProject,
  Project,
  Session,
} from "../models/agent";
import { readModelListAnswer, type ModelListQuery } from "../models/model-list";
import {
  readArchivedAgents,
  readArchiveResult,
  readRestoreResult,
  type ArchiveExpectation,
} from "../models/archive";
import { readBriefing } from "../models/briefing";
import type { DefinitionChanges } from "../models/definition";
import { readPendingChange } from "../models/pending-change";
import type { SystemPromptView } from "../models/system-prompt";
import {
  readDeleteResult,
  type DeleteResult,
  type WorktreeChoice,
  type WorktreeInfo,
  type WorktreeQuery,
  type WorktreeStatus,
} from "../models/worktree";

function asList<Item>(result: unknown): Item[] {
  return Array.isArray(result) ? (result as Item[]) : [];
}

/** The typed face of the `agent.*`, `project.*`, and `session.*` requests. */
export function createAgentService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);

  return {
    listAgents: async () => asList<Agent>(await send("agent.list")),
    /** The archived agents, each with `archive.last_place` (0044). */
    listArchivedAgents: async () =>
      readArchivedAgents(await send("agent.list_archived")),
    /** Asks a program for its models, or for the list the office has (0103). */
    listModels: async ({ preset, agentId, isRefresh }: ModelListQuery) =>
      readModelListAnswer(
        await send("agent.model_list", {
          preset,
          ...(agentId === undefined ? {} : { agent_id: agentId }),
          ...(isRefresh ? { refresh: true } : {}),
        }),
      ),
    listProjects: async () => asList<Project>(await send("project.list")),
    createAgent: async (agent: NewAgent) =>
      (await send("agent.create", { ...agent })) as Agent,
    createProject: async (project: NewProject) =>
      (await send("project.create", { ...project })) as Project,
    /** Deletes a project; the number of its memory entries is the one that
     * the question named (0100/FR-007). */
    deleteProject: async (projectId: string, memoryEntryCount: number) => {
      await send("project.delete", {
        project_id: projectId,
        expected_memory_entries: memoryEntryCount,
      });
    },
    renameProject: async (
      projectId: string,
      name: string,
      expectedName: string,
    ) =>
      (await send("project.rename", {
        project_id: projectId,
        name,
        expected_name: expectedName,
      })) as Project,
    setProjectFolder: async (
      projectId: string,
      folder: string,
      expectedFolder: string,
    ) =>
      (await send("project.set_folder", {
        project_id: projectId,
        folder,
        expected_folder: expectedFolder,
      })) as Project,
    /** Whether the folder exists on this machine; null when nobody looked (0097). */
    projectFolderExists: async (projectId: string) => {
      const state = (await send("project.folder_state", {
        project_id: projectId,
      })) as { exists?: unknown } | null;
      return typeof state?.exists === "boolean" ? state.exists : null;
    },
    startAgent: async (agentId: string) => {
      await send("agent.start", { agent_id: agentId });
    },
    stopAgent: async (agentId: string) => {
      await send("agent.stop", { agent_id: agentId });
    },
    startNewTask: async (agentId: string) => {
      await send("agent.new_task", { agent_id: agentId });
    },
    /** Archives an agent with the agents of the set its question named; a
     * stale set answers `conflict` and a failed stop `refused` (0044). */
    archiveAgent: async (agentId: string, expected: ArchiveExpectation) =>
      readArchiveResult(
        await send("agent.archive", {
          agent_id: agentId,
          expected_agent_ids: expected.agentIds,
          expected_temp_ids: expected.tempIds,
          expected_team_ids: expected.teamIds,
        }),
      ),
    /** Restores an archived agent; `expectedTeamId` is null when no team
     * comes back with it (0044). */
    restoreAgent: async (
      agentId: string,
      expectedAgentIds: string[],
      expectedTeamId: string | null,
    ) =>
      readRestoreResult(
        await send("agent.restore", {
          agent_id: agentId,
          expected_agent_ids: expectedAgentIds,
          expected_team_id: expectedTeamId,
        }),
      ),
    /** Deletes an agent. The server accepts it only for an archived agent
     * or a temp (`refused` `not_archived`): this is the permanent delete
     * of 0044, with the questions of today. */
    deleteAgent: async (
      agentId: string,
      choice?: WorktreeChoice,
    ): Promise<DeleteResult> =>
      readDeleteResult(
        await send("agent.delete", { agent_id: agentId, ...choice }),
      ),
    worktreeInfo: async (query: WorktreeQuery) =>
      (await send("agent.worktree_info", { ...query })) as WorktreeInfo,
    worktreeStatus: async (agentIds: string[]) =>
      asList<WorktreeStatus>(
        await send("agent.worktree_status", { agent_ids: agentIds }),
      ),
    getAdditions: async (agentId: string) =>
      (await send("agent.additions.get", {
        agent_id: agentId,
      })) as AdditionsView,
    setAdditions: async (agentId: string, additions: Additions) =>
      (await send("agent.additions.set", {
        agent_id: agentId,
        additions,
      })) as AdditionsView,
    setTask: async (agentId: string, text: string) =>
      (await send("agent.task.set", { agent_id: agentId, text })) as Agent,
    updateDefinition: async (agentId: string, changes: DefinitionChanges) =>
      (await send("agent.update", { agent_id: agentId, ...changes })) as Agent,
    /** The keep-awake switch of a CEO (0088, FR-001). */
    setKeepAwake: async (agentId: string, on: boolean) =>
      (await send("agent.keep_awake.set", { agent_id: agentId, on })) as Agent,
    /** Sets the persona; blank text clears it (0068 D6). The answer is the agent. */
    setPersona: async (agentId: string, persona: string) =>
      (await send("agent.persona.set", {
        agent_id: agentId,
        persona,
      })) as Agent,
    /** The Briefing section of an agent; null for an answer of another shape (0068 D14). */
    briefing: async (agentId: string) =>
      readBriefing(await send("agent.briefing.get", { agent_id: agentId })),
    /** The system prompt of an agent; each of the four requests answers with it (0079 contract). */
    systemPrompt: async (agentId: string) =>
      (await send("agent.system_prompt.get", {
        agent_id: agentId,
      })) as SystemPromptView,
    setSystemPrompt: async (agentId: string, text: string) =>
      (await send("agent.system_prompt.set", {
        agent_id: agentId,
        text,
      })) as SystemPromptView,
    restoreSystemPrompt: async (agentId: string) =>
      (await send("agent.system_prompt.restore", {
        agent_id: agentId,
      })) as SystemPromptView,
    setExpertMode: async (agentId: string, isOn: boolean) =>
      (await send("agent.expert_mode.set", {
        agent_id: agentId,
        is_on: isOn,
      })) as SystemPromptView,
    /** The own change that waits for the agent to stop (0074). */
    pendingChange: async (agentId: string) =>
      readPendingChange(
        await send("agent.pending_change", { agent_id: agentId }),
      ),
    cancelPendingChange: async (agentId: string) => {
      await send("agent.cancel_pending_change", { agent_id: agentId });
    },
    /** Renames an agent only while it still has `expectedName` (0040/FR-005). */
    renameAgent: async (agentId: string, name: string, expectedName: string) =>
      (await send("agent.update", {
        agent_id: agentId,
        name,
        expected_name: expectedName,
      })) as Agent,
    listSessions: async (agentId: string) =>
      asList<Session>(await send("session.list", { agent_id: agentId })),
    /** Names the current session; null clears the name of the person (0102). */
    renameSession: async (agentId: string, name: string | null) => {
      await send("session.rename", { agent_id: agentId, name });
    },
    continueSession: async (sessionId: string) => {
      await send("session.continue", { session_id: sessionId });
    },
  };
}

export type AgentService = ReturnType<typeof createAgentService>;
