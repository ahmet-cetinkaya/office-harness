// SPDX-License-Identifier: AGPL-3.0-or-later

import { locksDefinition, type Agent } from "./agent";

/** The wire names of the fields that `agent.update` changes (0037). */
export type DefinitionField =
  "name" | "command" | "working_folder" | "project_id";

/** What `agent.update` sends: only the fields that changed (FR-009). */
export interface DefinitionChanges {
  name?: string;
  command?: string;
  /** An empty text means "use the project". */
  working_folder?: string;
  /** Null clears the project. */
  project_id?: string | null;
}

/** The values of the form. An empty folder or project means "none". */
export interface DefinitionDraft {
  name: string;
  command: string;
  workingFolder: string;
  projectId: string;
}

export const STATUS_LOCK_TEXT =
  "Stop the agent to change its command, folder, or project.";

export const WORKTREE_LOCK_TEXT =
  "Locked because this agent has its own worktree.";

export function draftOf(agent: Agent): DefinitionDraft {
  return {
    name: agent.name,
    command: agent.command,
    workingFolder: agent.working_folder ?? "",
    projectId: agent.project_id ?? "",
  };
}

export function sameDraft(
  first: DefinitionDraft,
  second: DefinitionDraft,
): boolean {
  return (
    first.name === second.name &&
    first.command === second.command &&
    first.workingFolder === second.workingFolder &&
    first.projectId === second.projectId
  );
}

const DRAFT_KEYS = ["name", "command", "workingFolder", "projectId"] as const;

/**
 * The draft after the agent's saved values moved from `baseline` to `saved`:
 * a field that the person did not touch takes the new value, an edited field
 * keeps the edit. `isContested` is true when an edited field also moved to a
 * value other than the edit, which is a change that the person has not seen.
 */
export function mergeDraft(
  draft: DefinitionDraft,
  baseline: DefinitionDraft,
  saved: DefinitionDraft,
): { draft: DefinitionDraft; isContested: boolean } {
  const merged = { ...draft };
  let isContested = false;
  for (const key of DRAFT_KEYS) {
    if (saved[key] === baseline[key]) continue;
    if (draft[key] === baseline[key]) merged[key] = saved[key];
    else if (draft[key] !== saved[key]) isContested = true;
  }
  return { draft: merged, isContested };
}

/** The fields whose draft value differs from the saved one, as the request sends them. */
export function definitionChanges(
  agent: Agent,
  draft: DefinitionDraft,
): DefinitionChanges {
  const saved = draftOf(agent);
  const changes: DefinitionChanges = {};
  if (draft.name !== saved.name) changes.name = draft.name;
  if (draft.command !== saved.command) changes.command = draft.command;
  if (draft.workingFolder !== saved.workingFolder) {
    changes.working_folder = draft.workingFolder;
  }
  if (draft.projectId !== saved.projectId) {
    changes.project_id = draft.projectId === "" ? null : draft.projectId;
  }
  return changes;
}

/** The reason a field cannot change now, or null when it can (FR-003, FR-006). */
export function lockReason(
  agent: Agent,
  field: DefinitionField,
): string | null {
  if (field === "name") return null;
  if (locksDefinition(agent.status)) {
    return STATUS_LOCK_TEXT;
  }
  const isFolderOrProject = field !== "command";
  return isFolderOrProject && agent.worktree ? WORKTREE_LOCK_TEXT : null;
}

/** The changes that can be sent now: a locked field is left out, so a save of the name alone is kept. */
export function editableChanges(
  agent: Agent,
  draft: DefinitionDraft,
): DefinitionChanges {
  const changes = definitionChanges(agent, draft);
  const editable: DefinitionChanges = {};
  for (const field of Object.keys(changes) as DefinitionField[]) {
    if (lockReason(agent, field) === null) {
      Object.assign(editable, { [field]: changes[field] });
    }
  }
  return editable;
}
