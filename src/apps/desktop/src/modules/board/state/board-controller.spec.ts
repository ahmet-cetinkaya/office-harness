// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CoreRequestError,
  type CoreClient,
  type ServerEvent,
} from "../../../core/api";
import { cardsIn, type Card } from "../models/board";
import { card, toWire } from "../models/card-fixture";
import { cardEditOf, draftOf } from "../models/page-draft";
import {
  FORM_CLOSE_SETTLE_MS,
  createBoardController,
} from "./board-controller";

type Handler = (kind: string, fields?: Record<string, unknown>) => unknown;

const SHORT_TIMEOUT_MS = 20;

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
      return toWire(await handler(kind, fields));
    },
    startServer: async () => {},
    registerLoginStart: async () => {},
    loginStartStatus: async () => false,
    retryConnection: async () => {},
    exportTemplatesFile: async () => "cancelled",
    importTemplatesFile: async () => null,
    exportOfficeFile: async () => null,
    importOfficeFile: async () => null,
    previewOfficeImport: async () => ({ import_id: "", preview: {} }),
    confirmOfficeImport: async () => ({}),
  };
  const kinds = () => requests.map((request) => request.kind);
  return {
    client,
    requests,
    kinds,
    push: (e: ServerEvent) => onEvent(toWire(e) as ServerEvent),
  };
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

  test("a note edit updates the excerpt from the change event, and the answer keeps it", async () => {
    // A window's update answer carries no start of the body (0090 Deviation 4).
    const answered = card({ version: 2, excerpt: null });
    const { controller, push } = await loaded(
      (kind) =>
        kind === "board.update" ? { card: answered, changed: true } : {},
      [card({ excerpt: "old words" })],
    );
    expect(controller.snapshot.cards[0].excerpt).toBe("old words");

    await controller.updateCard("c1", 1, { note: "**new** words" });
    expect(controller.snapshot.cards[0].excerpt).toBe("old words");

    push({
      type: "board.card_changed",
      card: card({ version: 2, excerpt: "**new** words" }),
    });
    expect(controller.snapshot.cards[0].excerpt).toBe("new words");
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

  test("a move refused because an agent changed the card names the agent", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError(
        "conflict",
        "the card changed in another window",
        {
          current: toWire(
            card({ version: 3, changer: { kind: "agent", name: "Lead" } }),
          ),
        },
      );
    });

    await controller.moveCard("c1", "done");

    const text =
      "Fix it was not moved, The card was changed by Lead, so your change was not kept.";
    expect(controller.snapshot.announcement).toBe(text);
    expect(controller.snapshot.notice).toBe(text);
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

const linked = (overrides: Partial<Card> = {}): Card =>
  card({ projectId: "p1", assigneeId: "a1", ...overrides });

describe("board controller edits", () => {
  test("an edit sends the fields it changes and is announced after the form closes", async () => {
    const { controller, requests } = await loaded((kind) =>
      kind === "board.update"
        ? { card: card({ title: "New", version: 2 }), changed: true }
        : {},
    );

    const saved = await controller.updateCard("c1", 1, { title: "New" });

    expect(saved).toMatchObject({ saved: true, changed: true });
    expect(requests.at(-1)).toEqual({
      kind: "board.update",
      fields: { card_id: "c1", expected_version: 1, title: "New" },
    });
    expect(controller.snapshot.cards[0].title).toBe("New");
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    expect(controller.snapshot.announcement).toBe("New, saved: title");
  });

  test("a page edit of the title alone sends no note, so an untouched body stays as kept (0090/FR-004)", async () => {
    const { controller, requests } = await loaded(() => ({
      card: card({ title: "New", version: 2 }),
      changed: true,
    }));
    const opening = draftOf({ ...card(), note: "Kept as written." }, [], []);
    const draft = { ...opening, title: "New" };

    await controller.updateCard("c1", 1, cardEditOf(opening, draft, false));

    expect(requests.at(-1)?.fields).toEqual({
      card_id: "c1",
      expected_version: 1,
      title: "New",
    });
  });

  test("a link is cleared with null and set with an id, and an unsent field stays out", async () => {
    const { controller, requests } = await loaded(() => ({
      card: card({ version: 2 }),
      changed: true,
    }));

    await controller.updateCard("c1", 1, { projectId: null, assigneeId: "a2" });

    expect(requests.at(-1)?.fields).toEqual({
      card_id: "c1",
      expected_version: 1,
      project_id: null,
      assignee_id: "a2",
    });
  });

  test("a save that changes nothing says so and keeps the card", async () => {
    const { controller } = await loaded(() => ({
      card: card(),
      changed: false,
    }));

    const saved = await controller.updateCard("c1", 1, { title: "Fix it" });

    expect(saved).toMatchObject({ saved: true, changed: false });
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    expect(controller.snapshot.announcement).toBe("Fix it, nothing to change");
  });

  test("a refusal returns the failing fields, keeps the board, and announces", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError("invalid", "x", [
        {
          field: "project_id",
          rule: "exists",
          message: "does not exist in the office",
        },
      ]);
    });

    const saved = await controller.updateCard("c1", 1, { projectId: "gone" });

    expect(saved).toMatchObject({
      saved: false,
      isNotConfirmed: false,
      problems: [{ field: "project_id", rule: "exists" }],
    });
    expect(controller.snapshot.announcement).toContain("Fix it was not saved");
    expect(controller.snapshot.cards).toHaveLength(1);
  });

  test("a conflict shows the stored card and names the agent that changed it", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError(
        "conflict",
        "the card changed in another window",
        {
          current: toWire(
            card({
              title: "By the lead",
              version: 3,
              changer: { kind: "agent", name: "Lead" },
            }),
          ),
        },
      );
    });

    const saved = await controller.updateCard("c1", 1, { title: "Mine" });

    expect(saved).toMatchObject({ saved: false });
    expect(saved.saved ? "" : saved.message).toBe(
      "The card was changed by Lead, so your change was not kept.",
    );
    expect(controller.snapshot.cards[0].title).toBe("By the lead");
  });

  test("an edit with no answer in time is not confirmed, with the notice", async () => {
    const { controller } = await loaded(() => new Promise(() => {}));

    const saved = await controller.updateCard("c1", 1, { title: "New" });

    expect(saved).toMatchObject({ saved: false, isNotConfirmed: true });
    expect(controller.snapshot.notice).toContain("Not confirmed");
  });

  test("a card kept under another project says so, and only an own change announces it", async () => {
    const { controller, push } = await loaded(
      () => ({ card: linked({ projectId: "p2", version: 2 }), changed: true }),
      [linked()],
    );
    controller.setProjectFilter({ choice: "p1", label: "Docs" });

    await controller.updateCard("c1", 1, { projectId: "p2" });

    expect(controller.snapshot.hiddenText).toBe(
      "Fix it is kept and is not visible under Docs",
    );
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    expect(controller.snapshot.announcement).toContain(
      "not visible under Docs",
    );

    // Another window moves a card of this project out of the choice.
    controller.dismissNotice();
    const spoken = controller.snapshot.announcementCount;
    push({
      type: "board.card_changed",
      card: linked({ id: "d", projectId: "p1" }),
    });
    push({
      type: "board.card_changed",
      card: linked({ id: "d", projectId: "p3", version: 2, revision: 2 }),
    });
    expect(controller.snapshot.hiddenText).toBe(
      "Fix it is kept and is not visible under Docs",
    );
    expect(controller.snapshot.announcementCount).toBe(spoken);
  });
});

describe("board controller deletes", () => {
  test("a delete removes the card after the answer and names the card", async () => {
    const { controller, requests } = await loaded(() => ({ card_id: "c1" }));
    const removals: string[] = [];
    controller.subscribeRemovals((removal) =>
      removals.push(`${removal.cardId}:${removal.isOwn}`),
    );

    const outcome = await controller.deleteCard("c1");

    expect(outcome).toEqual({ deleted: true });
    expect(requests.at(-1)).toEqual({
      kind: "board.delete",
      fields: { card_id: "c1", expected_version: 1 },
    });
    expect(controller.snapshot.cards).toHaveLength(0);
    expect(removals).toEqual(["c1:true"]);
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    expect(controller.snapshot.announcement).toBe("Fix it, deleted");
  });

  test("a refused delete leaves the card and says why", async () => {
    const { controller } = await loaded(() => {
      throw refusal;
    });

    const outcome = await controller.deleteCard("c1");

    expect(outcome).toMatchObject({ deleted: false, isNotConfirmed: false });
    expect(controller.snapshot.cards).toHaveLength(1);
    expect(controller.snapshot.announcement).toContain(
      "Fix it was not deleted",
    );
  });

  test("a delete of a card that is already gone takes it off the board", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError(
        "not_found",
        "the card was deleted in another window",
      );
    });

    const outcome = await controller.deleteCard("c1");

    expect(outcome).toMatchObject({ deleted: false });
    expect(controller.snapshot.cards).toHaveLength(0);
  });

  test("the event of this window's own delete announces nothing more", async () => {
    const { controller, push } = await loaded(() => ({ card_id: "c1" }));
    await controller.deleteCard("c1");
    await Bun.sleep(FORM_CLOSE_SETTLE_MS + 50);
    const spoken = controller.snapshot.announcementCount;

    push({
      type: "board.card_deleted",
      card_id: "c1",
      title: "Fix it",
      changer: { kind: "person" },
    });

    expect(controller.snapshot.announcementCount).toBe(spoken);
  });

  test("an agent's delete is announced once, a person's in another window is not", async () => {
    const { controller, push } = await loaded(
      () => ({}),
      [card({ id: "a" }), card({ id: "b", seq: 2 })],
    );
    const removals: string[] = [];
    controller.subscribeRemovals((removal) => removals.push(removal.cardId));

    push({
      type: "board.card_deleted",
      card_id: "a",
      title: "One",
      changer: { kind: "agent", name: "Lead" },
    });
    expect(controller.snapshot.announcement).toBe("Lead deleted One");
    const spoken = controller.snapshot.announcementCount;
    push({
      type: "board.card_deleted",
      card_id: "a",
      title: "One",
      changer: { kind: "agent", name: "Lead" },
    });
    push({
      type: "board.card_deleted",
      card_id: "b",
      title: "Two",
      changer: { kind: "person" },
    });

    expect(controller.snapshot.announcementCount).toBe(spoken);
    expect(controller.snapshot.cards).toHaveLength(0);
    expect(removals).toEqual(["a", "b"]);
  });

  test("an agent's edit announces nothing", async () => {
    const { controller, push } = await loaded(() => ({}));

    push({
      type: "board.card_changed",
      card: card({
        title: "By the lead",
        version: 2,
        changer: { kind: "agent", name: "Lead" },
      }),
    });

    expect(controller.snapshot.cards[0].title).toBe("By the lead");
    expect(controller.snapshot.announcement).toBeNull();
  });
});

describe("board controller edits and deletes beside moves", () => {
  const edited = (version: number) => ({
    card: card({ title: "New", version, seq: 2 }),
    changed: true,
  });

  test("an edit and a move of one card queue and never conflict", async () => {
    const firstMove = deferred<unknown>();
    const { controller, requests } = await loaded((kind) =>
      kind === "board.move" ? firstMove.promise : edited(3),
    );

    void controller.moveCard("c1", "doing");
    const saving = controller.updateCard("c1", 1, { title: "New" });
    await settle();
    expect(requests.map((request) => request.kind)).toEqual([
      "board.list",
      "board.move",
    ]);

    firstMove.resolve(moved({}));
    expect(await saving).toMatchObject({ saved: true });
    expect(requests.at(-1)).toEqual({
      kind: "board.update",
      fields: { card_id: "c1", expected_version: 2, title: "New" },
    });
    expect(controller.snapshot.notice).toBeNull();
  });

  test("an edit that waited is refused when another window changed the card meanwhile", async () => {
    const firstMove = deferred<unknown>();
    let officeVersion = 1;
    const { controller, requests, push } = await loaded((kind, fields) => {
      if (kind === "board.move") return firstMove.promise;
      if (fields?.expected_version !== officeVersion) throw refusal;
      return edited(officeVersion + 1);
    });

    void controller.moveCard("c1", "doing");
    const saving = controller.updateCard("c1", 1, { title: "New" });
    await settle();

    officeVersion = 3;
    push({
      type: "board.card_changed",
      card: card({ title: "Elsewhere", version: 3 }),
    });
    firstMove.resolve(moved({}));

    expect(await saving).toMatchObject({ saved: false });
    expect(requests.at(-1)?.fields).toMatchObject({ expected_version: 2 });
  });

  test("a delete that waited is refused when another window changed the card meanwhile", async () => {
    const firstMove = deferred<unknown>();
    const { controller, requests, push } = await loaded((kind, fields) => {
      if (kind === "board.move") return firstMove.promise;
      if (fields?.expected_version !== 3) throw refusal;
      return { card_id: "c1" };
    });

    void controller.moveCard("c1", "doing");
    const deleting = controller.deleteCard("c1");
    await settle();

    push({
      type: "board.card_changed",
      card: card({ title: "Elsewhere", version: 3 }),
    });
    firstMove.resolve(moved({}));

    expect(await deleting).toMatchObject({ deleted: false });
    expect(requests.at(-1)?.fields).toMatchObject({ expected_version: 2 });
  });

  test("a move that waited for a move uses the version of its answer", async () => {
    const firstMove = deferred<unknown>();
    const { controller, requests, push } = await loaded((kind) =>
      kind === "board.move" && requests.length === 2
        ? firstMove.promise
        : moved({ status: "done", version: 4 }),
    );

    void controller.moveCard("c1", "doing");
    void controller.moveCard("c1", "done");
    await settle();

    push({
      type: "board.card_changed",
      card: card({ title: "Elsewhere", version: 3 }),
    });
    firstMove.resolve(moved({}));
    await settle();

    expect(requests.at(-1)?.fields).toMatchObject({ expected_version: 2 });
  });

  test("a move made while an edit is in flight waits and uses its version", async () => {
    const edit = deferred<unknown>();
    const { controller, requests } = await loaded((kind) =>
      kind === "board.update" ? edit.promise : moved({ version: 3 }),
    );

    void controller.updateCard("c1", 1, { title: "New" });
    void controller.moveCard("c1", "doing");
    await settle();
    expect(requests.map((request) => request.kind)).not.toContain("board.move");

    edit.resolve(edited(2));
    await settle();
    expect(requests.at(-1)?.fields).toMatchObject({ expected_version: 2 });
  });

  test("a delete after a move in flight uses the version of the move and says nothing wrong", async () => {
    const firstMove = deferred<unknown>();
    const { controller, requests } = await loaded((kind) =>
      kind === "board.move" ? firstMove.promise : { card_id: "c1" },
    );

    void controller.moveCard("c1", "doing");
    const deleting = controller.deleteCard("c1");
    await settle();
    expect(requests.map((request) => request.kind)).not.toContain(
      "board.delete",
    );

    firstMove.resolve(moved({}));
    expect(await deleting).toEqual({ deleted: true });
    expect(requests.at(-1)).toEqual({
      kind: "board.delete",
      fields: { card_id: "c1", expected_version: 2 },
    });
    expect(controller.snapshot.notice).toBeNull();
    expect(controller.snapshot.cards).toHaveLength(0);
  });

  test("a move made while a delete is in flight is dropped, with no refusal", async () => {
    const removal = deferred<unknown>();
    const { controller, requests } = await loaded(() => removal.promise);

    const deleting = controller.deleteCard("c1");
    void controller.moveCard("c1", "doing");
    removal.resolve({ card_id: "c1" });
    expect(await deleting).toEqual({ deleted: true });
    await settle();

    expect(requests.map((request) => request.kind)).not.toContain("board.move");
    expect(controller.snapshot.notice).toBeNull();
    expect(controller.snapshot.hasChangesInFlight).toBe(false);
  });

  test("an edit or a delete is a change in flight from its call to its answer", async () => {
    const answer = deferred<unknown>();
    const { controller } = await loaded(() => answer.promise);

    const saving = controller.updateCard("c1", 1, { title: "New" });
    expect(controller.snapshot.hasChangesInFlight).toBe(true);
    answer.resolve(edited(2));
    await saving;
    expect(controller.snapshot.hasChangesInFlight).toBe(false);

    const never = deferred<unknown>();
    const second = await loaded(() => never.promise);
    const deleting = second.controller.deleteCard("c1");
    expect(second.controller.snapshot.hasChangesInFlight).toBe(true);
    never.resolve({ card_id: "c1" });
    await deleting;
    expect(second.controller.snapshot.hasChangesInFlight).toBe(false);
  });

  test("a delete with no answer keeps its mark, so its event is not another window's", async () => {
    const { controller, push } = await loaded(() => new Promise(() => {}));
    const removals: boolean[] = [];
    controller.subscribeRemovals((removal) => removals.push(removal.isOwn));

    const outcome = await controller.deleteCard("c1");
    expect(outcome).toMatchObject({ deleted: false, isNotConfirmed: true });
    push({
      type: "board.card_deleted",
      card_id: "c1",
      title: "Fix it",
      changer: { kind: "person" },
    });

    expect(removals).toEqual([true]);
  });

  test("a refused delete drops its mark", async () => {
    const { controller, push } = await loaded(() => {
      throw refusal;
    });
    const removals: boolean[] = [];
    controller.subscribeRemovals((removal) => removals.push(removal.isOwn));

    await controller.deleteCard("c1");
    push({
      type: "board.card_deleted",
      card_id: "c1",
      title: "Fix it",
      changer: { kind: "person" },
    });

    expect(removals).toEqual([false]);
  });

  test("a move answered for a card an agent deleted meanwhile announces nothing", async () => {
    const answer = deferred<unknown>();
    const { controller, push } = await loaded(() => answer.promise);

    void controller.moveCard("c1", "doing");
    push({
      type: "board.card_deleted",
      card_id: "c1",
      title: "Fix it",
      changer: { kind: "agent", name: "Lead" },
    });
    answer.resolve(moved({}));
    await settle();

    expect(controller.snapshot.announcement).toBe("Lead deleted Fix it");
  });

  test("a move refused as a conflict shows the card as the office keeps it", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError("conflict", "changed", {
        current: toWire(
          card({ title: "By the lead", version: 3, revision: 3 }),
        ),
      });
    });

    await controller.moveCard("c1", "doing");

    expect(controller.snapshot.cards[0].title).toBe("By the lead");
  });
});

describe("board controller order of what arrives", () => {
  test("a clear that raises no version wins over an older state, in both orders", async () => {
    const older = linked({ version: 2, revision: 2 });
    const cleared = linked({
      assigneeId: null,
      version: 2,
      revision: 3,
      changer: { kind: "office" },
    });
    for (const order of [
      [older, cleared],
      [cleared, older],
    ]) {
      const { controller, push } = await loaded(() => ({}), [card()]);
      for (const arriving of order) {
        push({ type: "board.card_changed", card: arriving });
      }
      expect(controller.snapshot.cards[0].assigneeId).toBeNull();
      expect(controller.snapshot.cards[0].changer.kind).toBe("office");
    }
  });

  test("a card that was deleted does not come back from a late event or list entry", async () => {
    // The list that a read made before the delete answers after it.
    const stale = [card()];
    const { controller, push } = await loaded(() => ({}), stale);
    push({
      type: "board.card_deleted",
      card_id: "c1",
      title: "Fix it",
      changer: { kind: "person" },
    });

    push({
      type: "board.card_changed",
      card: card({ version: 5, revision: 5 }),
    });
    await controller.load();

    expect(controller.snapshot.cards).toHaveLength(0);
  });
});

describe("board controller project choice", () => {
  test("an equal choice keeps the text of a kept card, a different one clears it", async () => {
    const { controller } = await loaded(
      () => ({ card: linked({ projectId: "p2", version: 2 }), changed: true }),
      [linked()],
    );
    controller.setProjectFilter({ choice: "p1", label: "Docs" });
    await controller.updateCard("c1", 1, { projectId: "p2" });
    const text = "Fix it is kept and is not visible under Docs";
    expect(controller.snapshot.hiddenText).toBe(text);

    controller.setProjectFilter({ choice: "p1", label: "Docs" });
    expect(controller.snapshot.hiddenText).toBe(text);

    controller.setProjectFilter({ choice: null, label: null });
    expect(controller.snapshot.hiddenText).toBeNull();
  });
});

describe("board controller cap and filter", () => {
  test("the cap refusal names all projects", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError("invalid", "the board already has 200 cards", [
        { cap: 200 },
      ]);
    });
    controller.setProjectFilter({ choice: "p1", label: "Docs" });

    const saved = await controller.createCard(
      { title: "New", note: "", status: "todo", projectId: "p1" },
      "key-1",
    );

    expect(saved).toMatchObject({ saved: false, problems: [] });
    expect(saved.saved ? "" : saved.message).toBe(
      "The board holds 200 cards in all projects, not only in Docs.",
    );
  });

  test("a new card sends its project and assignee", async () => {
    const { controller, requests } = await loaded(() => ({
      card: linked({ id: "n" }),
      repeated: false,
    }));

    await controller.createCard(
      {
        title: "New",
        note: "",
        status: "todo",
        projectId: "p1",
        assigneeId: "a1",
      },
      "key-1",
    );

    expect(requests.at(-1)?.fields).toMatchObject({
      project_id: "p1",
      assignee_id: "a1",
    });
  });

  test("a move announces the place among the visible cards only", async () => {
    const cards = [
      linked({ id: "a", seq: 1, status: "doing" }),
      card({ id: "b", seq: 2, status: "doing" }),
      linked({ id: "c", seq: 3 }),
    ];
    const { controller } = await loaded(
      () => ({
        card: linked({ id: "c", status: "doing", seq: 4, version: 2 }),
        changed: true,
      }),
      cards,
    );
    controller.setProjectFilter({ choice: "p1", label: "Docs" });

    await controller.moveCard("c", "doing");

    expect(controller.snapshot.announcement).toBe(
      "Fix it, moved to Doing, 2 of 2",
    );
  });
});

const COMMENT_WIRE = {
  id: "m1",
  card_id: "c1",
  text: "Done soon",
  author: { kind: "person" },
  created_at: 1000,
  edited_at: null,
  mention_ids: [],
};
const AGENT_COMMENT_WIRE = {
  ...COMMENT_WIRE,
  id: "m2",
  author: { kind: "agent", id: "a1", name: "Ada" },
};

describe("board controller comments", () => {
  test("details carry the comments and the activity of the page", async () => {
    const { controller } = await loaded((kind) =>
      kind === "board.get"
        ? {
            card: { ...card(), note: "" },
            comments: [COMMENT_WIRE],
            activity: [
              {
                id: 3,
                kind: "created",
                old_value: null,
                new_value: null,
                actor: { kind: "person" },
                at: 5,
              },
            ],
            activity_trimmed: true,
          }
        : {},
    );
    const outcome = await controller.loadDetails("c1");
    expect(outcome).toMatchObject({
      comments: [{ id: "m1", text: "Done soon" }],
      activity: [{ id: 3, kind: "created" }],
      isActivityTrimmed: true,
    });
  });

  test("a posted comment sends the card and the text, never a request key", async () => {
    const { controller, requests } = await loaded((kind) =>
      kind === "board.comment.add" ? { comment: COMMENT_WIRE } : {},
    );
    const outcome = await controller.postComment("c1", "Done soon");
    expect(outcome).toMatchObject({ saved: true, comment: { id: "m1" } });
    const sent = requests.find(
      (request) => request.kind === "board.comment.add",
    );
    expect(sent?.fields).toEqual({ card_id: "c1", text: "Done soon" });
  });

  test("the person's own post is announced once, and its event adds no announcement", async () => {
    const { controller, push } = await loaded((kind) =>
      kind === "board.comment.add" ? { comment: COMMENT_WIRE } : {},
    );
    await controller.postComment("c1", "Done soon");
    const count = controller.snapshot.announcementCount;
    expect(controller.snapshot.announcement).toBe("Comment added to Fix it");
    push({
      type: "board.comment_changed",
      card_id: "c1",
      comment: COMMENT_WIRE,
    });
    await settle();
    expect(controller.snapshot.announcementCount).toBe(count);
  });

  test("a comment of an agent is never announced and reads the list again for the count", async () => {
    const { controller, push, kinds } = await loaded(() => ({}));
    const lists = () => kinds().filter((kind) => kind === "board.list").length;
    const before = controller.snapshot.announcementCount;
    const listsBefore = lists();
    push({
      type: "board.comment_changed",
      card_id: "c1",
      comment: AGENT_COMMENT_WIRE,
    });
    await settle();
    expect(controller.snapshot.announcementCount).toBe(before);
    expect(lists()).toBe(listsBefore + 1);
  });

  test("the page hears a changed comment, a deleted comment, and an activity entry", async () => {
    const { controller, push } = await loaded(() => ({}));
    const heard: unknown[] = [];
    controller.subscribeCommentEvents((event) => heard.push(event));
    push({
      type: "board.comment_changed",
      card_id: "c1",
      comment: COMMENT_WIRE,
    });
    push({ type: "board.comment_deleted", card_id: "c1", comment_id: "m1" });
    push({
      type: "board.activity_added",
      card_id: "c1",
      entry: {
        id: 4,
        kind: "comment_removed",
        old_value: "Ada",
        new_value: null,
        actor: { kind: "person" },
        at: 9,
      },
    });
    push({ type: "client.resync" });
    expect(heard).toMatchObject([
      { kind: "changed", cardId: "c1", comment: { id: "m1" } },
      { kind: "deleted", cardId: "c1", commentId: "m1" },
      { kind: "activity", cardId: "c1", entry: { id: 4 } },
      { kind: "resync" },
    ]);
  });

  test("a refused comment names the rule and a cap refusal says the cap", async () => {
    const rule = new CoreRequestError("invalid", "text must not be blank", [
      { field: "text", rule: "blank", message: "must not be blank" },
    ]);
    const cap = new CoreRequestError("invalid", "the comment cap", [
      { cap: 500 },
    ]);
    let failure = rule;
    const { controller } = await loaded((kind) => {
      if (kind === "board.comment.add") throw failure;
      return {};
    });
    expect(await controller.postComment("c1", " ")).toMatchObject({
      saved: false,
      message: "text must not be blank",
      isCapReached: false,
      isNotConfirmed: false,
    });
    failure = cap;
    expect(await controller.postComment("c1", "x")).toMatchObject({
      saved: false,
      isCapReached: true,
    });
  });

  test("a post with no answer is not confirmed and keeps no comment", async () => {
    const { controller } = await loaded((kind) =>
      kind === "board.comment.add" ? new Promise(() => {}) : {},
    );
    expect(await controller.postComment("c1", "x")).toMatchObject({
      saved: false,
      isNotConfirmed: true,
    });
  });

  test("an edit and a delete send the comment id", async () => {
    const { controller, requests } = await loaded((kind) =>
      kind === "board.comment.edit"
        ? { comment: { ...COMMENT_WIRE, text: "New", edited_at: 2 } }
        : {},
    );
    expect(await controller.editComment("m1", "New")).toMatchObject({
      saved: true,
      comment: { text: "New", editedAt: 2 },
    });
    expect(await controller.deleteComment("m1")).toEqual({ deleted: true });
    expect(requests.map((request) => request.fields)).toContainEqual({
      comment_id: "m1",
      text: "New",
    });
    expect(requests.at(-1)).toMatchObject({
      kind: "board.comment.delete",
      fields: { comment_id: "m1" },
    });
  });

  test("a refused delete says why", async () => {
    const { controller } = await loaded((kind) => {
      if (kind === "board.comment.delete") {
        throw new CoreRequestError("not_found", "the comment is gone");
      }
      return {};
    });
    expect(await controller.deleteComment("m1")).toMatchObject({
      deleted: false,
      message: "the comment is gone",
    });
  });
});

const ATTACHMENT_WIRE = {
  id: "g1",
  card_id: "c1",
  name: "plan.png",
  kind: "png",
  size: 3,
  author: { kind: "person" },
  created_at: 5,
  missing: false,
};

/** An office that keeps uploads: begin makes an upload, finish keeps it. */
function uploadingOffice(refuse: (name: string) => string | null = () => null) {
  const names = new Map<string, string>();
  return (kind: string, fields?: Record<string, unknown>) => {
    if (kind === "board.attachment.begin") {
      const name = String(fields?.name);
      const rule = refuse(name);
      if (rule !== null) throw new CoreRequestError("invalid", rule);
      names.set(`u-${name}`, name);
      return { upload_id: `u-${name}` };
    }
    if (kind === "board.attachment.part") return { received: 1 };
    if (kind === "board.attachment.finish") {
      const name = names.get(String(fields?.upload_id)) ?? "";
      return { attachment: { ...ATTACHMENT_WIRE, id: `g-${name}`, name } };
    }
    return {};
  };
}

describe("board controller attachments", () => {
  test("details carry the attachments of the page", async () => {
    const { controller } = await loaded((kind) =>
      kind === "board.get"
        ? { card: { ...card(), note: "" }, attachments: [ATTACHMENT_WIRE] }
        : {},
    );
    expect(await controller.loadDetails("c1")).toMatchObject({
      attachments: [{ id: "g1", name: "plan.png" }],
    });
  });

  test("the files of one drop go up one after another, each whole before the next", async () => {
    const { controller, kinds } = await loaded(uploadingOffice());
    const outcomes = await controller.addAttachments("c1", [
      new File(["abc"], "a.png"),
      new File(["def"], "b.png"),
    ]);
    expect(outcomes).toMatchObject([
      { name: "a.png", saved: true, attachment: { id: "g-a.png" } },
      { name: "b.png", saved: true, attachment: { id: "g-b.png" } },
    ]);
    expect(
      kinds().filter((kind) => kind.startsWith("board.attachment")),
    ).toEqual([
      "board.attachment.begin",
      "board.attachment.part",
      "board.attachment.finish",
      "board.attachment.begin",
      "board.attachment.part",
      "board.attachment.finish",
    ]);
  });

  test("two drops one after the other do not run together", async () => {
    const { controller, kinds } = await loaded(uploadingOffice());
    const first = controller.addAttachments("c1", [new File(["a"], "a.png")]);
    const second = controller.addAttachments("c1", [new File(["b"], "b.png")]);
    await Promise.all([first, second]);
    expect(
      kinds().filter((kind) => kind === "board.attachment.begin"),
    ).toHaveLength(2);
    const order = kinds().filter((kind) => kind.startsWith("board.attachment"));
    expect(order.indexOf("board.attachment.finish")).toBeLessThan(
      order.lastIndexOf("board.attachment.begin"),
    );
  });

  test("a refused file names the rule and the next file still goes", async () => {
    const { controller } = await loaded(
      uploadingOffice((name) =>
        name === "run.sh" ? "the type of the file is not allowed" : null,
      ),
    );
    const outcomes = await controller.addAttachments("c1", [
      new File(["x"], "run.sh"),
      new File(["y"], "ok.png"),
    ]);
    expect(outcomes).toMatchObject([
      {
        name: "run.sh",
        saved: false,
        message: "run.sh: the type of the file is not allowed",
      },
      { name: "ok.png", saved: true },
    ]);
  });

  test("a lost server says that it is not reachable and names the file", async () => {
    const { controller } = await loaded(() => {
      throw new CoreRequestError("not_connected", "no server");
    });
    const [outcome] = await controller.addAttachments("c1", [
      new File(["x"], "a.png"),
    ]);
    expect(outcome).toMatchObject({
      saved: false,
      message: expect.stringContaining("a.png: "),
    });
  });

  test("a remove sends the id and a refusal comes back as text", async () => {
    const { controller, requests } = await loaded(() => ({}));
    expect(await controller.removeAttachment("g1")).toEqual({ removed: true });
    expect(requests.at(-1)).toEqual({
      kind: "board.attachment.delete",
      fields: { attachment_id: "g1" },
    });
    const refusing = await loaded((kind) => {
      if (kind === "board.attachment.delete") {
        throw new CoreRequestError("not_found", "the attachment is gone");
      }
      return {};
    });
    expect(await refusing.controller.removeAttachment("g1")).toEqual({
      removed: false,
      message: "the attachment is gone",
    });
  });

  test("the file of an attachment reads whole, and a failure comes back as text", async () => {
    const { controller } = await loaded((kind) =>
      kind === "board.attachment.read"
        ? { data: btoa("hi"), size: 2, end: true, missing: false }
        : {},
    );
    const read = await controller.readAttachmentFile("g1");
    expect(read).toEqual({ bytes: new TextEncoder().encode("hi") });
    const failing = await loaded((kind) => {
      if (kind === "board.attachment.read") {
        return { data: "", size: 2, end: true, missing: true };
      }
      return {};
    });
    expect(await failing.controller.readAttachmentFile("g1")).toEqual({
      failure: "The file of this attachment is missing.",
    });
  });

  test("the page hears a changed and a removed attachment and the list is read again for the count", async () => {
    const { controller, push, kinds } = await loaded(() => ({}));
    const heard: unknown[] = [];
    controller.subscribeCommentEvents((event) => heard.push(event));
    const listsBefore = kinds().filter((kind) => kind === "board.list").length;
    push({
      type: "board.attachment_changed",
      card_id: "c1",
      attachment: ATTACHMENT_WIRE,
    });
    push({
      type: "board.attachment_removed",
      card_id: "c1",
      attachment_id: "g1",
    });
    await settle();
    expect(heard).toMatchObject([
      { kind: "attachment_changed", cardId: "c1", attachment: { id: "g1" } },
      { kind: "attachment_removed", cardId: "c1", attachmentId: "g1" },
    ]);
    expect(kinds().filter((kind) => kind === "board.list").length).toBe(
      listsBefore + 2,
    );
  });

  test("an attachment activity entry of an agent reaches the page", async () => {
    const { controller, push } = await loaded(() => ({}));
    const heard: unknown[] = [];
    controller.subscribeCommentEvents((event) => heard.push(event));
    push({
      type: "board.activity_added",
      card_id: "c1",
      entry: {
        id: 6,
        kind: "attachment_copied",
        old_value: null,
        new_value: "plan.png",
        actor: { kind: "agent", name: "Ada" },
        at: 9,
      },
    });
    expect(heard).toMatchObject([
      { kind: "activity", entry: { kind: "attachment_copied" } },
    ]);
  });
});

// 0104: the card page keeps the version at which the person saw a text.
describe("board controller and the seen version", () => {
  test("a save that takes its own version does not take the answered one", async () => {
    const move = deferred<unknown>();
    const { controller, requests } = await loaded((kind) =>
      kind === "board.move"
        ? move.promise
        : { card: card({ version: 7 }), changed: true },
    );
    void controller.moveCard("c1", "doing");
    const saving = controller.updateCard("c1", () => 4, { note: "mine" });
    move.resolve(moved({ version: 6 }));
    await saving;

    expect(requests.at(-1)?.fields).toMatchObject({ expected_version: 4 });
  });

  test("a kept change of this window is reported with its version", async () => {
    const { controller } = await loaded((kind) =>
      kind === "board.move"
        ? moved({})
        : { card: card({ version: 3 }), changed: true },
    );
    const own: [string, number][] = [];
    controller.subscribeOwnChanges((id, version) => own.push([id, version]));
    await controller.moveCard("c1", "doing");
    await controller.updateCard("c1", 2, { title: "New" });

    expect(own).toEqual([
      ["c1", 2],
      ["c1", 3],
    ]);
  });

  // The answer may carry a version that another made.
  test("an answer that changed nothing is not reported", async () => {
    const { controller } = await loaded(() => ({
      card: card({ version: 5 }),
      changed: false,
    }));
    const own: number[] = [];
    controller.subscribeOwnChanges((_id, version) => own.push(version));
    await controller.updateCard("c1", 5, { title: "Fix it" });

    expect(own).toEqual([]);
  });

  test("a refusal says whether another changed the card", async () => {
    const answers = [refusal, new CoreRequestError("unreachable", "gone")];
    const { controller } = await loaded(() => {
      const answer = answers.shift();
      if (answer !== undefined) throw answer;
      return {};
    });

    const conflict = await controller.updateCard("c1", 1, { title: "New" });
    const failed = await controller.updateCard("c1", 1, { title: "New" });

    expect(conflict).toMatchObject({ saved: false, isConflict: true });
    expect(failed).toMatchObject({ saved: false, isConflict: false });
  });
});
