// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, jest, test } from "bun:test";
import { LATEST_RELEASE_API_URL } from "../models/project-links";
import {
  fetchLatestRelease,
  OFFLINE_REASON,
  RELEASE_CHECK_TIMEOUT_MS,
  TIMEOUT_REASON,
  type FetchRelease,
} from "./release-service";

function answering(response: Response): FetchRelease {
  return (() => Promise.resolve(response)) as unknown as FetchRelease;
}

function failingWith(failure: unknown): FetchRelease {
  return (() => Promise.reject(failure)) as unknown as FetchRelease;
}

const OPEN = new AbortController().signal;

describe("fetchLatestRelease", () => {
  test("asks only the releases endpoint, without credentials", async () => {
    const asked: { url: string; init: RequestInit | undefined }[] = [];
    const recording = ((url: string, init?: RequestInit) => {
      asked.push({ url, init });
      return Promise.resolve(Response.json({ tag_name: "v1.0.0" }));
    }) as unknown as FetchRelease;
    expect(await fetchLatestRelease(OPEN, recording)).toEqual({
      kind: "release",
      body: { tag_name: "v1.0.0" },
    });
    expect(asked).toHaveLength(1);
    expect(asked[0].url).toBe(LATEST_RELEASE_API_URL);
    expect(asked[0].init?.credentials).toBe("omit");
    expect(asked[0].init?.referrerPolicy).toBe("no-referrer");
  });

  test("404 means no release; another status is an HTTP error", async () => {
    expect(
      await fetchLatestRelease(
        OPEN,
        answering(new Response("", { status: 404 })),
      ),
    ).toEqual({ kind: "no-release" });
    expect(
      await fetchLatestRelease(
        OPEN,
        answering(new Response("", { status: 503 })),
      ),
    ).toEqual({ kind: "http-error", status: 503 });
  });

  test("an answer that is not JSON has no readable body", async () => {
    expect(
      await fetchLatestRelease(OPEN, answering(new Response("<html>"))),
    ).toEqual({ kind: "release", body: null });
  });

  test("a network failure is offline and a timeout says so", async () => {
    expect(
      await fetchLatestRelease(OPEN, failingWith(new TypeError("Load failed"))),
    ).toEqual({ kind: "unreachable", reason: OFFLINE_REASON });
  });

  test("no answer within the time limit is a timeout", async () => {
    jest.useFakeTimers();
    const never = ((_url: string, init?: RequestInit) =>
      new Promise((_resolve, reject) =>
        init?.signal?.addEventListener("abort", () =>
          reject(init.signal?.reason),
        ),
      )) as unknown as FetchRelease;
    const answer = fetchLatestRelease(OPEN, never);
    jest.advanceTimersByTime(RELEASE_CHECK_TIMEOUT_MS);
    jest.useRealTimers();
    expect(await answer).toEqual({
      kind: "unreachable",
      reason: TIMEOUT_REASON,
    });
  });
});
