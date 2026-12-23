// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { createCardPageStore } from "../state/card-page-state";
import { holdWindowForText, type AppWindowClose } from "./app-window-close";

function fakeWindow() {
  const said: (boolean | string)[] = [];
  let request = () => {};
  const appWindow: AppWindowClose = {
    setUnsavedText: async (value) => void said.push(value),
    confirmCloseQuestion: async () => void said.push("confirmed"),
    close: async () => void said.push("closed"),
    onCloseRequested: (onclose) => {
      request = onclose;
      return () => {};
    },
  };
  return { appWindow, said, request: () => request() };
}

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

function setUp(isSaved: boolean) {
  const store = createCardPageStore(async () =>
    isSaved
      ? { saved: true, card: { version: 2 } as never, changed: true }
      : {
          saved: false,
          problems: [],
          message: "No answer.",
          isNotConfirmed: true,
          isConflict: false,
        },
  );
  store.open({
    cardId: "c1",
    title: "Fix it",
    startsInEdit: false,
    status: "todo",
    columnIds: ["c1"],
  });
  const window = fakeWindow();
  holdWindowForText(store, window.appWindow);
  return { store, ...window };
}

describe("the window close and the typed text", () => {
  test("the shell hears each change of whether text is unsaved", () => {
    const { store, said } = setUp(true);
    store.typeComment("new", "a");
    store.typeComment("new", "ab");
    store.typeComment("new", null);

    expect(said).toEqual([false, true, false]);
  });

  test("a close asks, is confirmed, and Discard ends the window", async () => {
    const { store, said, request } = setUp(true);
    store.typeComment("new", "typed");
    request();
    await tick();
    expect(store.snapshot.question?.isClose).toBe(true);
    expect(said).toContain("confirmed");

    store.discardAndGo();
    await tick();
    expect(said.at(-1)).toBe("closed");
  });

  test("each close request is confirmed again", async () => {
    const { store, said, request } = setUp(true);
    store.typeComment("new", "typed");
    request();
    await tick();
    request();
    await tick();

    expect(said.filter((word) => word === "confirmed")).toHaveLength(2);
    expect(said).not.toContain("closed");
  });

  test("a close with a description that can be saved asks before anything is sent", async () => {
    const { store, said, request } = setUp(false);
    store.typeDescription({ version: 1, note: "" }, "typed");
    request();
    await tick();

    expect(store.snapshot.question).toMatchObject({
      parts: ["description"],
      canSaveAndGo: true,
    });
    expect(store.snapshot.saveState).toBe("unsaved");
    expect(said).not.toContain("closed");
  });
});
