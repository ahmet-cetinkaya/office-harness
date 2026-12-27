// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  conflictMemoryCount,
  reasonText,
  toCoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import { capitalizeFirst } from "../../../shared/utils";
import {
  archiveFailure,
  createAgentService,
  KEEP_WORKTREES,
  failedOutcome,
  restoreFailure,
  type ArchiveExpectation,
  type ArchiveOutcome,
  type CreateOutcome,
  type DeleteOutcome,
  type RestoreOutcome,
  type WorktreeChoice,
  type WorktreeStatus,
} from "../../agent";
import {
  createDeleteQuestion,
  type DeleteQuestionController,
  type DeleteTarget,
} from "../../memory";
import { EMPTY_TREE, type HierarchyTree } from "../models/hierarchy";
import { placeOf, type CreatePlace } from "../models/placement";
import type { PlaceChangeResult } from "../models/place-change";
import {
  createHierarchyService,
  type AgentMove,
  type LeadChange,
  type NewTeam,
  type TeamMove,
} from "../services/hierarchy-service";

export interface HierarchySnapshot {
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  tree: HierarchyTree;
}

export const INITIAL_HIERARCHY: HierarchySnapshot = {
  phase: "loading",
  failure: null,
  tree: EMPTY_TREE,
};

const REQUEST_FAILED = "The request failed.";

/** The server's tree event: any change to the tree shape or a role (D6). */
const EVENT_TREE_CHANGED = "hierarchy.changed";

/** A form's refusal, or null when the request went through. */
export type FailureText = string | null;

/** A change of place that was done, with its holds, or the office's reason
 * for refusing it (0040/FR-006). */
export type PlaceChangeOutcome =
  | { kind: "done"; result: PlaceChangeResult }
  | { kind: "refused"; reason: string };

/** What a team delete came to; "recounted" when the number of its memory
 * entries is not the one that the question named (0100/FR-007). */
export type TeamDeleteOutcome = PlaceChangeOutcome | { kind: "recounted" };

/** True when a delete would take another number of memory entries. */
const isRecounted = (rejection: unknown): boolean =>
  conflictMemoryCount(toCoreRequestError(rejection)) !== undefined;

/**
 * Owns the tree snapshot and the create flows. It reads `hierarchy.tree` and
 * reads it again on `hierarchy.changed`, so agents that other clients or
 * agents created show up without a reload (D6).
 */
export function createHierarchyController(
  client: CoreClient,
  /** Marks the agents that this window deletes, so their delete events are
   * no news; the returned function takes the marks back (office controller). */
  markOwnDeletes: (agentIds: readonly string[]) => () => void = () => () => {},
) {
  const service = createHierarchyService(client);
  const agentService = createAgentService(client);
  let snapshot: HierarchySnapshot = INITIAL_HIERARCHY;
  const listeners = new Set<(snapshot: HierarchySnapshot) => void>();
  // Reloads can overlap when events arrive while a read is still out; the
  // counter tells which read is the newest, and only it may publish.
  let newestRead = 0;
  // The newest read, so a change can wait until the tree that shows has it.
  let newestLoad: Promise<void> = Promise.resolve();

  function publish(changes: Partial<HierarchySnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    for (const listener of listeners) listener(snapshot);
  }

  /** The office's reason as a sentence, for it follows a lead that ends one. */
  function describe(rejection: unknown): string {
    return capitalizeFirst(
      toCoreRequestError(rejection).message || REQUEST_FAILED,
    );
  }

  function load(): Promise<void> {
    newestLoad = read();
    return newestLoad;
  }

  async function read(): Promise<void> {
    const readId = ++newestRead;
    try {
      const tree = await service.fetchTree();
      if (readId !== newestRead) return;
      publish({ phase: "ready", failure: null, tree });
    } catch (rejection) {
      if (readId !== newestRead) return;
      publish({ phase: "failed", failure: describe(rejection) });
    }
  }

  /** The reason a name field shows: the rule the name broke (0040/FR-005). */
  function describeName(rejection: unknown): string {
    return reasonText(toCoreRequestError(rejection)) || REQUEST_FAILED;
  }

  /** Runs one form request, which shows the failure itself (FR-003). */
  async function submit(
    work: () => Promise<unknown>,
    explain: (rejection: unknown) => string = describe,
  ): Promise<FailureText> {
    try {
      await work();
      return null;
    } catch (rejection) {
      return explain(rejection);
    }
  }

  async function changePlace(
    work: () => Promise<PlaceChangeResult>,
  ): Promise<PlaceChangeOutcome> {
    let result: PlaceChangeResult;
    try {
      result = await work();
    } catch (rejection) {
      return { kind: "refused", reason: describe(rejection) };
    }
    await reloadTree();
    return { kind: "done", result };
  }

  /**
   * The window moves focus to the changed row, so the tree it shows must hold
   * the change; a read that the change's event started may be newer.
   */
  async function reloadTree(): Promise<void> {
    await load();
    await newestLoad;
  }

  function handleEvent(event: ServerEvent): void {
    const isTreeChange =
      event.type === EVENT_TREE_CHANGED || event.type === "client.resync";
    if (isTreeChange) void load();
  }

  return {
    /** The snapshot of the last change. Reading it inside a `$derived` tracks it. */
    get snapshot(): HierarchySnapshot {
      return snapshot;
    },

    /**
     * Calls back on each change, starting with the current snapshot. Returns
     * the stop function, as Svelte effects expect.
     */
    subscribe(listener: (snapshot: HierarchySnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },

    /**
     * Listens for the server's events. Call it once. A core that cannot be
     * reached turns into a failed read, as with the office store.
     */
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch (rejection) {
        publish({ phase: "failed", failure: describe(rejection) });
      }
    },

    /** Loads the tree. Call it each time the connection becomes ready. */
    load,

    /** Loads the tree and waits until the one that shows is the newest. */
    reloadTree,

    /** Creates a team, and shows it in the tree before it answers. */
    createTeam: async (input: NewTeam): Promise<CreateOutcome> => {
      try {
        const id = await service.createTeam(input);
        await reloadTree();
        return { kind: "created", id };
      } catch (rejection) {
        return { kind: "refused", reason: describe(rejection) };
      }
    },

    /** Renames a team from its inline field (0040/FR-005). */
    renameTeam: (
      teamId: string,
      name: string,
      expectedName: string,
    ): Promise<FailureText> =>
      submit(
        () => service.renameTeam(teamId, name, expectedName),
        describeName,
      ),

    /** The memory entries that a delete takes, for its question. */
    memoryQuestion: (target: DeleteTarget): DeleteQuestionController =>
      createDeleteQuestion(client, target),

    /** Deletes a team after its question (0040/FR-007). */
    deleteTeam: async (
      teamId: string,
      memoryEntryCount: number,
    ): Promise<TeamDeleteOutcome> => {
      let isOtherNumber = false;
      const outcome = await changePlace(async () => {
        try {
          return await service.deleteTeam(teamId, memoryEntryCount);
        } catch (rejection) {
          isOtherNumber = isRecounted(rejection);
          throw rejection;
        }
      });
      return isOtherNumber ? { kind: "recounted" } : outcome;
    },

    /** Moves a member or an agent without a role (0040/FR-006). */
    moveAgent: (move: AgentMove): Promise<PlaceChangeOutcome> =>
      changePlace(() => service.moveAgent(move)),

    /** Moves a team to a project or No project (0040/FR-006). */
    moveTeam: (move: TeamMove): Promise<PlaceChangeOutcome> =>
      changePlace(() => service.moveTeam(move)),

    /** Gives a team a new lead (0040/FR-006). */
    changeLead: (change: LeadChange): Promise<PlaceChangeOutcome> =>
      changePlace(() => service.changeLead(change)),

    /** Archives an agent with the set its question named. A stale set, a
     * failed stop, or a refusal changes nothing and comes back as the
     * outcome (0044/FR-001). */
    archiveAgent: async (
      agentId: string,
      expected: ArchiveExpectation,
    ): Promise<ArchiveOutcome> => {
      try {
        const result = await agentService.archiveAgent(agentId, expected);
        await reloadTree();
        return { kind: "archived", result };
      } catch (rejection) {
        return archiveFailure(toCoreRequestError(rejection));
      }
    },

    /** Restores an archived agent with the agents and team its question
     * named (0044/FR-006). */
    restoreAgent: async (
      agentId: string,
      expectedAgentIds: string[],
      expectedTeamId: string | null,
    ): Promise<RestoreOutcome> => {
      try {
        const result = await agentService.restoreAgent(
          agentId,
          expectedAgentIds,
          expectedTeamId,
        );
        await reloadTree();
        return { kind: "restored", result };
      } catch (rejection) {
        return restoreFailure(toCoreRequestError(rejection));
      }
    },

    /** The agents that sit below this one (FR-006, FR-007). */
    countDescendants: (agentId: string): Promise<number> =>
      service.countDescendants(agentId),

    /** The server's reason a descendant count read failed, for the
     * confirmation to show instead of a silent zero (FR-006, FR-007). */
    describeCountFailure: (rejection: unknown): string => describe(rejection),

    /** Stops an agent and, when asked, its whole subtree (FR-007). */
    stopSubtree: (
      agentId: string,
      includeDescendants: boolean,
    ): Promise<FailureText> =>
      submit(() => service.stopSubtree(agentId, includeDescendants)),

    /** Deletes an agent and, when asked, its whole subtree (FR-006). The
     * count is what the confirmation showed; the server recounts it. A
     * worktree (0010), or a number of memory entries (0100/FR-007), that
     * changed after the question answers "changed". */
    deleteSubtree: async (
      agentId: string,
      includeDescendants: boolean,
      descendantCount: number,
      descendantIds: readonly string[],
      memoryEntryCount: number | null,
      choice?: WorktreeChoice,
    ): Promise<DeleteOutcome> => {
      const removedIds = includeDescendants
        ? [agentId, ...descendantIds]
        : [agentId];
      const unmarkOwnDeletes = markOwnDeletes(removedIds);
      try {
        const result = await service.deleteSubtree(
          agentId,
          includeDescendants,
          descendantCount,
          memoryEntryCount,
          choice,
        );
        return { kind: "deleted", result };
      } catch (rejection) {
        unmarkOwnDeletes();
        const failed = failedOutcome(rejection, choice ?? KEEP_WORKTREES);
        return {
          kind: isRecounted(rejection) ? "changed" : failed.kind,
          message: capitalizeFirst(failed.message),
        };
      }
    },

    /** The worktrees among these agents. It rejects when the read fails. */
    worktreeStatus: (agentIds: string[]): Promise<WorktreeStatus[]> =>
      agentService.worktreeStatus(agentIds),

    /** The place a create dialog would act at, from the tree as it is now. */
    placeOf: (selectedAgentId: string | null): CreatePlace =>
      placeOf(snapshot.tree, selectedAgentId),
  };
}

export type HierarchyController = ReturnType<typeof createHierarchyController>;
