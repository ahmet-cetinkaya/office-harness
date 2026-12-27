// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient, ServerEvent } from "../../../core/api";
import { createMemoryController } from "./memory-controller";

/** A core that answers `memory.scopes` when the test says so. */
function fakeClient() {
  const answers: ((news: number) => void)[] = [];
  let onEvent: (event: ServerEvent) => void = () => {};
  const client = {
    watchEvents: async (callback: (event: ServerEvent) => void) => {
      onEvent = callback;
    },
    sendRequest: () =>
      new Promise((resolve) => {
        answers.push((news) =>
          resolve({
            scopes: [
              {
                scope: { kind: "team", id: "web" },
                new: news,
                changed: 0,
                waiting: 0,
              },
            ],
          }),
        );
      }),
  } as unknown as CoreClient;
  return { client, answers, push: (type: string) => onEvent({ type }) };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe("memory controller", () => {
  test("reads the numbers on load and again after a memory event", async () => {
    const { client, answers, push } = fakeClient();
    const controller = createMemoryController(client);
    const seen: (number | undefined)[] = [];
    controller.subscribe((news) => seen.push(news.get("team:web")?.new));
    await controller.watch();
    void controller.load();
    answers[0](1);
    await settle();

    push("board.changed");
    push("memory.changed");
    expect(answers).toHaveLength(2);
    answers[1](2);
    await settle();

    expect(seen).toEqual([undefined, 1, 2]);
  });

  test("an older read that ends late changes nothing", async () => {
    const { client, answers } = fakeClient();
    const controller = createMemoryController(client);
    const seen: (number | undefined)[] = [];
    controller.subscribe((news) => seen.push(news.get("team:web")?.new));
    void controller.load();
    void controller.load();
    answers[1](5);
    await settle();
    answers[0](4);
    await settle();

    expect(seen).toEqual([undefined, 5]);
  });
});
