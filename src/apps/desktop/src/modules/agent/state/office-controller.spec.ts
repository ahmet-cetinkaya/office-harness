// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import type { ActionEntry } from "../../audit";
import type { Agent, AdditionsView, AgentHook } from "../models/agent";
import type { ArchivedAgent } from "../models/archive";
import type { SystemPromptView } from "../models/system-prompt";
import {
  createOfficeController,
  type OfficeSnapshot,
} from "./office-controller";
import { createAgentService } from "../services/agent-service";
import { namesLostNotifications } from "./office-events";

function agent(id: string, status = "stopped"): Agent {
  return {
    id,
    name: `Agent ${id}`,
    command: "claude",
    working_folder: "/work",
    project_id: null,
    machine_id: "m",
    status,
    created_at: 1,
    last_line: null,
  };
}

const ADDITIONS: AdditionsView = {
  flags: [],
  env: [],
  startup_prompt: null,
  updated_at: 1,
  applies_next_session: false,
};

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;

function fakeClient(handler: Handler = () => undefined) {
  const requests: { kind: string; fields?: Record<string, unknown> }[] = [];
  let onEvent: (event: ServerEvent) => void = () => {};
  const client: CoreClient = {
    watchConnection: async () => {},
    watchEvents: async (callback) => {
      onEvent = callback;
    },
    watchTerminalFrames: async () => {},
    sendRequest: async (kind, fields) => {
      requests.push({ kind, fields });
      return handler(kind, fields);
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
  };
  return { client, requests, push: (event: ServerEvent) => onEvent(event) };
}

function officeHandler(agents: Agent[]): Handler {
  return (kind) => {
    switch (kind) {
      case "agent.list":
        return agents;
      case "agent.additions.get":
        return ADDITIONS;
      case "agent.additions.set":
        return { ...ADDITIONS, applies_next_session: true };
      default:
        return [];
    }
  };
}

function observe(client: CoreClient, onNotificationsLost?: () => void) {
  let last: OfficeSnapshot | undefined;
  const actionRecord = {
    list: async (agentId: string) =>
      (await client.sendRequest("agent.actions", {
        agent_id: agentId,
      })) as ActionEntry[],
    merge: (entries: ActionEntry[], entry: ActionEntry) =>
      entries.some((known) => known.id === entry.id)
        ? entries
        : [...entries, entry],
  };
  const controller = createOfficeController(
    client,
    (next) => {
      last = next;
    },
    actionRecord,
    onNotificationsLost,
  );
  return { controller, state: () => last as OfficeSnapshot };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("office controller", () => {
  test("loads the agents and the projects", async () => {
    const { client } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);

    await controller.load();

    expect(state().phase).toBe("ready");
    expect(state().agents.map((known) => known.id)).toEqual(["a"]);
  });

  test("says that the office did not load", async () => {
    const { client } = fakeClient(() => {
      throw new CoreRequestError("not_connected", "no server");
    });
    const { controller, state } = observe(client);

    await controller.load();

    expect(state().phase).toBe("failed");
    expect(state().failure).toBe("no server");
  });

  test("a failed read in the background shows until the next load makes it again", async () => {
    let isConnected = true;
    const answers = officeHandler([agent("a")]);
    const { client, push } = fakeClient((kind) => {
      if (!isConnected)
        throw new CoreRequestError("not_connected", "no server");
      return answers(kind);
    });
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    isConnected = false;
    push({ type: "project.changed" });
    await settle();
    expect(state().notice).toEqual({
      lead: "The project list did not load.",
      message: "no server",
    });

    isConnected = true;
    await controller.load();
    expect(state().notice).toBeNull();
  });

  test("a load keeps the notice of an action of the person", async () => {
    const { client } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.load();
    controller.showNotice("The agent was deleted.", "Its branch stays.");

    await controller.load();

    expect(state().notice?.lead).toBe("The agent was deleted.");
  });

  test("a resync event reloads the office", async () => {
    let agents = [agent("a")];
    const { client, push } = fakeClient((kind, fields) =>
      officeHandler(agents)(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    agents = [agent("a"), agent("b")];
    push({ type: "client.resync" });
    await settle();

    expect(state().agents.map((known) => known.id)).toEqual(["a", "b"]);
  });

  test("an agent is stopping from the stop request until its answer", async () => {
    let answerStop: () => void = () => {};
    const { client, requests } = fakeClient((kind, fields) =>
      kind === "agent.stop"
        ? new Promise<null>((resolve) => {
            answerStop = () => resolve(null);
          })
        : officeHandler([agent("a", "working")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const stopping = controller.stopAgent("a");
    const repeated = controller.stopAgent("a");

    expect(state().stoppingAgentIds.has("a")).toBe(true);
    answerStop();
    await Promise.all([stopping, repeated]);
    expect(state().stoppingAgentIds.has("a")).toBe(false);
    expect(requests.filter((sent) => sent.kind === "agent.stop")).toHaveLength(
      1,
    );
  });

  test("a failed stop is no longer stopping and shows the notice", async () => {
    const { client } = fakeClient((kind, fields) => {
      if (kind === "agent.stop") {
        throw new CoreRequestError("stop_failed", "still alive");
      }
      return officeHandler([agent("a", "working")])(kind, fields);
    });
    const { controller, state } = observe(client);
    await controller.load();

    await controller.stopAgent("a");

    expect(state().stoppingAgentIds.size).toBe(0);
    expect(state().notice?.message).toBe("still alive");
  });

  test("a status event changes the status and keeps its detail", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({
      type: "agent.status",
      agent_id: "a",
      status: "failed",
      detail: "command not found",
    });

    expect(state().agents[0].status).toBe("failed");
    expect(state().statusDetails.a).toBe("command not found");
    push({ type: "agent.status", agent_id: "a", status: "starting" });
    expect(state().statusDetails.a).toBeUndefined();
  });

  test("an agent that another client creates joins the list", async () => {
    const { client, push } = fakeClient(officeHandler([]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({ type: "agent.changed", agent: agent("b") });
    push({ type: "agent.changed", agent: agent("b", "working") });

    expect(state().agents).toHaveLength(1);
    expect(state().agents[0].status).toBe("working");
  });

  test("a hook event sets the hook of the agent, and a bad shape clears it", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    const hook: AgentHook = {
      source: "exact",
      reason: null,
      ask_open: true,
      compacting: false,
      note: "the command chooses its own pi session, so the office cannot continue it",
    };
    push({ type: "hook.changed", agent_id: "a", hook });
    expect(state().agents[0].hook).toEqual(hook);

    push({ type: "hook.changed", agent_id: "a", hook: "nonsense" });
    expect(state().agents[0].hook).toBeNull();
  });

  test("a line event replaces the agent's last line in place", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({ type: "agent.line", agent_id: "a", line: "Building the project" });

    expect(state().agents).toHaveLength(1);
    expect(state().agents[0].last_line).toBe("Building the project");
  });

  test("a status and a line change keep the selection and the order", async () => {
    const { client, push } = fakeClient(
      officeHandler([agent("a"), agent("b", "working")]),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("b");
    await settle();

    push({ type: "agent.status", agent_id: "b", status: "waiting_for_input" });
    push({ type: "agent.line", agent_id: "b", line: "Ready." });

    expect(state().selectedAgentId).toBe("b");
    expect(state().agents.map((known) => known.id)).toEqual(["a", "b"]);
    expect(state().agents[1].status).toBe("waiting_for_input");
    expect(state().agents[1].last_line).toBe("Ready.");
  });

  test("a project change event reloads the project list", async () => {
    const created = { id: "p", name: "Api", folder: "/api" };
    let projects: unknown[] = [];
    const { client, push } = fakeClient((kind, fields) =>
      kind === "project.list" ? projects : officeHandler([])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    expect(state().projects).toEqual([]);

    projects = [created];
    push({ type: "project.changed", cause: "created", project_id: "p" });
    await settle();

    expect(state().projects).toEqual([created]);
  });

  test("a create whose change event reloaded the list first lists the project once", async () => {
    const created = { id: "p", name: "Api", folder: "/api" };
    let projects: unknown[] = [];
    let push: (event: ServerEvent) => void = () => {};
    const fake = fakeClient((kind, fields) => {
      if (kind === "project.list") return projects;
      if (kind !== "project.create") return officeHandler([])(kind, fields);
      projects = [created];
      push({ type: "project.changed", cause: "created", project_id: "p" });
      return created;
    });
    push = fake.push;
    const { controller, state } = observe(fake.client);
    await controller.watch();
    await controller.load();

    expect(
      await controller.createProject({ name: "Api", folder: "/api" }),
    ).toBeNull();
    await settle();

    expect(state().projects).toEqual([created]);
    expect(state().isBusy).toBe(false);
  });

  test("a deleted agent that is open closes its details and says why", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();

    push({ type: "agent.deleted", agent_id: "a" });

    expect(state().agents).toEqual([]);
    expect(state().details).toBeNull();
    expect(state().notice?.lead).toBe("The agent was deleted.");
  });

  test("an own delete closes the details without a notice", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();

    await controller.deleteAgent("a");
    push({ type: "agent.deleted", agent_id: "a" });

    expect(state().selectedAgentId).toBeNull();
    expect(state().notice).toBeNull();
  });

  test("a delete that is marked as this window's own closes the details without a notice", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();

    controller.markOwnDeletes(["a"]);
    push({ type: "agent.deleted", agent_id: "a" });

    expect(state().selectedAgentId).toBeNull();
    expect(state().notice).toBeNull();
  });

  test("a delete whose mark was taken back says that another client removed the agent", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();

    controller.markOwnDeletes(["a"])();
    push({ type: "agent.deleted", agent_id: "a" });

    expect(state().notice?.lead).toBe("The agent was deleted.");
  });

  test("a delete that kept a branch shows the result as a notice", async () => {
    const { client } = fakeClient((kind) =>
      kind === "agent.delete"
        ? { deleted_branches: [], kept_branches: ["b"], kept_folders: ["/f"] }
        : officeHandler([agent("a")])(kind),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const outcome = await controller.deleteAgent("a", { worktrees: "keep" });

    expect(outcome.kind).toBe("deleted");
    expect(state().notice?.message).toBe("Kept branches: b. Kept folders: /f.");
  });

  test("a worktree that changed answers changed with the server's words", async () => {
    const { client } = fakeClient((kind) => {
      if (kind === "agent.delete") {
        throw {
          code: "conflict",
          message: "the worktree of Agent a changed; confirm again",
        };
      }
      return officeHandler([agent("a")])(kind);
    });
    const { controller, state } = observe(client);
    await controller.load();

    const outcome = await controller.deleteAgent("a", {
      worktrees: "remove",
      confirmed_status: { a: "old" },
    });

    expect(outcome.kind).toBe("changed");
    expect(state().notice?.message).toContain("confirm again");
    expect(state().agents.map((known) => known.id)).toEqual(["a"]);
  });

  test("an additions event refreshes the open agent only", async () => {
    const { client, push } = fakeClient(
      officeHandler([agent("a"), agent("b")]),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();

    push({
      type: "agent.additions.changed",
      agent_id: "b",
      additions: { ...ADDITIONS, flags: ["--other"] },
    });
    expect(state().details?.additions?.flags).toEqual([]);
    push({
      type: "agent.additions.changed",
      agent_id: "a",
      additions: { ...ADDITIONS, flags: ["--new"] },
    });

    expect(state().details?.additions?.flags).toEqual(["--new"]);
  });

  test("an action record event adds its entry once", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();
    const entry = {
      id: 1,
      actor: "user",
      agent_id: "a",
      action: "start",
      result: "ok",
      at: 1,
      detail: null,
    };

    push({ type: "action.recorded", entry });
    push({ type: "action.recorded", entry });

    expect(state().details?.actions).toEqual([entry]);
  });

  test("action entries in a row share one task label read and one queued read", async () => {
    let listReads = 0;
    const releases: (() => void)[] = [];
    const { client, push } = fakeClient((kind, fields) => {
      if (kind !== "agent.list")
        return officeHandler([agent("a")])(kind, fields);
      listReads += 1;
      if (listReads === 1) return officeHandler([agent("a")])(kind, fields);
      return new Promise((resolve) =>
        releases.push(() => resolve([agent("a")])),
      );
    });
    const { controller } = observe(client);
    await controller.watch();
    await controller.load();
    listReads = 0;
    const entry = (id: number, action: string): ActionEntry => ({
      id,
      actor: "user",
      agent_id: "a",
      action,
      result: "ok",
      at: id,
      detail: null,
    });

    push({ type: "action.recorded", entry: entry(1, "new_task") });
    await settle();
    push({ type: "action.recorded", entry: entry(2, "start") });
    push({ type: "action.recorded", entry: entry(3, "continue") });
    push({ type: "action.recorded", entry: entry(4, "task_session_opened") });
    await settle();

    expect(listReads).toBe(2);
    releases[0]();
    await settle();
    expect(listReads).toBe(3);
    releases[1]();
    await settle();
    expect(listReads).toBe(3);
  });

  test("an older task label answer never lands after a newer one", async () => {
    const answers: ((agents: Agent[]) => void)[] = [];
    let reads = 0;
    const { client, push } = fakeClient((kind, fields) => {
      if (kind !== "agent.list")
        return officeHandler([agent("a")])(kind, fields);
      reads += 1;
      if (reads === 1) return [agent("a")];
      return new Promise<Agent[]>((resolve) => answers.push(resolve));
    });
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    const entry = (id: number): ActionEntry => ({
      id,
      actor: "user",
      agent_id: "a",
      action: "new_task",
      result: "ok",
      at: id,
      detail: null,
    });

    push({ type: "action.recorded", entry: entry(1) });
    push({ type: "action.recorded", entry: entry(2) });
    await settle();
    expect(answers).toHaveLength(1);
    answers[0]([{ ...agent("a"), task_id: "T-1", task_name: "old" }]);
    await settle();
    answers[1]?.([{ ...agent("a"), task_id: "T-2", task_name: "new" }]);
    await settle();

    expect(state().agents[0].task_id).toBe("T-2");
  });

  test("an action listener gets each live entry once, until it stops", async () => {
    const { client, push } = fakeClient(officeHandler([agent("a")]));
    const { controller } = observe(client);
    await controller.watch();
    const heard: number[] = [];
    const stop = controller.watchActions((entry) => heard.push(entry.id));
    const entry = (id: number): ActionEntry => ({
      id,
      actor: "agent:a",
      agent_id: "b",
      action: "directive",
      result: "ok",
      at: id,
      detail: null,
    });

    push({ type: "action.recorded", entry: entry(1) });
    push({ type: "action.recorded", entry: entry(2) });
    stop();
    push({ type: "action.recorded", entry: entry(3) });

    expect(heard).toEqual([1, 2]);
  });

  test("a refused request shows as a notice, not as an exception", async () => {
    const { client } = fakeClient((kind) => {
      if (kind === "agent.start") {
        throw new CoreRequestError("refused", "the folder /x does not exist");
      }
      return [];
    });
    const { controller, state } = observe(client);

    await controller.startAgent("a");

    expect(state().notice).toEqual({
      lead: "The agent did not start.",
      message: "the folder /x does not exist",
    });
    expect(state().isBusy).toBe(false);
  });

  test("a form gets the failure text and the list stays as it was", async () => {
    const { client } = fakeClient((kind) => {
      if (kind === "agent.create") {
        throw new CoreRequestError("conflict", "the name Ada is taken");
      }
      return [];
    });
    const { controller, state } = observe(client);

    const outcome = await controller.createAgent({
      name: "Ada",
      command: "claude",
    });

    expect(outcome).toEqual({
      kind: "refused",
      reason: "the name Ada is taken",
    });
    expect(state().agents).toEqual([]);
  });

  test("saving additions stores what the server answers", async () => {
    const { client, requests } = fakeClient(officeHandler([agent("a")]));
    const { controller, state } = observe(client);
    await controller.load();
    controller.select("a");
    await settle();

    const failure = await controller.saveAdditions("a", {
      flags: ["--x"],
      env: [],
      startup_prompt: null,
    });

    expect(failure).toBeNull();
    expect(state().details?.additions?.applies_next_session).toBe(true);
    expect(
      requests.find((request) => request.kind === "agent.additions.set")
        ?.fields,
    ).toMatchObject({
      agent_id: "a",
    });
  });

  test("saving a task stores what the server answers on that agent only", async () => {
    const task = { text: "Fix the build", set_at: 5, source: "user" } as const;
    const { client, requests } = fakeClient((kind, fields) =>
      kind === "agent.task.set"
        ? { ...agent("a"), task }
        : officeHandler([agent("a"), agent("b")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.saveTask("a", "Fix the build");

    expect(failure).toBeNull();
    expect(state().agents.find((known) => known.id === "a")?.task).toEqual(
      task,
    );
    expect(state().agents.find((known) => known.id === "b")?.task).toBe(
      undefined,
    );
    expect(
      requests.find((request) => request.kind === "agent.task.set")?.fields,
    ).toEqual({ agent_id: "a", text: "Fix the build" });
  });

  test("a blank task answer clears the task", async () => {
    const task = { text: "Old", set_at: 1, source: "directive" } as const;
    const { client } = fakeClient((kind, fields) =>
      kind === "agent.task.set"
        ? agent("a")
        : officeHandler([{ ...agent("a"), task }])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.saveTask("a", "  ");

    expect(failure).toBeNull();
    expect(state().agents[0]?.task).toBeNull();
  });

  test("a refused task save gives the failure text and keeps the task", async () => {
    const task = { text: "Old", set_at: 1, source: "directive" } as const;
    const { client } = fakeClient((kind, fields) => {
      if (kind === "agent.task.set") {
        throw new CoreRequestError("invalid", "the task text is too long");
      }
      return officeHandler([{ ...agent("a"), task }])(kind, fields);
    });
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.saveTask("a", "x".repeat(10));

    expect(failure).toBe("the task text is too long");
    expect(state().agents[0]?.task).toEqual(task);
  });

  test("a rename sends the name, reads the sessions again, and keeps the window free", async () => {
    const { client, requests } = fakeClient((kind, fields) =>
      kind === "session.rename"
        ? {}
        : officeHandler([agent("a")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const rename = controller.renameSession("a", null);
    expect(state().isBusy).toBe(false);

    expect(await rename).toBeNull();
    const kinds = requests.map((request) => request.kind);
    expect(kinds.lastIndexOf("session.list")).toBeGreaterThan(
      kinds.indexOf("session.rename"),
    );
    expect(
      requests.find((request) => request.kind === "session.rename")?.fields,
    ).toEqual({ agent_id: "a", name: null });
  });

  test("a name that changed outside a rename is read again for the open agent only", async () => {
    let name = "Use the value";
    const { client, push, requests } = fakeClient((kind, fields) =>
      kind === "session.list"
        ? [{ id: "run", session_name: name }]
        : officeHandler([agent("a"), agent("b")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();
    const listed = () =>
      requests.filter(({ kind }) => kind === "session.list").length;
    const before = listed();

    name = "Use [secret KEY]";
    push({ type: "agent.session_names.changed", agent_id: "b" });
    await settle();
    expect(listed()).toBe(before);
    push({ type: "agent.session_names.changed", agent_id: "a" });
    await settle();
    expect(state().details?.sessions[0]?.session_name).toBe("Use [secret KEY]");
  });

  test("a refused rename gives the rule as text", async () => {
    const { client } = fakeClient((kind, fields) => {
      if (kind === "session.rename") {
        throw new CoreRequestError("invalid", "the name is too long");
      }
      return officeHandler([agent("a")])(kind, fields);
    });
    const { controller } = observe(client);
    await controller.load();

    expect(await controller.renameSession("a", "x")).toBe(
      "the name is too long",
    );
  });

  test("a task event patches the task and keeps the last line", async () => {
    const { client, push } = fakeClient(
      officeHandler([{ ...agent("a"), last_line: "building" }]),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({
      type: "agent.task",
      agent_id: "a",
      task: { text: "Ship it", set_at: 9, source: "directive" },
    });
    await settle();

    expect(state().agents[0]?.task?.text).toBe("Ship it");
    expect(state().agents[0]?.last_line).toBe("building");
  });

  test("the bridge's lag text leads with the fall-behind and refetches the list (LOW-1)", async () => {
    let lostCalls = 0;
    const { client, push } = fakeClient((kind) =>
      officeHandler([agent("a")])(kind),
    );
    const { controller, state } = observe(client, () => {
      lostCalls += 1;
      void client.sendRequest("notification.list");
    });

    await controller.watch();
    push({
      type: "storage.error",
      message:
        "the notification bridge missed 3 status events; notifications are missing for them",
    });

    expect(state().notice?.lead).toBe("The office fell behind.");
    expect(state().notice?.message).toContain("missed 3 status events");
    expect(lostCalls).toBe(1);
  });

  test("any other storage failure keeps its lead and reads no list (LOW-1)", async () => {
    let lostCalls = 0;
    const { client, push } = fakeClient((kind) =>
      officeHandler([agent("a")])(kind),
    );
    const { controller, state } = observe(client, () => {
      lostCalls += 1;
    });

    await controller.watch();
    push({ type: "storage.error", message: "the disk is full" });

    expect(state().notice).toEqual({
      lead: "The office cannot save.",
      message: "the disk is full",
    });
    expect(lostCalls).toBe(0);
  });
});

/** The classifier behind the LOW-1 fold, on the bridge's exact words. */
describe("the lost-notification classifier", () => {
  test("the bridge's lag text names both the miss and the missing rows", () => {
    expect(
      namesLostNotifications(
        "the notification bridge missed 2 status events; notifications are missing for them",
      ),
    ).toBe(true);
  });

  test("a plain save failure names neither", () => {
    expect(namesLostNotifications("the disk is full")).toBe(false);
    expect(namesLostNotifications("missed one row; the save failed")).toBe(
      false,
    );
  });
});

describe("office controller definition (0037)", () => {
  const RENAMED: Agent = { ...agent("a", "working"), name: "Renamed" };

  test("a definition event patches the name and keeps the status and last line", async () => {
    const working = { ...agent("a", "working"), last_line: "building" };
    const { client, push } = fakeClient(officeHandler([working]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({
      type: "agent.definition.changed",
      agent: { ...RENAMED, status: "stopped", last_line: null },
    });

    expect(state().agents[0]?.name).toBe("Renamed");
    expect(state().agents[0]?.status).toBe("working");
    expect(state().agents[0]?.last_line).toBe("building");
  });

  test("a kept save sends the changes and shows the new name", async () => {
    const { client, requests } = fakeClient((kind, fields) =>
      kind === "agent.update"
        ? RENAMED
        : officeHandler([agent("a")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const outcome = await controller.saveDefinition("a", { name: "Renamed" });

    expect(outcome).toEqual({ saved: true });
    expect(requests.at(-1)).toEqual({
      kind: "agent.update",
      fields: { agent_id: "a", name: "Renamed" },
    });
    expect(state().agents[0]?.name).toBe("Renamed");
    expect(state().isBusy).toBe(false);
  });

  test("an invalid answer returns its failing fields", async () => {
    const fields = [
      { field: "name", rule: "taken", message: "The name is taken." },
      { field: "command", rule: "empty", message: "Enter a command." },
    ];
    const { client } = fakeClient(() => {
      throw new CoreRequestError("invalid", "Two fields failed.", fields);
    });
    const { controller } = observe(client);

    const outcome = await controller.saveDefinition("a", { name: "Bo" });

    expect(outcome).toEqual({
      saved: false,
      problems: fields,
      message: "Two fields failed.",
    });
  });

  test("a locked refusal returns its fields with the rule locked", async () => {
    const fields = [
      { field: "command", rule: "locked", message: "The agent is working." },
    ];
    const { client } = fakeClient(() => {
      throw new CoreRequestError("refused", "Locked.", fields);
    });
    const { controller } = observe(client);

    const outcome = await controller.saveDefinition("a", { command: "cc" });

    expect(outcome).toEqual({
      saved: false,
      problems: fields,
      message: "Locked.",
    });
  });

  test("conflict and not_found come back as a message with no field", async () => {
    for (const code of ["conflict", "not_found"]) {
      const { client } = fakeClient(() => {
        throw new CoreRequestError(code, `answer ${code}`);
      });
      const { controller } = observe(client);

      const outcome = await controller.saveDefinition("a", { name: "Bo" });

      expect(outcome).toEqual({
        saved: false,
        problems: [],
        message: `answer ${code}`,
      });
    }
  });
});

describe("office controller archive (0044)", () => {
  function archived(id: string): ArchivedAgent {
    return {
      ...agent(id),
      archive: {
        at: 5,
        by: "user",
        set_id: "set-1",
        last_place: {
          role: null,
          parent_id: null,
          parent_name: null,
          team_id: null,
          team_name: null,
          project_id: null,
        },
      },
    };
  }

  const ids = (agents: Agent[]) => agents.map((known) => known.id);

  /** An office that answers the snapshot with both lists and logs every change. */
  async function loadedOffice(active: Agent[], archivedList: ArchivedAgent[]) {
    const { client, push } = fakeClient((kind, fields) => {
      if (kind === "agent.list") return active;
      if (kind === "agent.list_archived") return archivedList;
      return officeHandler([])(kind, fields);
    });
    const changes: OfficeSnapshot[] = [];
    const controller = createOfficeController(
      client,
      (next) => changes.push(next),
      { list: async () => [], merge: (entries) => entries },
    );
    await controller.watch();
    await controller.load();
    const loadedCount = changes.length;
    return {
      controller,
      push,
      state: () => changes[changes.length - 1] as OfficeSnapshot,
      changesSinceLoad: () => changes.length - loadedCount,
    };
  }

  test("the snapshot fills both lists", async () => {
    const { state } = await loadedOffice([agent("a")], [archived("z")]);

    expect(ids(state().agents)).toEqual(["a"]);
    expect(ids(state().archivedAgents)).toEqual(["z"]);
  });

  test("the active list holds the active agents only and the archived list comes from its own request", async () => {
    const office = await loadedOffice([agent("a")], [archived("z")]);

    expect(ids(office.state().agents)).toEqual(["a"]);
    expect(ids(office.state().archivedAgents)).toEqual(["z"]);
  });

  test("load drops archived agent ids from agents if present in both lists", async () => {
    const { state } = await loadedOffice(
      [agent("a"), agent("z")],
      [archived("z")],
    );

    expect(ids(state().agents)).toEqual(["a"]);
    expect(ids(state().archivedAgents)).toEqual(["z"]);
  });

  test("an archive moves the agents between the lists in one event", async () => {
    const office = await loadedOffice([agent("a"), agent("b"), agent("c")], []);

    office.push({
      type: "agent.archived",
      agent_ids: ["a", "b"],
      archived_agents: [archived("a"), archived("b")],
    });

    expect(office.changesSinceLoad()).toBe(1);
    expect(ids(office.state().agents)).toEqual(["c"]);
    expect(ids(office.state().archivedAgents)).toEqual(["a", "b"]);
  });

  test("a restore moves the agents back in one event", async () => {
    const office = await loadedOffice(
      [agent("c")],
      [archived("a"), archived("b")],
    );

    office.push({ type: "agent.restored", agents: [agent("a")] });

    expect(office.changesSinceLoad()).toBe(1);
    expect(ids(office.state().agents)).toEqual(["c", "a"]);
    expect(ids(office.state().archivedAgents)).toEqual(["b"]);
  });

  test("a permanent delete removes an archived agent from its list", async () => {
    const office = await loadedOffice(
      [agent("c")],
      [archived("a"), archived("b")],
    );

    office.push({ type: "agent.deleted", agent_id: "a" });

    expect(office.changesSinceLoad()).toBe(1);
    expect(ids(office.state().agents)).toEqual(["c"]);
    expect(ids(office.state().archivedAgents)).toEqual(["b"]);
  });

  test("an archive twice keeps one row per agent", async () => {
    const office = await loadedOffice([agent("a")], []);
    const event = {
      type: "agent.archived",
      agent_ids: ["a"],
      archived_agents: [archived("a")],
    };

    office.push(event);
    office.push(event);

    expect(ids(office.state().archivedAgents)).toEqual(["a"]);
  });

  test("an open agent that is archived stays selected", async () => {
    const office = await loadedOffice([agent("a")], []);
    office.controller.select("a");
    await settle();

    office.push({
      type: "agent.archived",
      agent_ids: ["a"],
      archived_agents: [archived("a")],
    });

    expect(office.state().selectedAgentId).toBe("a");
  });

  test("a reload keeps the selection of an archived agent", async () => {
    const office = await loadedOffice([], [archived("z")]);
    office.controller.select("z");
    await settle();

    await office.controller.load();

    expect(office.state().selectedAgentId).toBe("z");
  });
});

describe("archive services (0044)", () => {
  test("archive sends the sets that the question named", async () => {
    const { client, requests } = fakeClient(() => ({
      archived: ["a", "b"],
      ended_temps: ["t"],
      teams: ["team-1"],
      kept_holds: [{ agent_id: "b", set_by: "user", reason: "r" }],
    }));
    const service = createAgentService(client);

    const result = await service.archiveAgent("a", {
      agentIds: ["a", "b"],
      tempIds: ["t"],
      teamIds: ["team-1"],
    });

    expect(requests).toEqual([
      {
        kind: "agent.archive",
        fields: {
          agent_id: "a",
          expected_agent_ids: ["a", "b"],
          expected_temp_ids: ["t"],
          expected_team_ids: ["team-1"],
        },
      },
    ]);
    expect(result.archived).toEqual(["a", "b"]);
    expect(result.endedTemps).toEqual(["t"]);
    expect(result.keptHolds[0]?.agent_id).toBe("b");
  });

  test("restore sends the expected agents and team", async () => {
    const { client, requests } = fakeClient(() => ({
      restored: [
        {
          agent_id: "a",
          role: null,
          parent_id: null,
          team_id: null,
          reason: { code: "lead_not_active", text: "its lead is not active" },
        },
      ],
      team_id: null,
    }));
    const service = createAgentService(client);

    const result = await service.restoreAgent("a", ["a"], null);

    expect(requests[0]).toEqual({
      kind: "agent.restore",
      fields: {
        agent_id: "a",
        expected_agent_ids: ["a"],
        expected_team_id: null,
      },
    });
    expect(result.restored[0]?.reason?.code).toBe("lead_not_active");
    expect(result.teamId).toBeNull();
  });
  test("saving a persona stores what the server answers on that agent only", async () => {
    const { client, requests } = fakeClient((kind, fields) =>
      kind === "agent.persona.set"
        ? { ...agent("a"), persona: "Be brief." }
        : officeHandler([agent("a"), agent("b")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.savePersona("a", "Be brief.");

    expect(failure).toBeNull();
    expect(state().agents[0]?.persona).toBe("Be brief.");
    expect(state().agents[1]?.persona).toBeUndefined();
    expect(
      requests.find((request) => request.kind === "agent.persona.set")?.fields,
    ).toEqual({ agent_id: "a", persona: "Be brief." });
  });

  test("a refused persona gives the rule and keeps the old persona", async () => {
    const { client } = fakeClient((kind, fields) => {
      if (kind === "agent.persona.set") {
        throw new CoreRequestError(
          "invalid",
          "A persona has at most 2,000 characters",
        );
      }
      return officeHandler([{ ...agent("a"), persona: "Old" }])(kind, fields);
    });
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.savePersona("a", "x");

    expect(failure).toBe("A persona has at most 2,000 characters");
    expect(state().agents[0]?.persona).toBe("Old");
  });

  test("a definition event carries the persona, and a missing one clears it", async () => {
    const { client, push } = fakeClient(
      officeHandler([{ ...agent("a"), persona: "Old" }]),
    );
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({
      type: "agent.definition.changed",
      agent: { ...agent("a"), persona: "New" },
    });
    expect(state().agents[0]?.persona).toBe("New");
    push({ type: "agent.definition.changed", agent: agent("a") });
    expect(state().agents[0]?.persona).toBeNull();
  });

  describe("the briefing of the open agent", () => {
    const BRIEFED = {
      state: "briefed",
      text: "You are Agent a.",
      way: "typed",
      given_at: 5,
      reason: null,
      cut_parts: [],
      current_text: null,
      delivery: null,
      note_text: null,
      noted_at: null,
    };

    function briefingHandler(answers: unknown[]): Handler {
      return (kind, fields) =>
        kind === "agent.briefing.get"
          ? answers.shift()
          : officeHandler([agent("a")])(kind, fields);
    }

    test("selecting an agent loads its briefing", async () => {
      const { client, requests } = fakeClient(briefingHandler([BRIEFED]));
      const { controller, state } = observe(client);
      await controller.load();
      controller.select("a");
      expect(state().details?.briefing.phase).toBe("loading");
      await settle();

      expect(state().details?.briefing.phase).toBe("ready");
      expect(state().details?.briefing.view?.text).toBe("You are Agent a.");
      expect(
        requests.find((request) => request.kind === "agent.briefing.get")
          ?.fields,
      ).toEqual({ agent_id: "a" });
    });

    test("a briefing event reads it again and keeps the shown one meanwhile", async () => {
      const { client, push } = fakeClient(
        briefingHandler([BRIEFED, { ...BRIEFED, text: "new" }]),
      );
      const { controller, state } = observe(client);
      await controller.watch();
      await controller.load();
      controller.select("a");
      await settle();

      push({ type: "agent.briefing.changed", agent_id: "a" });
      expect(state().details?.briefing.view?.text).toBe("You are Agent a.");
      await settle();

      expect(state().details?.briefing.view?.text).toBe("new");
    });

    test("a definition change of the open agent reads the briefing again", async () => {
      const { client, push } = fakeClient(
        briefingHandler([
          BRIEFED,
          { ...BRIEFED, text: "with the new persona" },
        ]),
      );
      const { controller, state } = observe(client);
      await controller.watch();
      await controller.load();
      controller.select("a");
      await settle();

      push({
        type: "agent.definition.changed",
        agent: { ...agent("a"), persona: "New" },
      });
      await settle();

      expect(state().details?.briefing.view?.text).toBe("with the new persona");
    });

    test.each([
      { type: "hierarchy.changed", cause: "team.renamed" },
      { type: "project.changed", cause: "renamed", project_id: "p" },
      { type: "agent.definition.changed", agent: agent("b") },
    ])(
      "$type can change what the briefing of a never briefed agent names, so it is read again",
      async (event) => {
        const NEVER_BRIEFED = { ...BRIEFED, state: "never_briefed", way: null };
        const { client, push } = fakeClient(
          briefingHandler([
            NEVER_BRIEFED,
            { ...NEVER_BRIEFED, text: "Your team is Web." },
          ]),
        );
        const { controller, state } = observe(client);
        await controller.watch();
        await controller.load();
        controller.select("a");
        await settle();

        push(event);
        expect(state().details?.briefing.view?.text).toBe("You are Agent a.");
        await settle();

        expect(state().details?.briefing.view?.text).toBe("Your team is Web.");
      },
    );

    test("a change of the tree reads no briefing while no agent is open", async () => {
      const { client, push, requests } = fakeClient(briefingHandler([]));
      const { controller } = observe(client);
      await controller.watch();
      await controller.load();

      push({ type: "hierarchy.changed", cause: "team.renamed" });
      await settle();

      expect(requests.map((request) => request.kind)).not.toContain(
        "agent.briefing.get",
      );
    });

    test("an event for another agent reads nothing", async () => {
      const { client, push, requests } = fakeClient(briefingHandler([BRIEFED]));
      const { controller } = observe(client);
      await controller.watch();
      await controller.load();
      controller.select("a");
      await settle();

      push({ type: "agent.briefing.changed", agent_id: "b" });
      await settle();

      expect(
        requests.filter((request) => request.kind === "agent.briefing.get"),
      ).toHaveLength(1);
    });

    test("a failed read shows the failure, and Retry reads it again", async () => {
      const failing: Handler = (kind, fields) => {
        if (kind === "agent.briefing.get" && !hasRetried) {
          throw new CoreRequestError("failed", "the office is busy");
        }
        return briefingHandler([BRIEFED])(kind, fields);
      };
      let hasRetried = false;
      const { client } = fakeClient(failing);
      const { controller, state } = observe(client);
      await controller.load();
      controller.select("a");
      await settle();

      expect(state().details?.briefing.phase).toBe("failed");
      expect(state().details?.briefing.failure).toBe("the office is busy");
      expect(state().details?.phase).toBe("ready");

      hasRetried = true;
      controller.retryBriefing();
      expect(state().details?.briefing.phase).toBe("loading");
      await settle();

      expect(state().details?.briefing.phase).toBe("ready");
    });

    test("an answer of another shape is a failed read", async () => {
      const { client } = fakeClient(briefingHandler([{ state: "other" }]));
      const { controller, state } = observe(client);
      await controller.load();
      controller.select("a");
      await settle();

      expect(state().details?.briefing.phase).toBe("failed");
    });
  });
});

describe("office controller system prompt (0079)", () => {
  const PROMPT_KINDS = [
    "agent.system_prompt.get",
    "agent.system_prompt.set",
    "agent.system_prompt.restore",
    "agent.expert_mode.set",
  ];

  function promptView(text: string, changes = {}): SystemPromptView {
    return {
      agent_id: "a",
      text,
      source: "default",
      length: text.length,
      max_length: 4000,
      is_expert_mode: false,
      can_restore: false,
      ...changes,
    };
  }

  /** Answers each system prompt request with the next answer; an error is thrown. */
  async function openPrompt(answers: unknown[]) {
    const fake = fakeClient((kind, fields) => {
      if (!PROMPT_KINDS.includes(kind))
        return officeHandler([agent("a"), agent("b")])(kind, fields);
      const answer = answers.shift();
      if (answer instanceof Error) throw answer;
      return answer;
    });
    const { controller, state } = observe(fake.client);
    await controller.watch();
    await controller.load();
    controller.select("a");
    await settle();
    const prompt = () => state().details?.systemPrompt ?? null;
    const sent = () =>
      fake.requests.filter(({ kind }) => PROMPT_KINDS.includes(kind));
    return { controller, push: fake.push, prompt, sent };
  }

  test("nothing is read until the field group asks", async () => {
    const { controller, push, prompt, sent } = await openPrompt([
      promptView("Default."),
    ]);
    push({ type: "agent.system_prompt.changed", agent_id: "a" });
    await settle();
    expect(prompt()).toBeNull();
    expect(sent()).toEqual([]);

    controller.loadSystemPrompt("a");
    expect(prompt()?.phase).toBe("loading");
    await settle();
    expect(prompt()).toEqual({
      phase: "ready",
      failure: null,
      view: promptView("Default."),
    });
  });

  test("both events read it again and keep the shown text meanwhile", async () => {
    const { controller, push, prompt } = await openPrompt([
      promptView("First."),
      promptView("Second."),
      promptView("Third."),
    ]);
    controller.loadSystemPrompt("a");
    await settle();

    push({ type: "agent.system_prompt.changed", agent_id: "a" });
    expect(prompt()?.view?.text).toBe("First.");
    await settle();
    expect(prompt()?.view?.text).toBe("Second.");

    push({ type: "agent.briefing.changed", agent_id: "a" });
    await settle();
    expect(prompt()?.view?.text).toBe("Third.");
  });

  test("an event of another agent reads nothing", async () => {
    const { controller, push, sent } = await openPrompt([promptView("Mine.")]);
    controller.loadSystemPrompt("a");
    await settle();
    push({ type: "agent.system_prompt.changed", agent_id: "b" });
    await settle();
    expect(sent()).toHaveLength(1);
  });

  test("each change sends its request and shows the answer", async () => {
    const { controller, prompt, sent } = await openPrompt([
      promptView("Default."),
      promptView("Default.", { is_expert_mode: true }),
      promptView("Mine.", { is_expert_mode: true, source: "custom" }),
      promptView("Default.", { is_expert_mode: true }),
    ]);
    controller.loadSystemPrompt("a");
    await settle();

    expect(await controller.setExpertMode("a", true)).toBeNull();
    expect(prompt()?.view?.is_expert_mode).toBe(true);
    expect(await controller.saveSystemPrompt("a", "Mine.")).toBeNull();
    expect(prompt()?.view?.source).toBe("custom");
    expect(await controller.restoreSystemPrompt("a")).toBeNull();
    expect(prompt()?.view?.text).toBe("Default.");
    expect(sent().slice(1)).toEqual([
      { kind: "agent.expert_mode.set", fields: { agent_id: "a", is_on: true } },
      {
        kind: "agent.system_prompt.set",
        fields: { agent_id: "a", text: "Mine." },
      },
      { kind: "agent.system_prompt.restore", fields: { agent_id: "a" } },
    ]);
  });

  test("a refused change names the reason and keeps the earlier text", async () => {
    const reason = "Expert mode is off for this agent";
    const { controller, prompt } = await openPrompt([
      promptView("Kept."),
      new CoreRequestError("refused", reason),
    ]);
    controller.loadSystemPrompt("a");
    await settle();

    expect(await controller.saveSystemPrompt("a", "New.")).toBe(reason);
    expect(prompt()?.view?.text).toBe("Kept.");
  });

  test("an answer that a save overtook does not bring the old text back", async () => {
    let answerRead: (view: SystemPromptView) => void = () => {};
    const { controller, push, prompt } = await openPrompt([
      promptView("Old."),
      new Promise((resolve) => (answerRead = resolve)),
      promptView("Saved."),
    ]);
    controller.loadSystemPrompt("a");
    await settle();
    push({ type: "agent.briefing.changed", agent_id: "a" });

    await controller.saveSystemPrompt("a", "Saved.");
    answerRead(promptView("Old."));
    await settle();

    expect(prompt()?.view?.text).toBe("Saved.");
  });

  test("the answer of a change to an agent that is no longer open does not drop the read of the open one", async () => {
    let answerChange: (view: SystemPromptView) => void = () => {};
    let answerRead: (view: SystemPromptView) => void = () => {};
    const { controller, prompt } = await openPrompt([
      promptView("Of a."),
      new Promise((resolve) => (answerChange = resolve)),
      new Promise((resolve) => (answerRead = resolve)),
    ]);
    controller.loadSystemPrompt("a");
    await settle();
    const change = controller.setExpertMode("a", true);
    controller.select("b");
    controller.loadSystemPrompt("b");

    answerChange(promptView("Of a.", { is_expert_mode: true }));
    await change;
    expect(prompt()?.phase).toBe("loading");
    answerRead(promptView("Of b.", { agent_id: "b" }));
    await settle();

    expect(prompt()?.view?.text).toBe("Of b.");
  });

  test("a failed read keeps the earlier view and sets the error, and a retry reads again", async () => {
    const { controller, push, prompt } = await openPrompt([
      promptView("Shown."),
      new CoreRequestError("failed", "the office is busy"),
      promptView("Shown again."),
    ]);
    controller.loadSystemPrompt("a");
    await settle();
    push({ type: "agent.system_prompt.changed", agent_id: "a" });
    await settle();
    expect(prompt()).toEqual({
      phase: "failed",
      failure: "the office is busy",
      view: promptView("Shown."),
    });

    controller.loadSystemPrompt("a");
    await settle();
    expect(prompt()?.view?.text).toBe("Shown again.");
  });
});

describe("office controller keep awake (0088)", () => {
  const WAIT = {
    state: "retry_wait" as const,
    short_runs: 1,
    next_start_at: 9000,
    hold_reason: null,
  };

  test("a keep_awake.changed event patches the state and keeps the rest", async () => {
    const working = { ...agent("a", "working"), last_line: "building" };
    const { client, push } = fakeClient(officeHandler([working]));
    const { controller, state } = observe(client);
    await controller.watch();
    await controller.load();

    push({ type: "keep_awake.changed", agent_id: "a", keep_awake_state: WAIT });

    expect(state().agents[0]?.keep_awake_state).toEqual(WAIT);
    expect(state().agents[0]?.last_line).toBe("building");

    push({ type: "keep_awake.changed", agent_id: "a", keep_awake_state: null });

    expect(state().agents[0]?.keep_awake_state).toBeNull();
  });

  test("setKeepAwake sends the choice and shows the answer's switch and state", async () => {
    const answer = {
      ...agent("a", "working"),
      keep_awake: true,
      keep_awake_state: WAIT,
    };
    const { client, requests } = fakeClient((kind, fields) =>
      kind === "agent.keep_awake.set"
        ? answer
        : officeHandler([agent("a", "working")])(kind, fields),
    );
    const { controller, state } = observe(client);
    await controller.load();

    await controller.setKeepAwake("a", true);

    expect(requests.at(-1)).toEqual({
      kind: "agent.keep_awake.set",
      fields: { agent_id: "a", on: true },
    });
    expect(state().agents[0]?.keep_awake).toBe(true);
    expect(state().agents[0]?.keep_awake_state).toEqual(WAIT);
  });

  test("a refusal comes back as text and keeps the switch", async () => {
    const { client } = fakeClient((kind, fields) => {
      if (kind === "agent.keep_awake.set") {
        throw new CoreRequestError("invalid", "only a CEO has the switch");
      }
      return officeHandler([{ ...agent("a", "working"), keep_awake: true }])(
        kind,
        fields,
      );
    });
    const { controller, state } = observe(client);
    await controller.load();

    const failure = await controller.setKeepAwake("a", false);

    expect(state().agents[0]?.keep_awake).toBe(true);
    expect(failure).toContain("only a CEO has the switch");
  });
});
