// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import type { MeaningOverview } from "../models/meaning";
import {
  createMeaningController,
  type MeaningSnapshot,
} from "./meaning-controller";

const OFF: MeaningOverview = {
  enabled: false,
  address: null,
  program: null,
  model: null,
  reach: null,
  state: "off",
  reason: null,
  prepared: 0,
  total: 0,
  failed: 0,
  unknown_secrets: [],
};

function openController(
  answer: (kind: string) => unknown,
  changeLimitMs?: number,
) {
  const requests: [string, unknown][] = [];
  let tell: (event: ServerEvent) => void = () => {};
  const client = {
    sendRequest: async (kind: string, fields?: unknown) => {
      requests.push([kind, fields]);
      return answer(kind);
    },
    watchEvents: async (listener: (event: ServerEvent) => void) => {
      tell = listener;
    },
  } as unknown as CoreClient;
  const controller = createMeaningController(client, changeLimitMs);
  let shown: MeaningSnapshot = { overview: null, failure: null };
  controller.subscribe((next) => (shown = next));
  void controller.watch();
  return {
    controller,
    requests,
    shown: () => shown,
    tell: (event: ServerEvent) => tell(event),
  };
}

describe("the state of the search by meaning", () => {
  test("comes from the office, and an event is newer than a reading", async () => {
    let answerRead: (overview: MeaningOverview) => void = () => {};
    const { controller, shown, tell } = openController(
      () => new Promise((resolve) => (answerRead = resolve)),
    );
    const reading = controller.load();
    tell({ type: "memory.meaning.changed", ...OFF, state: "ready" });
    answerRead(OFF);
    await reading;
    expect(shown().overview?.state).toBe("ready");
  });

  test("keeps the last state when a reading fails", async () => {
    let isBroken = false;
    const { controller, shown } = openController(() => {
      if (isBroken) throw new CoreRequestError("internal", "no answer");
      return OFF;
    });
    await controller.load();
    isBroken = true;
    await controller.load();
    expect(shown()).toEqual({ overview: OFF, failure: "No answer" });
  });

  test("is read again after a change when an event came meanwhile", async () => {
    const READY: MeaningOverview = { ...OFF, enabled: true, state: "ready" };
    let answerSet: (overview: MeaningOverview) => void = () => {};
    const { controller, shown, tell } = openController((kind) =>
      kind === "memory.meaning.get"
        ? READY
        : new Promise((resolve) => (answerSet = resolve)),
    );
    const change = controller.switchOn(
      { address: "http://box:1", model: "m" },
      "this_computer",
    );
    tell({ type: "memory.meaning.changed", ...READY });
    answerSet({ ...READY, state: "preparing" });
    await change;
    expect(shown().overview?.state).toBe("ready");
  });

  test("a change that gets no answer ends at the limit, and a late answer still shows", async () => {
    let answerSet: (overview: MeaningOverview) => void = () => {};
    const { controller, shown } = openController(
      () => new Promise((resolve) => (answerSet = resolve)),
      1,
    );
    expect(await controller.switchOff()).toEqual({ kind: "unanswered" });
    answerSet(OFF);
    await Promise.resolve();
    await Promise.resolve();
    expect(shown().overview).toEqual(OFF);
  });

  test("a cancel that the office does not know is a refusal, not a failure of the window", async () => {
    const { controller, shown, requests } = openController(() => {
      throw new CoreRequestError("not_found", "unknown request");
    });
    const { kind } = await controller.cancelSwitchOn();
    expect(kind).toBe("refused");
    expect(requests).toEqual([["memory.meaning.cancel", undefined]]);
    expect(shown()).toEqual({ overview: null, failure: null });
  });

  test("a refusal starts with a capital letter and names its field and what the address reaches now", async () => {
    const { controller, shown, requests } = openController(() => {
      throw new CoreRequestError("invalid", "invalid", [
        {
          field: "address",
          rule: "confirm_needed",
          message: "a public address is not supported; use one here",
          reach: "private_network",
        },
      ]);
    });
    const result = await controller.switchOn(
      { address: "http://box:1", model: "m" },
      "this_computer",
    );
    expect(result).toEqual({
      kind: "refused",
      field: "address",
      message: "A public address is not supported; use one here",
      reach: "private_network",
    });
    expect(shown().overview).toBeNull();
    expect(requests).toEqual([
      [
        "memory.meaning.set",
        {
          enabled: true,
          address: "http://box:1",
          model: "m",
          confirmed_reach: "this_computer",
        },
      ],
    ]);
  });
});
