// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../../../core/api";
import { createHierarchyController } from "./hierarchy-controller";

interface FakeClient extends CoreClient {
  requests: string[];
  sendEvent(event: ServerEvent): void;
  /** The fields of the last request of one type, when it was sent. */
  sentFields(kind: string): Record<string, unknown> | undefined;
  /** Parks the next tree read until releaseTreeRead answers it. */
  holdNextTreeRead(): void;
  /** Answers a parked tree read. */
  releaseTreeRead(answer: unknown): void;
}

/** A core client that records the requests and replays events by hand. The
 * tree answer is a value, or a function of the request type for the tests
 * that stage several answers at once. */
function fakeClient(
  treeAnswer: unknown | ((kind: string) => unknown),
  failTree = false,
): FakeClient {
  const listeners: Array<(event: ServerEvent) => void> = [];
  const requests: string[] = [];
  const sent = new Map<string, Record<string, unknown>>();
  let parkNextRead = false;
  let parkedRead: ((answer: unknown) => void) | null = null;
  const answerOf = (kind: string): unknown =>
    typeof treeAnswer === "function"
      ? (treeAnswer as (kind: string) => unknown)(kind)
      : treeAnswer;
  return {
    requests,
    watchConnection: async () => {},
    watchEvents: async (onEvent) => {
      listeners.push(onEvent);
    },
    watchTerminalFrames: async () => {},
    sendRequest: async (kind, fields) => {
      requests.push(kind);
      sent.set(kind, fields ?? {});
      if (kind === "hierarchy.tree") {
        if (failTree) {
          throw { code: "internal", message: "the tree read broke" };
        }
        if (parkNextRead) {
          parkNextRead = false;
          return await new Promise((resolve) => (parkedRead = resolve));
        }
      }
      return answerOf(kind);
    },
    startServer: async () => {},
    registerLoginStart: async () => {},
    loginStartStatus: async () => false,
    retryConnection: async () => {},
    exportTemplatesFile: async () => "cancelled",
    importTemplatesFile: async () => null,
    exportOfficeFile: async () => null,
    importOfficeFile: async () => null,
    previewOfficeImport: async () => ({ import_id: "", preview: {} }),
    confirmOfficeImport: async () => ({}),
    sentFields: (kind) => sent.get(kind),
    sendEvent: (event) => listeners.forEach((listener) => listener(event)),
    holdNextTreeRead: () => {
      parkNextRead = true;
    },
    releaseTreeRead: (answer) => {
      const resolve = parkedRead;
      parkedRead = null;
      resolve?.(answer);
    },
  };
}

const TREE = {
  ceo: { id: "ceo-1", role: "ceo" },
  teams: [],
  unassigned: [],
};

async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
}

describe("hierarchy controller", () => {
  test("it reads the tree on load", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);
    await controller.load();
    expect(controller.snapshot.phase).toBe("ready");
    expect(controller.snapshot.tree.ceo).toEqual({ id: "ceo-1", role: "ceo" });
    expect(client.requests).toEqual(["hierarchy.tree"]);
  });

  test("a failed read names the failure and keeps the empty tree", async () => {
    const client = fakeClient(null, true);
    const controller = createHierarchyController(client);
    await controller.load();
    expect(controller.snapshot.phase).toBe("failed");
    expect(controller.snapshot.failure).toBe("The tree read broke");
    expect(controller.snapshot.tree.ceo).toBeNull();
  });

  test("a hierarchy.changed event reads the tree again", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);
    await controller.watch();
    await controller.load();
    expect(client.requests).toEqual(["hierarchy.tree"]);

    client.sendEvent({ type: "hierarchy.changed", cause: "team.created" });
    await settle();

    expect(client.requests).toEqual(["hierarchy.tree", "hierarchy.tree"]);
  });

  test("an unrelated event does not read the tree again", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);
    await controller.watch();
    await controller.load();

    client.sendEvent({
      type: "agent.status",
      agent_id: "ceo-1",
      status: "working",
    });
    await settle();

    expect(client.requests).toEqual(["hierarchy.tree"]);
  });

  test("an older tree reply never overwrites a newer one", async () => {
    const NEW_TREE = { ceo: { id: "ceo-2", role: "ceo" } };
    const client = fakeClient(NEW_TREE);
    client.holdNextTreeRead();
    const controller = createHierarchyController(client);
    await controller.watch();
    void controller.load();

    client.sendEvent({ type: "hierarchy.changed", cause: "team.created" });
    await settle();
    expect(controller.snapshot.tree.ceo).toEqual({ id: "ceo-2", role: "ceo" });

    // The first read answers after the reload, as an overlapped read can.
    client.releaseTreeRead(TREE);
    await settle();
    expect(controller.snapshot.tree.ceo).toEqual({ id: "ceo-2", role: "ceo" });
    expect(client.requests).toEqual(["hierarchy.tree", "hierarchy.tree"]);
  });

  test("subscribe calls back at once and on each change until stopped", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);
    const seen: string[] = [];
    const stop = controller.subscribe((snapshot) => seen.push(snapshot.phase));
    expect(seen).toEqual(["loading"]);
    await controller.load();
    expect(seen).toEqual(["loading", "ready"]);
    stop();
    client.sendEvent({ type: "hierarchy.changed", cause: "team.created" });
    await settle();
    expect(seen).toEqual(["loading", "ready"]);
  });

  test("creating a team sends no lead, shows the team, and answers its id", async () => {
    let tree: unknown = { ceo: null, teams: [], unassigned: [] };
    const client = fakeClient((kind: string) => {
      if (kind !== "team.create") return tree;
      tree = TREE;
      return { id: "team-new", lead: null };
    });
    const controller = createHierarchyController(client);

    const outcome = await controller.createTeam({ name: "Backend" });

    expect(outcome).toEqual({ kind: "created", id: "team-new" });
    expect(client.sentFields("team.create")).toEqual({ name: "Backend" });
    expect(controller.snapshot.tree).toEqual(TREE);
  });

  test("a refused team names the server's reason (FR-003)", async () => {
    const client = fakeClient((kind: string) => {
      if (kind === "team.create") {
        throw { code: "conflict", message: "a team named Web already exists" };
      }
      return TREE;
    });
    const controller = createHierarchyController(client);

    expect(await controller.createTeam({ name: "Web" })).toEqual({
      kind: "refused",
      reason: "A team named Web already exists",
    });
  });

  test("the descendant count reads the server's count", async () => {
    const client = fakeClient((kind: string) =>
      kind === "hierarchy.descendants" ? { count: 2 } : TREE,
    );
    const controller = createHierarchyController(client);

    expect(await controller.countDescendants("lead-1")).toBe(2);
  });

  test("a subtree delete sends the counted confirmation (FR-006)", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);

    await controller.deleteSubtree("lead-1", true, 2, [], null);

    expect(client.sentFields("agent.delete")).toEqual({
      agent_id: "lead-1",
      include_descendants: true,
      descendant_count: 2,
    });
  });

  test("a subtree delete marks the agent and the agents below it as this window's own, and a refused one takes the marks back", async () => {
    const marked: string[][] = [];
    const taken: string[][] = [];
    const markOwnDeletes = (ids: readonly string[]) => {
      marked.push([...ids]);
      return () => void taken.push([...ids]);
    };
    const client = fakeClient((kind: string) => {
      if (kind === "agent.delete") {
        throw { code: "conflict", message: "the agent has 3 members now" };
      }
      return TREE;
    });
    const controller = createHierarchyController(client, markOwnDeletes);

    await controller.deleteSubtree("lead-1", true, 2, ["a", "b"], null);
    await controller.deleteSubtree("lead-1", false, 0, ["a", "b"], null);

    expect(marked).toEqual([["lead-1", "a", "b"], ["lead-1"]]);
    expect(taken).toEqual(marked);
  });

  test("a subtree delete sends the worktree choice and answers the result", async () => {
    const client = fakeClient((kind: string) =>
      kind === "agent.delete"
        ? { deleted_branches: ["b"], kept_branches: [], kept_folders: [] }
        : TREE,
    );
    const controller = createHierarchyController(client);

    const outcome = await controller.deleteSubtree(
      "lead-1",
      true,
      2,
      [],
      null,
      {
        worktrees: "remove",
        confirmed_status: { "lead-1": "h" },
      },
    );

    expect(client.sentFields("agent.delete")).toEqual({
      agent_id: "lead-1",
      include_descendants: true,
      descendant_count: 2,
      worktrees: "remove",
      confirmed_status: { "lead-1": "h" },
    });
    expect(outcome).toEqual({
      kind: "deleted",
      result: { deleted_branches: ["b"], kept_branches: [], kept_folders: [] },
    });
  });

  test("a worktree that changed answers changed so the view asks again", async () => {
    const client = fakeClient((kind: string) => {
      if (kind === "agent.delete") {
        throw {
          code: "conflict",
          message: "the worktree of Bo changed; confirm again",
        };
      }
      return TREE;
    });
    const controller = createHierarchyController(client);

    const outcome = await controller.deleteSubtree(
      "lead-1",
      true,
      2,
      [],
      null,
      {
        worktrees: "remove",
        confirmed_status: {},
      },
    );

    expect(outcome.kind).toBe("changed");
  });

  test("the worktree status is read for the listed agents", async () => {
    const client = fakeClient([]);
    const controller = createHierarchyController(client);

    await controller.worktreeStatus(["lead-1", "member-1"]);

    expect(client.sentFields("agent.worktree_status")).toEqual({
      agent_ids: ["lead-1", "member-1"],
    });
  });

  test("a plain stop sends no descendant fields", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);

    await controller.stopSubtree("lead-1", false);

    expect(client.sentFields("agent.stop")).toEqual({
      agent_id: "lead-1",
      include_descendants: false,
    });
  });

  test("a stale counted delete shows the server's conflict", async () => {
    const client = fakeClient((kind: string) => {
      if (kind === "agent.delete") {
        throw { code: "conflict", message: "the agent has 3 members now" };
      }
      return TREE;
    });
    const controller = createHierarchyController(client);

    const outcome = await controller.deleteSubtree("lead-1", true, 2, [], null);

    expect(outcome).toEqual({
      kind: "refused",
      message: "The agent has 3 members now",
    });
  });

  test("a team rename sends the name the field opened with (0040/FR-005)", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);

    const failure = await controller.renameTeam("team-1", "Frontend", "Web");

    expect(failure).toBeNull();
    expect(client.sentFields("team.rename")).toEqual({
      team_id: "team-1",
      name: "Frontend",
      expected_name: "Web",
    });
  });

  test("a refused team rename names the rule the name broke", async () => {
    const client = fakeClient((kind: string) => {
      if (kind === "team.rename") {
        throw {
          code: "invalid",
          message: "invalid fields",
          fields: [
            {
              field: "name",
              rule: "taken",
              message: "a team named API already exists",
            },
          ],
        };
      }
      return TREE;
    });
    const controller = createHierarchyController(client);

    const failure = await controller.renameTeam("team-1", "api", "Web");

    expect(failure).toBe("a team named API already exists");
  });

  test("a team delete sends the confirmation", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);

    expect(await controller.deleteTeam("team-1", 12)).toEqual({
      kind: "done",
      result: { keptHolds: [], coveredBy: [] },
    });
    expect(client.sentFields("team.delete")).toEqual({
      team_id: "team-1",
      confirm: true,
      expected_memory_entries: 12,
    });
  });

  test("a delete that names an old number of memory entries is asked again (0100/FR-007)", async () => {
    const client = fakeClient((kind: string) => {
      if (kind === "hierarchy.tree") return TREE;
      throw {
        code: "conflict",
        message: "the memory has 13 entries now",
        fields: { memory_entry_count: 13 },
      };
    });
    const controller = createHierarchyController(client);

    expect(await controller.deleteTeam("team-1", 12)).toEqual({
      kind: "recounted",
    });
    const outcome = await controller.deleteSubtree("lead-1", false, 0, [], 12);

    expect(outcome.kind).toBe("changed");
    expect(client.sentFields("agent.delete")).toMatchObject({
      expected_memory_entries: 12,
    });
  });

  test("a move sends the place the choice opened with (0040/FR-006)", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);

    await controller.moveAgent({
      agentId: "a",
      teamId: "team-2",
      expectedTeamId: "team-1",
      expectedRole: "member",
    });

    expect(client.sentFields("agent.move")).toEqual({
      agent_id: "a",
      team_id: "team-2",
      expected_team_id: "team-1",
      expected_role: "member",
    });
  });

  test("a done move answers after the tree shows it, so focus can follow the row (0040/FR-006)", async () => {
    const client = fakeClient(TREE);
    const controller = createHierarchyController(client);

    const outcome = await controller.moveAgent({
      agentId: "a",
      teamId: "team-2",
      expectedTeamId: "team-1",
      expectedRole: "member",
    });

    expect(outcome.kind).toBe("done");
    expect(client.requests.slice(-2)).toEqual(["agent.move", "hierarchy.tree"]);
    expect(controller.snapshot.phase).toBe("ready");
  });

  test("a refused lead change names the office's reason", async () => {
    const client = fakeClient((kind: string) => {
      if (kind === "team.change_lead") {
        throw { code: "conflict", message: "the team's lead is now Eve" };
      }
      return TREE;
    });
    const controller = createHierarchyController(client);

    const outcome = await controller.changeLead({
      teamId: "team-1",
      newLeadId: "a",
      oldLeadStays: true,
      expectedLeadId: "lead-1",
    });

    expect(outcome).toEqual({
      kind: "refused",
      reason: "The team's lead is now Eve",
    });
  });

  test("placeOf reads the tree the snapshot holds", async () => {
    const TREE_WITH_TEAM = {
      ceo: { id: "ceo-1", role: "ceo" },
      teams: [
        {
          id: "team-a",
          name: "Backend",
          project_id: null,
          lead: { id: "lead-1", role: "lead" },
          members: [],
        },
      ],
      unassigned: [],
    };
    const client = fakeClient(TREE_WITH_TEAM);
    const controller = createHierarchyController(client);
    await controller.load();

    expect(controller.placeOf("ceo-1")).toEqual({ kind: "under-ceo" });
    expect(controller.placeOf("lead-1")).toEqual({
      kind: "under-lead",
      teamId: "team-a",
    });
    expect(controller.placeOf("member-x")).toEqual({ kind: "office" });
    expect(controller.placeOf(null)).toEqual({ kind: "office" });
  });

  test("a watch on a core that cannot be reached fails the snapshot", async () => {
    const client = fakeClient(TREE);
    client.watchEvents = async () => {
      throw { code: "core_unavailable", message: "no desktop core" };
    };
    const controller = createHierarchyController(client);
    await controller.watch();
    expect(controller.snapshot.phase).toBe("failed");
    expect(controller.snapshot.failure).toBe("No desktop core");
  });
  describe("archive and restore (0044)", () => {
    const EXPECTED = { agentIds: ["bo"], tempIds: [], teamIds: [] };

    test("a done archive sends the set, reads the tree again, and answers the result", async () => {
      const client = fakeClient((kind: string) =>
        kind === "agent.archive"
          ? { archived: ["bo"], ended_temps: [], teams: [], kept_holds: [] }
          : TREE,
      );
      const controller = createHierarchyController(client);

      const outcome = await controller.archiveAgent("bo", EXPECTED);

      expect(outcome.kind).toBe("archived");
      expect(client.sentFields("agent.archive")).toEqual({
        agent_id: "bo",
        expected_agent_ids: ["bo"],
        expected_temp_ids: [],
        expected_team_ids: [],
      });
      expect(client.requests).toEqual(["agent.archive", "hierarchy.tree"]);
    });

    test("a stale set comes back as the current one, and the tree is not read", async () => {
      const client = fakeClient(TREE);
      client.sendRequest = async () => {
        throw {
          code: "conflict",
          message: "the agents changed",
          fields: { agent_ids: ["bo", "cy"], temp_ids: [], team_ids: ["t"] },
        };
      };
      const controller = createHierarchyController(client);

      expect(await controller.archiveAgent("bo", EXPECTED)).toEqual({
        kind: "stale",
        current: { agentIds: ["bo", "cy"], tempIds: [], teamIds: ["t"] },
      });
    });

    test("a failed stop names the agents that did not stop", async () => {
      const client = fakeClient(TREE);
      client.sendRequest = async () => {
        throw {
          code: "refused",
          message: "stop failed",
          fields: { reason: "stop_failed", agent_ids: ["cy"] },
        };
      };
      const controller = createHierarchyController(client);

      expect(await controller.archiveAgent("bo", EXPECTED)).toEqual({
        kind: "stop_failed",
        agentIds: ["cy"],
      });
    });

    test("a restore sends the agents and the team and answers the result", async () => {
      const client = fakeClient((kind: string) =>
        kind === "agent.restore"
          ? {
              restored: [{ agent_id: "lia", reason: null }],
              team_id: "team-ops",
            }
          : TREE,
      );
      const controller = createHierarchyController(client);

      const outcome = await controller.restoreAgent("lia", ["lia"], "team-ops");

      expect(outcome.kind).toBe("restored");
      expect(client.sentFields("agent.restore")).toEqual({
        agent_id: "lia",
        expected_agent_ids: ["lia"],
        expected_team_id: "team-ops",
      });
    });

    test("a restore of a CEO while a CEO is active answers ceo_exists", async () => {
      const client = fakeClient(TREE);
      client.sendRequest = async () => {
        throw {
          code: "refused",
          message: "the office has a CEO",
          fields: { reason: "ceo_exists" },
        };
      };
      const controller = createHierarchyController(client);

      expect(await controller.restoreAgent("cai", ["cai"], null)).toEqual({
        kind: "ceo_exists",
      });
    });
  });
});
