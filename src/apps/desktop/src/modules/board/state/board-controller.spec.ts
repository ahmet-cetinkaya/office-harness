// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import { cardsIn, type Card } from "../models/board";
import {
  FORM_CLOSE_SETTLE_MS,
  createBoardController,
} from "./board-controller";

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;

const SHORT_TIMEOUT_MS = 20;

function card(overrides: Partial<Card> = {}): Card {
  return {
    id: "c1",
    title: "Fix it",
    status: "todo",
    seq: 1,
    version: 1,
    ...overrides,
  };
}

function fakeClient(handler: Handler) {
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
  };
  const kinds = () => requests.map((request) => request.kind);
  return { client, requests, kinds, push: (e: ServerEvent) => onEvent(e) };
}

function deferred<T>() {
  let resolve: (value: T) => void = () => {};
  let reject: (reason: unknown) => void = () => {};
  const promise = new Promise<T>((done, fail) => {
    resolve = done;
    reject = fail;
  });
  return { promise, resolve, reject };
}

const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const settle = () => sleep(0);

const refusal = new CoreRequestError(
  "conflict",
  "the card changed in another window",
);

async function loaded(handler: Handler, cards: Card[] = [card()]) {
  const fake = fakeClient((kind, fields) =>
    kind === "board.list" ? { cards } : handler(kind, fields),
  );
  const controller = createBoardController(fake.client, SHORT_TIMEOUT_MS);
  await controller.watch();
  await controller.load();
  return { ...fake, controller };
}

const moved = (overrides: Partial<Card>) => ({
  card: card({ status: "doing", seq: 2, version: 2, ...overrides }),
  changed: true,
});

describe("board controller loading", () => {
  test("load reads the list; the board shows it by seq", async () => {
    const { controller } = await loaded(
      () => ({}),
      [card({ id: "b", seq: 7 }), card({ id: "a", seq: 3 })],
    );
    expect(controller.snapshot.phase).toBe("ready");
    expect(
      cardsIn(controller.snapshot.cards, "todo").map((item) => item.id),
    ).toEqual(["a", "b"]);
  });

  test("a failed first load says why; a failed reload keeps the cards", async () => {
    let isDown = true;
    const fake = fakeClient((kind) => {
      if (isDown) throw new CoreRequestError("not_connected", "no server");
      return kind === "board.list" ? { cards: [card()] } : {};
    });
    const controller = createBoardController(fake.client);
    await controller.load();
    expect(controller.snapshot.phase).toBe("failed");
    expect(controller.snapshot.failure).toBe(
      "The background server is not reachable.",
    );
    isDown = false;
    await controller.load();
    isDown = true;
    await controller.load();
    expect(controller.snapshot.phase).toBe("ready");
    expect(controller.snapshot.cards).toHaveLength(1);
  });

  test("a resync event reads the list again", async () => {
    const { kinds, push } = await loaded(() => ({}));
    push({ type: "client.resync" });
    await settle();
    expect(kinds().filter((kind) => kind === "board.list")).toHaveLength(2);
  });
});

describe("board controller events", () => {
  test("a card of a lower version is ignored; a newer one replaces", async () => {
    const { controller, push } = await loaded(
      () => ({}),
      [card({ version: 3, title: "new" })],
    );
    push({
      type: "board.card_changed",
      card: card({ version: 2, title: "old" }),
    });
    expect(controller.snapshot.cards[0].title).toBe("new");
    push({
      type: "board.card_changed",
      card: card({ version: 4, title: "newer" }),
    });
    expect(controller.snapshot.cards[0].title).toBe("newer");
  });

  test("an event from another window announces nothing", async () => {
    const { controller, push } = await loaded(() => ({}));
    push({
      type: "board.card_changed",
      card: card({ status: "done", seq: 5, version: 2 }),
    });
    expect(controller.snapshot.cards[0].status).toBe("done");
    expect(controller.snapshot.announcement).toBeNull();
    expect(controller.snapshot.notice).toBeNull();
  });
});

describe("board controller moves", () => {
  test("a move shows at once and the answer announces it", async () => {
    const answer = deferred<unknown>();
    const { controller } = await loaded(() => answer.promise);
    const sent = controller.moveCard("c1", "doing");
    expect(controller.snapshot.cards[0].status).toBe("doing");
    answer.resolve(moved({}));
    await sent;
    expect(controller.snapshot.cards[0].version).toBe(2);
    expect(controller.snapshot.announcement).toBe(
      "Fix it, moved to Doing, 1 of 1",
    );
  });

  test("the move names the version the window saw", async () => {
    const { controller, requests } = await loaded(
      () => moved({}),
      [card({ version: 4 })],
    );
    await controller.moveCard("c1", "doing");
    expect(requests.at(-1)?.fields).toEqual({
      card_id: "c1",
      status: "doing",
      expected_version: 4,
    });
  });

  test("two moves of one card at once: the second waits for the first answer and uses its version", async () => {
    const first = deferred<unknown>();
    const { controller, requests } = await loaded((_kind, fields) =>
      fields?.status === "doing"
        ? first.promise
        : moved({ status: "blocked", seq: 3, version: 3 }),
    );
    void controller.moveCard("c1", "doing");
    void controller.moveCard("c1", "blocked");
    await settle();
    expect(requests.filter((r) => r.kind === "board.move")).toHaveLength(1);
    expect(controller.snapshot.cards[0].status).toBe("blocked");

    first.resolve(moved({}));
    await settle();
    const sends = requests.filter((r) => r.kind === "board.move");
    expect(sends).toHaveLength(2);
    expect(sends[1].fields).toEqual({
      card_id: "c1",
      status: "blocked",
      expected_version: 2,
    });
    expect(controller.snapshot.cards[0]).toMatchObject({
      status: "blocked",
      version: 3,
    });
    expect(controller.snapshot.notice).toBeNull();
  });

  test("a move made while a not confirmed move is read again waits and uses the version read", async () => {
    const reload = deferred<unknown>();
    let lists = 0;
    const { client, requests } = fakeClient((kind, fields) => {
      if (kind === "board.list") {
        lists += 1;
        return lists === 1 ? { cards: [card()] } : reload.promise;
      }
      return fields?.status === "doing"
        ? new Promise(() => {})
        : moved({ status: "blocked", version: 3 });
    });
    const controller = createBoardController(client, SHORT_TIMEOUT_MS);
    await controller.load();
    void controller.moveCard("c1", "doing");
    await sleep(SHORT_TIMEOUT_MS * 1.5);
    expect(controller.snapshot.notice).toStartWith("Not confirmed");

    void controller.moveCard("c1", "blocked");
    await settle();
    const sends = () => requests.filter((r) => r.kind === "board.move");
    expect(sends()).toHaveLength(1);
    expect(controller.snapshot.hasChangesInFlight).toBe(true);

    // The first move was kept after all; the read brings its version.
    reload.resolve({ cards: [card({ status: "doing", version: 2 })] });
    await settle();
    expect(sends()).toHaveLength(2);
    expect(sends()[1].fields).toEqual({
      card_id: "c1",
      status: "blocked",
      expected_version: 2,
    });
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
    expect(controller.snapshot.cards[0]).toMatchObject({
      status: "blocked",
      version: 3,
    });
  });

  test("a move made while the read after a not confirmed move gets no answer reverts with the notice", async () => {
    let lists = 0;
    const { client, requests } = fakeClient((kind) => {
      if (kind !== "board.list") return new Promise(() => {});
      lists += 1;
      return lists === 1 ? { cards: [card()] } : new Promise(() => {});
    });
    const controller = createBoardController(client, SHORT_TIMEOUT_MS);
    await controller.load();
    void controller.moveCard("c1", "doing");
    await sleep(SHORT_TIMEOUT_MS * 1.5);
    const announcedBefore = controller.snapshot.announcementCount;

    void controller.moveCard("c1", "blocked");
    expect(controller.snapshot.cards[0].status).toBe("blocked");
    expect(controller.snapshot.hasChangesInFlight).toBe(true);
    await sleep(SHORT_TIMEOUT_MS * 3);

    expect(requests.filter((r) => r.kind === "board.move")).toHaveLength(1);
    expect(controller.snapshot.cards[0].status).toBe("todo");
    expect(controller.snapshot.announcementCount).toBeGreaterThan(
      announcedBefore,
    );
    expect(controller.snapshot.notice).toStartWith("Not confirmed");
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
  });

  test("a card has a change in flight from its move to its answer", async () => {
    const answer = deferred<unknown>();
    const { controller } = await loaded(() => answer.promise);
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
    void controller.moveCard("c1", "doing");
    expect(controller.snapshot.hasChangesInFlight).toBe(true);
    answer.resolve(moved({}));
    await settle();
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
  });

  test("a refused first move drops the queued one and reverts", async () => {
    const first = deferred<unknown>();
    const { controller, requests } = await loaded(() => first.promise);
    void controller.moveCard("c1", "doing");
    void controller.moveCard("c1", "blocked");
    first.reject(refusal);
    await settle();
    expect(requests.filter((r) => r.kind === "board.move")).toHaveLength(1);
    expect(controller.snapshot.cards[0].status).toBe("todo");
  });

  test("a refusal reverts to the old column and place, says why, and reads the board", async () => {
    const { controller, kinds } = await loaded(() => {
      throw refusal;
    }, [card({ id: "a", seq: 1 }), card({ id: "b", seq: 2 })]);
    await controller.moveCard("a", "done");
    expect(
      cardsIn(controller.snapshot.cards, "todo").map((item) => item.id),
    ).toEqual(["a", "b"]);
    expect(controller.snapshot.announcement).toBe(
      "Fix it was not moved, the card changed in another window",
    );
    expect(controller.snapshot.notice).toContain(
      "the card changed in another window",
    );
    await settle();
    expect(kinds().filter((kind) => kind === "board.list")).toHaveLength(2);
  });

  test("no answer in time reverts, says not confirmed, and reads the board", async () => {
    const { controller, kinds } = await loaded(() => new Promise(() => {}));
    await controller.moveCard("c1", "doing");
    expect(controller.snapshot.cards[0].status).toBe("todo");
    expect(controller.snapshot.notice).toStartWith("Not confirmed");
    expect(controller.snapshot.announcement).toStartWith("Not confirmed");
    await settle();
    expect(kinds().filter((kind) => kind === "board.list")).toHaveLength(2);
  });

  test("a lost connection is worded as a server that is not reachable", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError(
        "not_connected",
        "The office server is not connected.",
      );
    });
    await controller.moveCard("c1", "doing");
    expect(controller.snapshot.notice).toContain(
      "The background server is not reachable.",
    );
    expect(controller.snapshot.notice).not.toContain("not connected");
  });

  test("no answer in time says the same, with the reason that it was slow", async () => {
    const { controller } = await loaded(() => new Promise(() => {}));
    await controller.moveCard("c1", "doing");
    expect(controller.snapshot.notice).toContain(
      "The background server is not reachable: it did not answer in time.",
    );
  });

  test("two identical refusals are two announcements", async () => {
    const { controller } = await loaded(() => {
      throw refusal;
    });
    await controller.moveCard("c1", "doing");
    const first = controller.snapshot;
    await controller.moveCard("c1", "doing");
    const second = controller.snapshot;
    expect(second.announcement).toBe(first.announcement);
    expect(second.announcementCount).toBe(first.announcementCount + 1);
  });

  test("a move to the own column sends nothing and says so", async () => {
    const { controller, kinds } = await loaded(() => ({}));
    await controller.moveCard("c1", "todo");
    expect(kinds()).not.toContain("board.move");
    expect(controller.snapshot.announcement).toBe("Fix it is already in To do");
    expect(controller.snapshot.alreadyThere).toBe("Fix it is already in To do");
  });

  test("the already there text clears on the next move", async () => {
    const { controller } = await loaded(() => moved({}));
    await controller.moveCard("c1", "todo");
    await controller.moveCard("c1", "doing");
    expect(controller.snapshot.alreadyThere).toBeNull();
  });

  test("a key move past an edge sends nothing and says so", async () => {
    const { controller, kinds } = await loaded(() => ({}));
    await controller.shiftCard("c1", -1);
    expect(kinds()).not.toContain("board.move");
    expect(controller.snapshot.announcement).toBe(
      "Fix it is already in the first column",
    );
  });

  test("a key move goes to the next column", async () => {
    const { controller, requests } = await loaded(() => moved({}));
    await controller.shiftCard("c1", 1);
    expect(requests.at(-1)?.fields?.status).toBe("doing");
  });
});

describe("board controller new cards", () => {
  const draft = { title: "New", note: "n", status: "todo" as const };

  test("a new card is not shown before the answer, and is announced after", async () => {
    const answer = deferred<unknown>();
    const { controller, requests } = await loaded(() => answer.promise, []);
    const saving = controller.createCard(draft, "key-1");
    expect(controller.snapshot.cards).toHaveLength(0);
    answer.resolve({
      card: card({ id: "n", title: "New", seq: 1 }),
      repeated: false,
    });
    expect(await saving).toMatchObject({ saved: true });
    expect(controller.snapshot.cards).toHaveLength(1);
    // Spoken after the form is gone, not while it closes.
    expect(controller.snapshot.announcement).toBeNull();
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    expect(controller.snapshot.announcement).toBe("New, added to To do");
    expect(requests.at(-1)?.fields).toEqual({
      title: "New",
      note: "n",
      status: "todo",
      request_key: "key-1",
    });
  });

  test("a refusal keeps the board, returns the field problems, and announces", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError("invalid", "title blank", [
        { field: "title", rule: "blank", message: "must not be blank" },
      ]);
    }, []);
    const outcome = await controller.createCard(draft, "key-1");
    expect(outcome).toMatchObject({ saved: false, isNotConfirmed: false });
    expect(outcome.saved ? [] : outcome.problems).toHaveLength(1);
    expect(controller.snapshot.cards).toHaveLength(0);
    expect(controller.snapshot.announcement).toContain("was not added");
  });

  test("closing the view drops a pending added announcement", async () => {
    const { controller } = await loaded(
      () => ({
        card: card({ id: "n", title: "New", seq: 1 }),
        repeated: false,
      }),
      [],
    );
    await controller.createCard(draft, "key-1");
    controller.close();
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    expect(controller.snapshot.announcement).toBeNull();
  });

  test("a blank title is trimmed in the refusal text", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError("invalid", "title blank");
    }, []);
    await controller.createCard({ ...draft, title: "   " }, "key-1");
    expect(controller.snapshot.announcement).toStartWith("was not added");
  });

  test("a new card is a change in flight from its save to its answer", async () => {
    const answer = deferred<unknown>();
    const { controller } = await loaded(() => answer.promise, []);
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
    const saving = controller.createCard(draft, "key-1");
    expect(controller.snapshot.hasChangesInFlight).toBe(true);
    answer.reject(refusal);
    await saving;
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
  });

  test("no answer in time is not confirmed, with the notice and no card", async () => {
    const { controller } = await loaded(() => new Promise(() => {}), []);
    const outcome = await controller.createCard(draft, "key-1");
    expect(outcome).toMatchObject({ saved: false, isNotConfirmed: true });
    expect(controller.snapshot.cards).toHaveLength(0);
    expect(controller.snapshot.notice).toStartWith("Not confirmed");
  });
});

describe("board controller details and notice", () => {
  test("details read the note with board.get", async () => {
    const { controller, requests } = await loaded((kind) =>
      kind === "board.get" ? { card: { ...card(), note: "the note" } } : {},
    );
    const outcome = await controller.loadDetails("c1");
    expect(outcome).toMatchObject({ card: { note: "the note" } });
    expect(requests.at(-1)?.fields).toEqual({ card_id: "c1" });
  });

  test("the notice clears when dismissed", async () => {
    const { controller } = await loaded(() => {
      throw refusal;
    });
    await controller.moveCard("c1", "doing");
    controller.dismissNotice();
    expect(controller.snapshot.notice).toBeNull();
  });

  test("the view says whether it is open", async () => {
    const { controller } = await loaded(() => ({}));
    expect(controller.snapshot.isViewOpen).toBe(false);
    await controller.open();
    expect(controller.snapshot.isViewOpen).toBe(true);
    controller.close();
    expect(controller.snapshot.isViewOpen).toBe(false);
  });
});
