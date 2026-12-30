// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  fieldFailures,
  reasonText,
  toCoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import type {
  MeaningOverview,
  ModelProgram,
  PickedModel,
  Reach,
} from "../models/meaning";

export interface MeaningSnapshot {
  /** Null until the first answer of the office. */
  overview: MeaningOverview | null;
  /** Why the office did not say it, or null. */
  failure: string | null;
}

/** What a request came to. A refusal names the field that it is about. */
export type MeaningResult<Answer> =
  | { kind: "done"; answer: Answer }
  | {
      kind: "refused";
      field: string | null;
      message: string;
      /** What the address reaches now, when the person must confirm that. */
      reach: Reach | null;
    };

const EVENT_CHANGED = "memory.meaning.changed";
const EVENT_RESYNC = "client.resync";
const REQUEST_FAILED = "The request failed.";

function refusalOf(
  rejection: unknown,
): Extract<MeaningResult<never>, { kind: "refused" }> {
  const error = toCoreRequestError(rejection);
  const failing = fieldFailures(error)[0] as
    { field: string; reach?: Reach } | undefined;
  return {
    kind: "refused",
    field: failing?.field ?? null,
    message: reasonText(error) || REQUEST_FAILED,
    reach: failing?.reach ?? null,
  };
}

/** Owns the setting of the search by meaning (0120, part B). The office alone
 * reaches a model program; the window asks the office. */
export function createMeaningController(client: CoreClient) {
  const listeners = new Set<(snapshot: MeaningSnapshot) => void>();
  let snapshot: MeaningSnapshot = { overview: null, failure: null };
  // An answer to a reading is older than an event that came meanwhile.
  let newestChange = 0;

  function publish(next: MeaningSnapshot): void {
    newestChange += 1;
    snapshot = next;
    for (const listener of listeners) listener(snapshot);
  }

  async function load(): Promise<void> {
    const before = newestChange;
    try {
      const overview = (await client.sendRequest(
        "memory.meaning.get",
      )) as MeaningOverview;
      if (before === newestChange) publish({ overview, failure: null });
    } catch (rejection) {
      const failure = refusalOf(rejection).message;
      if (before === newestChange) publish({ ...snapshot, failure });
    }
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type === EVENT_RESYNC) void load();
    if (event.type !== EVENT_CHANGED) return;
    publish({
      overview: event as unknown as MeaningOverview,
      failure: null,
    });
  }

  async function ask<Answer>(
    work: () => Promise<Answer>,
  ): Promise<MeaningResult<Answer>> {
    try {
      return { kind: "done", answer: await work() };
    } catch (rejection) {
      return refusalOf(rejection);
    }
  }

  const programsAt = (fields: { address?: string }) =>
    ask(async () => {
      const answer = await client.sendRequest("memory.meaning.models", fields);
      return (answer as { programs: ModelProgram[] }).programs;
    });

  const set = (fields: Record<string, unknown>) =>
    ask(async () => {
      const overview = (await client.sendRequest(
        "memory.meaning.set",
        fields,
      )) as MeaningOverview;
      publish({ overview, failure: null });
      return overview;
    });

  return {
    load,
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Outside the desktop core there are no events; the load tells it.
      }
    },
    subscribe(listener: (snapshot: MeaningSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },
    /** The programs at the two default addresses of this computer. */
    findPrograms: () => programsAt({}),
    /** The program at an address that the person entered. */
    programsAt: (address: string) => programsAt({ address }),
    /** `confirmedReach` is what the window showed to the person. */
    switchOn: ({ address, model }: PickedModel, confirmedReach: Reach) =>
      set({ enabled: true, address, model, confirmed_reach: confirmedReach }),
    switchOff: () => set({ enabled: false }),
  };
}

export type MeaningController = ReturnType<typeof createMeaningController>;
