// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { renderMarkdown, type RenderWorker } from "./markdown-render";

function fakeWorker(answer: ((worker: RenderWorker) => void) | null) {
  const state = { isTerminated: false };
  const worker: RenderWorker = {
    onmessage: null,
    onerror: null,
    postMessage: () => answer?.(worker),
    terminate: () => (state.isTerminated = true),
  };
  return { worker, state };
}

describe("renderMarkdown", () => {
  test("gives the document of the worker and ends it", async () => {
    const { worker, state } = fakeWorker((self) =>
      self.onmessage?.({ data: "<p>x</p>" } as MessageEvent<string>),
    );

    expect(await renderMarkdown("x", () => worker)).toBe("<p>x</p>");
    expect(state.isTerminated).toBe(true);
  });

  test("gives nothing for a failure or after the limit", async () => {
    const failing = fakeWorker((self) => self.onerror?.({} as ErrorEvent));
    const silent = fakeWorker(null);

    expect(await renderMarkdown("x", () => failing.worker)).toBeNull();
    expect(await renderMarkdown("x", () => silent.worker, 5)).toBeNull();
    expect(silent.state.isTerminated).toBe(true);
  });
});
