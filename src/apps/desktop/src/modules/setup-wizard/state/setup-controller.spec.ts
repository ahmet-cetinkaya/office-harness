// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import {
  emptySetup,
  readSetupState,
  SETUP_STATE_KEY,
  SETUP_STEPS,
  writeSetupState,
  type SetupState,
} from "../models/setup-state";
import { createSetupController } from "./setup-controller";

type Fields = Record<string, unknown>;
type Row = { id: string; name: string } & Fields;

const FOLDER = "/work";
const SAVE_DELAY_MS = 400;

const settle = (ms = 0) => new Promise((resolve) => setTimeout(resolve, ms));

/** An office that keeps what the setup makes, and echoes each stored state. */
function fakeOffice(stored = "") {
  const office = {
    settings: {
      [SETUP_STATE_KEY]: stored,
      agents_change_structure: "on",
    } as Record<string, string>,
    agents: [] as Row[],
    archived: [] as Row[],
    projects: [] as Row[],
    ceo: null as Fields | null,
    teams: [] as Fields[],
    requests: [] as string[],
    /** The next request of a kind is refused with this reason. */
    refusals: {} as Record<string, string>,
    /** Holds the answer of a request kind until its promise resolves. */
    gates: {} as Record<string, Promise<void>>,
    checkOutcome: "signed_in",
    emit: (() => {}) as (event: ServerEvent) => void,
  };
  let nextId = 1;
  const add = (rows: Row[], fields: Fields): Row => {
    const row = { status: "stopped", ...fields, id: `id-${nextId++}` } as never;
    rows.push(row);
    return row;
  };

  function answer(kind: string, fields: Fields): unknown {
    switch (kind) {
      case "settings.get":
        return { value: office.settings[String(fields.key)] };
      case "settings.set":
        office.settings[String(fields.key)] = String(fields.value);
        office.emit({ type: "setup.changed" });
        return {};
      case "agent.list":
        return office.agents;
      case "agent.list_archived":
        return office.archived;
      case "project.list":
        return office.projects;
      case "hierarchy.tree":
        return { ceo: office.ceo, teams: office.teams, unassigned: [] };
      case "ceo_guide.get":
        return { source: "default" };
      case "agent.cli_check":
        return { outcome: office.checkOutcome, program: "claude" };
      case "agent.create": {
        const agent = add(office.agents, fields);
        office.ceo = { id: agent.id, role: "ceo" };
        return agent;
      }
      case "project.create":
        return add(office.projects, fields);
      case "team.create": {
        const team = {
          ...fields,
          id: `id-${nextId++}`,
          created_at: 1,
          lead: null,
          members: [],
        };
        office.teams.push(team);
        return { id: team.id, name: fields.name, lead: null };
      }
      default:
        throw new Error(`unexpected request ${kind}`);
    }
  }

  const client = {
    watchEvents: async (onEvent: (event: ServerEvent) => void) => {
      office.emit = onEvent;
    },
    sendRequest: async (kind: string, fields: Fields = {}) => {
      office.requests.push(kind);
      const refusal = office.refusals[kind];
      if (refusal !== undefined) {
        delete office.refusals[kind];
        throw new CoreRequestError("invalid", refusal);
      }
      const result = structuredClone(answer(kind, fields));
      await office.gates[kind];
      return result;
    },
  } as unknown as CoreClient;
  return { office, client };
}

const storedOf = (office: { settings: Record<string, string> }): SetupState =>
  readSetupState(office.settings[SETUP_STATE_KEY]);

const setupAt = (change: Partial<SetupState>): string =>
  writeSetupState({ ...emptySetup(), status: "in_progress", ...change });

async function connected(stored = "", prepare?: (office: never) => void) {
  const { office, client } = fakeOffice(stored);
  prepare?.(office as never);
  const started: string[] = [];
  const controller = createSetupController(client, async (agentId) => {
    started.push(agentId);
  });
  await controller.watch();
  await controller.connect();
  return { office, client, controller, started };
}

type Setup = Awaited<ReturnType<typeof connected>>;

const VALUES = { ...emptySetup().values, command: "claude", folder: FOLDER };

async function atProjectStep(): Promise<Setup> {
  const setup = await connected(setupAt({ step: "ceo", values: VALUES }));
  await setup.controller.next();
  setup.controller.changeValues({
    projectName: "Site",
    projectFolder: "/site",
    teamName: "Web",
  });
  return setup;
}

const stepOf = ({ controller }: Setup) => controller.snapshot.state?.step;
const countOf = ({ office }: Setup, kind: string) =>
  office.requests.filter((request) => request === kind).length;

describe("when the setup shows", () => {
  test("a new, empty office shows the welcome and stores nothing", async () => {
    const { controller, office } = await connected();
    expect(controller.snapshot.isOpen).toBe(true);
    expect(controller.snapshot.state?.step).toBe("welcome");
    expect(office.requests).not.toContain("settings.set");
  });

  test("an archived agent, a done, and a skipped setup do not show it", async () => {
    const withArchive = await connected("", (office: { archived: Row[] }) =>
      office.archived.push({ id: "a", name: "A", archive: {} }),
    );
    const done = await connected(setupAt({ status: "done" }));
    const skipped = await connected(setupAt({ status: "skipped" }));
    for (const { controller } of [withArchive, done, skipped])
      expect(controller.snapshot.isOpen).toBe(false);
  });

  test("a setup that another window ends during the first reads does not show", async () => {
    for (const start of ["", setupAt({ step: "ceo" })]) {
      for (const status of ["done", "skipped"] as const) {
        const { office, client } = fakeOffice(start);
        let release = () => {};
        office.gates["hierarchy.tree"] = new Promise(
          (resolve) => (release = resolve),
        );
        const controller = createSetupController(client, async () => {});
        const connecting = controller.connect();
        await settle();
        office.settings[SETUP_STATE_KEY] = setupAt({ status });
        release();
        await connecting;
        expect(controller.snapshot.isOpen).toBe(false);
        expect(controller.snapshot.state?.status).toBe(status);
      }
    }
  });

  test("a setup in progress opens at its step with its values", async () => {
    const { controller } = await connected(
      setupAt({ step: "ceo", values: VALUES }),
    );
    expect(controller.snapshot.isOpen).toBe(true);
    expect(controller.snapshot.state).toMatchObject({
      step: "ceo",
      values: VALUES,
    });
  });
});

describe("the CLI step", () => {
  test("Next goes on only after a good check of the same command", async () => {
    const setup = await connected();
    const { controller, office } = setup;
    controller.start();
    expect(controller.snapshot.state?.values.command).toBe("claude");

    await controller.next();
    expect(stepOf(setup)).toBe("cli");

    await Promise.all([controller.check(), controller.check()]);
    expect(countOf(setup, "agent.cli_check")).toBe(1);

    controller.changeValues({ command: "claude --model x" });
    await controller.next();
    expect(stepOf(setup)).toBe("cli");

    office.checkOutcome = "not_found";
    await controller.check();
    await controller.next();
    expect(stepOf(setup)).toBe("cli");

    office.checkOutcome = "cannot_check";
    await controller.check();
    await controller.next();
    expect(stepOf(setup)).toBe("ceo");
  });
});

describe("the creates", () => {
  test("make the CEO, the project, and the team in order, and start the CEO after done", async () => {
    const setup = await atProjectStep();
    const { controller, office, started } = setup;
    await controller.next();
    expect(stepOf(setup)).toBe("look");
    await controller.next();
    expect(started).toEqual([]);
    await controller.finish();

    const creates = office.requests.filter((kind) => kind.endsWith(".create"));
    expect(creates).toEqual(["agent.create", "project.create", "team.create"]);
    expect(office.teams[0]).toMatchObject({
      name: "Web",
      project_id: office.projects[0].id,
    });
    expect(office.agents).toHaveLength(1);
    expect(storedOf(office)).toMatchObject({
      status: "done",
      made: {
        ceoId: office.agents[0].id,
        projectId: office.projects[0].id,
        teamId: office.teams[0].id,
      },
    });
    expect(started).toEqual([office.agents[0].id]);
  });

  test("a state that an older version stored with a lead name opens and makes no lead", async () => {
    const values = {
      ...VALUES,
      projectName: "Site",
      projectFolder: "/site",
      teamName: "Web",
      leadName: "Bo",
    };
    const made = { ceoId: "ceo", projectId: null, teamId: null, leadId: null };
    const setup = await connected(
      JSON.stringify({ state: "in_progress", step: "project", values, made }),
    );
    expect(stepOf(setup)).toBe("project");
    expect(setup.controller.snapshot.state?.values.teamName).toBe("Web");
    await setup.controller.next();
    expect(setup.office.teams).toHaveLength(1);
    expect(setup.office.agents).toHaveLength(0);
  });

  test("the CEO gets its own model, and a new command of the CLI step takes it back (0078/FR-004)", async () => {
    const values = { ...VALUES, command: "claude" };
    const setup = await connected(setupAt({ step: "ceo", values }));
    setup.controller.changeValues({ ceoCommand: "claude --model opus" });
    expect(setup.controller.snapshot.state?.values.command).toBe("claude");

    setup.controller.changeValues({ command: "claude" });
    expect(setup.controller.snapshot.state?.values.ceoCommand).not.toBe("");
    setup.controller.changeValues({ command: "codex" });
    expect(setup.controller.snapshot.state?.values.ceoCommand).toBe("");

    setup.controller.changeValues({ ceoCommand: "codex -m gpt-5.5" });
    await setup.controller.next();
    expect(setup.office.agents[0]).toMatchObject({
      command: "codex -m gpt-5.5",
    });
  });

  test("a refused CEO keeps the step with the reason and makes nothing", async () => {
    const setup = await connected(setupAt({ step: "ceo", values: VALUES }));
    setup.office.refusals["agent.create"] = "name CEO is already used";
    await setup.controller.next();
    expect(stepOf(setup)).toBe("ceo");
    expect(setup.controller.snapshot.failure).toEqual({
      lead: "The CEO was not created.",
      message: "name CEO is already used",
    });
    expect(storedOf(setup.office).made.ceoId).toBeNull();
  });

  test("a refused team keeps the project, which the next try does not make again", async () => {
    const setup = await atProjectStep();
    setup.office.refusals["team.create"] = "a team named Web already exists";
    await setup.controller.next();
    expect(stepOf(setup)).toBe("project");
    await setup.controller.next();
    expect(stepOf(setup)).toBe("look");
    expect(countOf(setup, "project.create")).toBe(1);
    expect(setup.office.teams).toHaveLength(1);
  });

  test("a lost write of the ids makes nothing twice (SC-005)", async () => {
    const first = await atProjectStep();
    await first.controller.next();
    const lost = setupAt({
      step: "ceo",
      values: first.controller.snapshot.state?.values,
    });
    first.office.settings[SETUP_STATE_KEY] = lost;

    const again = createSetupController(first.client, async () => {});
    await again.connect();
    await again.next();
    await again.next();

    expect(again.snapshot.state?.step).toBe("look");
    expect(first.office.agents).toHaveLength(1);
    expect(first.office.projects).toHaveLength(1);
    expect(first.office.teams).toHaveLength(1);
  });

  test("Skip this step, and Next with nothing entered, make nothing", async () => {
    for (const act of ["skipStep", "next"] as const) {
      const setup = await connected(setupAt({ step: "project" }));
      await setup.controller[act]();
      expect(stepOf(setup)).toBe("look");
      expect(countOf(setup, "project.create")).toBe(0);
    }
  });

  test("a second Next while the first one runs makes nothing more", async () => {
    const setup = await connected(setupAt({ step: "ceo", values: VALUES }));
    await Promise.all([setup.controller.next(), setup.controller.next()]);
    expect(setup.office.agents).toHaveLength(1);
    expect(stepOf(setup)).toBe("project");
  });

  test("a skip while the project is made keeps it and makes no team", async () => {
    const setup = await atProjectStep();
    let release = () => {};
    setup.office.gates["project.create"] = new Promise(
      (resolve) => (release = resolve),
    );
    const next = setup.controller.next();
    await settle();
    await setup.controller.skipSetup();
    release();
    await next;
    expect(setup.office.teams).toHaveLength(0);
    expect(storedOf(setup.office)).toMatchObject({
      status: "skipped",
      made: { projectId: setup.office.projects[0].id },
    });
  });
});

describe("the end", () => {
  test("Skip setup on each of the 6 screens keeps the values and starts nothing (SC-006)", async () => {
    for (const step of SETUP_STEPS) {
      const { controller, office, started } = await connected(
        setupAt({ step, values: VALUES }),
      );
      await controller.skipSetup();
      expect(controller.snapshot.isOpen).toBe(false);
      expect(storedOf(office)).toMatchObject({
        status: "skipped",
        step,
        values: VALUES,
      });
      expect(started).toEqual([]);
    }
  });

  test("with the start choice off, or a CEO that runs, nothing is started", async () => {
    const made = { ...emptySetup().made, ceoId: "ceo" };
    const values = { ...VALUES, startCeo: false };
    const off = await connected(setupAt({ step: "done", made, values }));
    await off.controller.finish();
    const running = await connected(
      setupAt({ step: "done", made, values: VALUES }),
      (office: { agents: Row[]; ceo: Fields }) => {
        office.agents.push({ id: "ceo", name: "Ada", status: "working" });
        office.ceo = { id: "ceo", role: "ceo" };
      },
    );
    await running.controller.finish();
    expect([...off.started, ...running.started]).toEqual([]);
  });
});

describe("the state that the office keeps", () => {
  test("is written once the person stops typing", async () => {
    const { controller, office } = await connected(setupAt({ step: "ceo" }));
    const before = office.requests.length;
    controller.changeValues({ ceoName: "A" });
    controller.changeValues({ ceoName: "Ad" });
    expect(office.requests).toHaveLength(before);
    await settle(SAVE_DELAY_MS + 50);
    expect(storedOf(office).values.ceoName).toBe("Ad");
    const writes = office.requests.filter((kind) => kind === "settings.set");
    expect(writes).toHaveLength(1);
  });

  test("keys typed while a write is on its way stay in the field", async () => {
    const setup = await connected(setupAt({ step: "ceo" }));
    const { controller, office } = setup;
    let release = () => {};
    office.gates["settings.set"] = new Promise(
      (resolve) => (release = resolve),
    );
    controller.changeValues({ ceoName: "A" });
    await settle(SAVE_DELAY_MS + 50);
    controller.changeValues({ ceoName: "Ada" });
    release();
    await settle(SAVE_DELAY_MS + 50);
    expect(controller.snapshot.state?.values.ceoName).toBe("Ada");
    expect(storedOf(office).values.ceoName).toBe("Ada");
  });

  test("a step taken while an older state is read is not undone", async () => {
    const setup = await connected(setupAt({ step: "project" }));
    const { controller, office } = setup;
    let release = () => {};
    office.gates["settings.get"] = new Promise(
      (resolve) => (release = resolve),
    );
    office.emit({ type: "setup.changed" });
    await settle();
    controller.skipStep();
    release();
    await settle();
    expect(stepOf(setup)).toBe("look");
  });

  test("a failed write says so, does not block, and is sent again on the next connection", async () => {
    const setup = await connected(setupAt({ step: "project" }));
    setup.office.refusals["settings.set"] = "busy";
    setup.controller.skipStep();
    await settle();
    expect(setup.controller.snapshot.isSaveFailed).toBe(true);
    expect(stepOf(setup)).toBe("look");
    await setup.controller.connect();
    expect(setup.controller.snapshot.isSaveFailed).toBe(false);
    expect(storedOf(setup.office).step).toBe("look");
  });

  test("an end in another window closes this one, also with unsaved keys", async () => {
    const { controller, office } = await connected(setupAt({ step: "ceo" }));
    controller.changeValues({ ceoName: "Ada" });
    office.settings[SETUP_STATE_KEY] = setupAt({ status: "done" });
    office.emit({ type: "setup.changed" });
    await settle(SAVE_DELAY_MS + 50);
    expect(controller.snapshot.isOpen).toBe(false);
    expect(storedOf(office).status).toBe("done");
  });

  test("another window's step and ids come here, its values do not", async () => {
    const { controller, office } = await connected(
      setupAt({ step: "ceo", values: VALUES }),
    );
    office.settings[SETUP_STATE_KEY] = setupAt({
      step: "project",
      values: { ...VALUES, ceoName: "Other" },
      made: { ...emptySetup().made, ceoId: "ceo" },
    });
    office.emit({ type: "setup.changed" });
    await settle();
    expect(controller.snapshot.state).toMatchObject({
      step: "project",
      values: VALUES,
      made: { ceoId: "ceo" },
    });
  });
});

describe("the Setup guide card", () => {
  test("Continue opens the step reached and stays open after its own echo", async () => {
    const { controller, office } = await connected(
      setupAt({ status: "skipped", step: "cli" }),
    );
    controller.openFromCard();
    await settle();
    expect(controller.snapshot.isOpen).toBe(true);
    expect(storedOf(office)).toMatchObject({
      status: "in_progress",
      step: "cli",
    });
  });

  test("Run setup again starts empty, makes nothing, and finds the CEO", async () => {
    const setup = await connected(
      setupAt({ status: "done", step: "done", values: VALUES }),
      (office: { agents: Row[]; ceo: Fields }) => {
        office.agents.push({ id: "ceo", name: "Ada", status: "stopped" });
        office.ceo = { id: "ceo", role: "ceo" };
      },
    );
    setup.controller.openFromCard();
    await settle();
    expect(setup.controller.snapshot.state).toEqual({
      ...emptySetup(),
      status: "in_progress",
    });
    setup.controller.start();
    await setup.controller.check();
    await setup.controller.next();
    await setup.controller.next();
    expect(stepOf(setup)).toBe("project");
    expect(setup.controller.snapshot.state?.made.ceoId).toBe("ceo");
    expect(countOf(setup, "agent.create")).toBe(0);
  });
});
