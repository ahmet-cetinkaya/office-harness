// SPDX-License-Identifier: AGPL-3.0-or-later

import { afterEach, beforeEach, describe, expect, jest, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import {
  CHANGE_TIMEOUT_MS,
  NOT_CONFIRMED,
  createBoardService,
} from "./board-service";

/** 0028/SC-001: the revert and the notice show within 2 seconds. */
const SPEC_LIMIT_MS = 2000;

function silentClient(): CoreClient {
  return { sendRequest: () => new Promise(() => {}) } as unknown as CoreClient;
}

describe("board service not-confirmed timer", () => {
  beforeEach(() => jest.useFakeTimers());
  afterEach(() => jest.useRealTimers());

  test("the timer is shorter than the 2 seconds of the spec", () => {
    expect(CHANGE_TIMEOUT_MS).toBeLessThan(SPEC_LIMIT_MS);
  });

  test("a move with no answer is not confirmed before the 2 seconds are over", async () => {
    const service = createBoardService(silentClient());
    const outcome = service.move("c1", "doing", 1).then(
      () => "answered",
      (rejection: { code: string }) => rejection.code,
    );

    jest.advanceTimersByTime(CHANGE_TIMEOUT_MS - 1);
    expect(await Promise.race([outcome, "waiting"])).toBe("waiting");
    jest.advanceTimersByTime(1);
    expect(await outcome).toBe(NOT_CONFIRMED);
  });
});
