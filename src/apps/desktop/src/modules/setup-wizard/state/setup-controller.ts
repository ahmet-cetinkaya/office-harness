// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  reasonText,
  toCoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import { DEFAULT_PRESET, isActive, type NewAgent } from "../../agent";
import { HIERARCHY_REFUSAL_LEAD } from "../../hierarchy";
import {
  allowsNext,
  cliResultText,
  type CliCheckResult,
} from "../models/cli-result";
import {
  ceoOf,
  knownProject,
  knownTeam,
  madeProject,
  type OfficeView,
} from "../models/made-things";
import {
  ceoCommandOf,
  emptySetup,
  type SetupMade,
  type SetupState,
  type SetupStep,
  type SetupValues,
} from "../models/setup-state";
import {
  firstUnfinishedStep,
  nextStep,
  previousStep,
} from "../models/setup-steps";
import { SAVE_FAILED_TEXT, type GuideSource } from "../models/setup-texts";
import { showsByItself } from "../models/show-rule";
import { createSetupService } from "../services/setup-service";

const EVENT_SETUP_CHANGED = "setup.changed";
const EVENT_TREE_CHANGED = "hierarchy.changed";
const SAVE_DELAY_MS = 400;
const REQUEST_FAILED = "The request failed.";

export interface SetupFailure {
  lead: string;
  message: string;
}

export interface SetupSnapshot {
  /** The stored state, or null until the first read answers. */
  state: SetupState | null;
  /** The reason that the state could not be read; null if none. */
  loadFailure: string | null;
  isOpen: boolean;
  isChecking: boolean;
  /** The last check and the command it was for. */
  check: { command: string; result: CliCheckResult } | null;
  /** True while Next makes something. */
  isCreating: boolean;
  /** Why the step stays; null if nothing was refused. */
  failure: SetupFailure | null;
  isSaveFailed: boolean;
  /** What the office holds, read when a step opens; null until then. */
  office: OfficeView | null;
  /** The structure setting now; null while unknown. */
  canChangeStructure: boolean | null;
  guideSource: GuideSource | null;
  announcement: string | null;
  announcementCount: number;
}

const INITIAL: SetupSnapshot = {
  state: null,
  loadFailure: null,
  isOpen: false,
  isChecking: false,
  check: null,
  isCreating: false,
  failure: null,
  isSaveFailed: false,
  office: null,
  canChangeStructure: null,
  guideSource: null,
  announcement: null,
  announcementCount: 0,
};

const hasEnded = ({ status }: SetupState): boolean =>
  status === "done" || status === "skipped";

const describe = (rejection: unknown): string =>
  reasonText(toCoreRequestError(rejection)) || REQUEST_FAILED;

/** A create that the office refused, with the words that lead its reason. */
class RefusedCreate extends Error {
  constructor(
    readonly lead: string,
    rejection: unknown,
  ) {
    super(describe(rejection));
  }
}

async function createOrRefuse<Made>(
  lead: string,
  create: () => Promise<Made>,
): Promise<Made> {
  try {
    return await create();
  } catch (rejection) {
    throw new RefusedCreate(lead, rejection);
  }
}

/** Whether Next is on in the CLI step: a good result for this command. */
export function isCliReady({ state, check }: SetupSnapshot): boolean {
  return (
    check !== null &&
    check.command === state?.values.command.trim() &&
    allowsNext(check.result)
  );
}

/**
 * Owns the first-run setup of one window: when it shows, its step and values,
 * the creates, and the state that the office keeps. `startAgent` starts the
 * CEO as any start does and shows a failure itself.
 */
export function createSetupController(
  client: CoreClient,
  startAgent: (agentId: string) => Promise<void>,
) {
  const service = createSetupService(client);
  const listeners = new Set<(snapshot: SetupSnapshot) => void>();
  let snapshot = INITIAL;
  /** The state here differs from the stored one. */
  let isDirty = false;
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let saving: Promise<void> | null = null;
  /** Rises when the person opens the setup, so an older end does not close it. */
  let openings = 0;
  /** Rises with each change here, so an older read does not undo it. */
  let changes = 0;

  function publish(change: Partial<SetupSnapshot>): void {
    snapshot = { ...snapshot, ...change };
    for (const listener of listeners) listener(snapshot);
  }

  function announce(announcement: string): void {
    publish({
      announcement,
      announcementCount: snapshot.announcementCount + 1,
    });
  }

  const current = (): SetupState => snapshot.state ?? emptySetup();

  async function saveUntilStored(): Promise<void> {
    while (isDirty) {
      isDirty = false;
      try {
        await service.saveState(current());
        if (snapshot.isSaveFailed) publish({ isSaveFailed: false });
      } catch {
        // The next change or the next connection writes again (0078 D7).
        isDirty = true;
        if (!snapshot.isSaveFailed) announce(SAVE_FAILED_TEXT);
        publish({ isSaveFailed: true });
        return;
      }
    }
  }

  /** Writes the state now, one write at a time, the newest state last. */
  function save(): Promise<void> {
    clearTimeout(saveTimer);
    saving ??= saveUntilStored().finally(() => (saving = null));
    return saving;
  }

  function change(state: Partial<SetupState>): void {
    isDirty = true;
    changes += 1;
    publish({ state: { ...current(), ...state } });
  }

  async function keepMade(made: Partial<SetupMade>): Promise<void> {
    change({ made: { ...current().made, ...made } });
    await save();
  }

  /** Reads what the step shows of the office; a failed read shows less. */
  async function readStep(): Promise<void> {
    const [office, canChangeStructure, guideSource] = await Promise.all([
      service.readOffice().catch(() => snapshot.office),
      service.canChangeStructure().catch(() => null),
      service.guideSource().catch(() => null),
    ]);
    publish({ office, canChangeStructure, guideSource });
  }

  function showStep(step: SetupStep): void {
    publish({ failure: null });
    change({ step });
    void save();
    void readStep();
  }

  function open(state: Partial<SetupState>): void {
    openings += 1;
    publish({ isOpen: true, check: null, failure: null });
    change({ ...state, status: "in_progress" });
    void save();
    void readStep();
  }

  function takeStored(stored: SetupState): void {
    clearTimeout(saveTimer);
    isDirty = false;
    publish({ state: stored, loadFailure: null });
  }

  /**
   * Follows the office: an end closes the setup here too, and an open setup
   * takes a new step and new ids but keeps the values that it holds (D2).
   */
  function follow(stored: SetupState): void {
    const held = current();
    if (hasEnded(stored) && !hasEnded(held)) {
      takeStored(stored);
      publish({ isOpen: false });
      return;
    }
    const isUntouched =
      !isDirty && (!snapshot.isOpen || held.status === "not_started");
    if (isUntouched) {
      takeStored(stored);
      return;
    }
    if (!snapshot.isOpen) return;
    const made = Object.fromEntries(
      Object.entries(held.made).map(([name, id]) => [
        name,
        stored.made[name as keyof SetupMade] ?? id,
      ]),
    ) as unknown as SetupMade;
    const step = isDirty ? held.step : stored.step;
    publish({ state: { ...held, made, step } });
    if (step !== held.step) void readStep();
  }

  async function followOffice(): Promise<void> {
    if (saving !== null) await saving;
    const openingsAtRead = openings;
    const changesAtRead = changes;
    try {
      const stored = await service.readState();
      if (openings !== openingsAtRead) return;
      // The write of a change made meanwhile sends its own event.
      if (changes !== changesAtRead && !hasEnded(stored)) return;
      follow(stored);
    } catch {
      // The next connection reads the state again.
    }
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type === EVENT_SETUP_CHANGED) void followOffice();
    // A CEO made in another window shows in the CEO step (FR-004).
    if (event.type === EVENT_TREE_CHANGED && snapshot.isOpen) void readStep();
  }

  async function makeCeo(): Promise<void> {
    const office = await service.readOffice();
    const existing = ceoOf(office);
    if (existing !== null) {
      await keepMade({ ceoId: existing.id });
      return;
    }
    const { values } = current();
    const { ceoName, folder } = values;
    const input: NewAgent = {
      name: ceoName.trim(),
      command: ceoCommandOf(values).trim(),
    };
    if (folder.trim() !== "") input.working_folder = folder.trim();
    const created = await createOrRefuse("The CEO was not created.", () =>
      service.createCeo(input),
    );
    await keepMade({ ceoId: (created as { id: string }).id });
    announce(`${input.name} was created.`);
  }

  async function makeProject(office: OfficeView): Promise<string> {
    const { values, made } = current();
    const existing = knownProject(office, values, made);
    if (existing !== null) {
      await keepMade({ projectId: existing.id });
      return existing.id;
    }
    const name = values.projectName.trim();
    const created = await createOrRefuse("The project was not created.", () =>
      service.createProject({ name, folder: values.projectFolder.trim() }),
    );
    await keepMade({ projectId: created.id });
    announce(`Project ${name} was created.`);
    return created.id;
  }

  async function makeTeam(
    office: OfficeView,
    projectId: string,
  ): Promise<void> {
    const { values, made } = current();
    const existing = knownTeam(office, projectId, values, made);
    if (existing !== null) {
      await keepMade({ teamId: existing.id });
      return;
    }
    const name = values.teamName.trim();
    const teamId = await createOrRefuse(HIERARCHY_REFUSAL_LEAD, () =>
      service.createTeam({ name, project_id: projectId }),
    );
    await keepMade({ teamId });
    announce(`Team ${name} was created.`);
  }

  async function makeProjectAndTeam(): Promise<void> {
    const { values, made } = current();
    const office = await service.readOffice();
    const isProjectWanted =
      `${values.projectName}${values.projectFolder}`.trim() !== "" ||
      madeProject(office, made) !== null;
    if (!isProjectWanted) return;
    const projectId = await makeProject(office);
    const isTeamWanted = values.teamName.trim() !== "";
    // A skip while the project was made leaves the team unmade (FR-008).
    if (isTeamWanted && snapshot.isOpen) await makeTeam(office, projectId);
  }

  /** Runs the creates of a step once; a refusal keeps the step (FR-005). */
  async function makeThenGoOn(make: () => Promise<void>): Promise<void> {
    if (snapshot.isCreating) return;
    const { step } = current();
    publish({ isCreating: true, failure: null });
    try {
      await make();
      publish({ isCreating: false });
      if (snapshot.isOpen && current().step === step) showStep(nextStep(step));
    } catch (rejection) {
      const lead =
        rejection instanceof RefusedCreate
          ? rejection.lead
          : "The office did not answer.";
      const message =
        rejection instanceof RefusedCreate
          ? rejection.message
          : describe(rejection);
      publish({ isCreating: false, failure: { lead, message } });
      // What was made before the refusal shows as made.
      void readStep();
    }
  }

  async function end(status: "skipped" | "done"): Promise<void> {
    change({ status });
    publish({ isOpen: false });
    await save();
  }

  return {
    get snapshot(): SetupSnapshot {
      return snapshot;
    },

    /** Calls back on each change, starting with the current snapshot. */
    subscribe(listener: (snapshot: SetupSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },

    /** Listens for the server's events. Call it once. */
    async watch(): Promise<void> {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // The office store says that live updates are off.
      }
    },

    /**
     * Reads the setup on each new connection and shows it by the rule of
     * FR-001. A setup that is open keeps its step and values, and a write
     * that failed is sent again (0078 D7).
     */
    async connect(): Promise<void> {
      try {
        const stored = await service.readState();
        follow(stored);
        if (isDirty) await save();
        if (snapshot.isOpen) {
          await readStep();
          return;
        }
        const { status } = current();
        const isEmpty =
          status === "not_started" && (await service.isOfficeEmpty());
        if (!showsByItself(status, isEmpty ? "empty" : "in_use")) return;
        await readStep();
        // Another window can end the setup during these reads (FR-009).
        follow(await service.readState());
        if (!hasEnded(current())) publish({ isOpen: true });
      } catch (rejection) {
        publish({ loadFailure: describe(rejection) });
      }
    },

    /** The action of the Setup guide card, by the state (FR-010). */
    openFromCard(): void {
      const state = current();
      if (state.status === "not_started") {
        openings += 1;
        publish({ isOpen: true, failure: null });
      } else if (state.status === "done") open(emptySetup());
      else open({ step: firstUnfinishedStep(state) });
    },

    /** "Start setup" of the welcome. */
    start(): void {
      const { values } = current();
      const command = values.command || (DEFAULT_PRESET.program ?? "");
      open({ step: "cli", values: { ...values, command } });
    },

    changeValues(values: Partial<SetupValues>): void {
      const held = current().values;
      // The CEO starts again from a new command of the CLI step (0078/FR-004).
      const isNewCommand =
        values.command !== undefined && values.command !== held.command;
      const reset = isNewCommand ? { ceoCommand: "" } : {};
      change({ values: { ...held, ...values, ...reset } });
      clearTimeout(saveTimer);
      saveTimer = setTimeout(() => void save(), SAVE_DELAY_MS);
    },

    /** Checks the chosen command; one check runs at a time (FR-003). */
    async check(): Promise<void> {
      if (snapshot.isChecking) return;
      const command = current().values.command.trim();
      publish({ isChecking: true, check: null, failure: null });
      try {
        const result = await service.checkCli(command);
        publish({ isChecking: false, check: { command, result } });
        if (command !== current().values.command.trim()) return;
        const { title, detail } = cliResultText(result);
        announce(detail === null ? title : `${title}. ${detail}`);
      } catch (rejection) {
        publish({
          isChecking: false,
          failure: {
            lead: "The check did not run.",
            message: describe(rejection),
          },
        });
      }
    },

    /** Speaks a text of a step in the live region of the setup. */
    announce,

    back: (): void => showStep(previousStep(current().step)),

    async next(): Promise<void> {
      const { step } = current();
      if (step === "ceo") await makeThenGoOn(makeCeo);
      else if (step === "project") await makeThenGoOn(makeProjectAndTeam);
      else if (step !== "cli" || isCliReady(snapshot)) showStep(nextStep(step));
    },

    /** "Skip this step" of the project and team step: makes nothing. */
    skipStep: (): void => showStep(nextStep(current().step)),

    skipSetup: (): Promise<void> => end("skipped"),

    /** Ends the setup first and then starts the CEO, when chosen (0078 D6). */
    async finish(): Promise<void> {
      const { made, values } = current();
      const ceo = snapshot.office === null ? null : ceoOf(snapshot.office);
      const ceoId = ceo?.id ?? made.ceoId;
      await end("done");
      const isRunning = ceo !== null && isActive(ceo.status);
      if (values.startCeo && ceoId !== null && !isRunning)
        await startAgent(ceoId);
    },
  };
}

export type SetupController = ReturnType<typeof createSetupController>;
