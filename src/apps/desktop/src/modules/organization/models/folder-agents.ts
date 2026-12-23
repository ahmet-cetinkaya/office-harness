// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  type Agent,
  type ArchivedAgent,
  isActive,
  listStatusText,
  startsInProjectFolder,
} from "../../agent";

/** One agent that starts in the folder of a project, for the folder dialog (0097/FR-001). */
export interface FolderAgent {
  id: string;
  name: string;
  status: string;
  /** What the change does to it before its next start, or null. */
  note: string | null;
}

export const KEEPS_OLD_FOLDER_TEXT =
  "keeps the old folder until its next start";
export const NEXT_WAKE_TEXT =
  "the next wake, also by a directive, starts a new session";
const ARCHIVED_TEXT = "archived";

function noteOf(status: string): string | null {
  if (isActive(status)) return KEEPS_OLD_FOLDER_TEXT;
  return status === "asleep" ? NEXT_WAKE_TEXT : null;
}

/** The agents that start in the folder of the project: active ones first, then the archived ones. */
export function folderAgentsOf(
  projectId: string,
  agents: readonly Agent[],
  archivedAgents: readonly ArchivedAgent[],
  stoppingAgentIds: ReadonlySet<string>,
): FolderAgent[] {
  const startsHere = (agent: Agent) =>
    agent.project_id === projectId && startsInProjectFolder(agent);
  return [
    ...agents.filter(startsHere).map((agent) => ({
      id: agent.id,
      name: agent.name,
      status: listStatusText(agent, stoppingAgentIds.has(agent.id)),
      note: noteOf(agent.status),
    })),
    ...archivedAgents.filter(startsHere).map((agent) => ({
      id: agent.id,
      name: agent.name,
      status: ARCHIVED_TEXT,
      note: null,
    })),
  ];
}

/** The line above the list, or the one in its place for no agent. */
export function folderAgentsText(count: number): string {
  if (count === 0) return "No agent starts in this folder.";
  return count === 1
    ? "1 agent starts in this folder:"
    : `${count} agents start in this folder:`;
}
