// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CardEdit } from "../models/board";
import type { UpdateOutcome } from "./board-controller";
import { createCardPageStore } from "./card-page-state";

const CARD = "card-1";
const SEEN = { version: 4, title: "Fix it", note: "Old text." };

interface Sent {
  version: number;
  edit: CardEdit;
}

function kept(version: number): UpdateOutcome {
  return {
    saved: true,
    card: { version } as never,
    changed: true,
  };
}

function refused(
  over: Partial<Extract<UpdateOutcome, { saved: false }>> = {},
): UpdateOutcome {
  return {
    saved: false,
    problems: [],
    message: "No answer.",
    isNotConfirmed: true,
    isConflict: false,
    ...over,
  };
}

const CONFLICT = refused({ isNotConfirmed: false, isConflict: true });
const BROKEN_RULE = refused({
  isNotConfirmed: false,
  problems: [{ field: "note", rule: "too_long", message: "is too long" }],
});

/** A store on card 1 whose saves answer with `outcomes`, one after another. */
function setUp(...outcomes: (UpdateOutcome | Promise<UpdateOutcome>)[]) {
  const sent: Sent[] = [];
  const store = createCardPageStore(async (_cardId, version, edit) => {
    sent.push({ version: version(), edit });
    return outcomes.shift() ?? kept(version() + 1);
  });
  store.open({
    cardId: CARD,
    title: "Fix it",
    startsInEdit: false,
    status: "todo",
    columnIds: [CARD],
  });
  let gone = 0;
  const go = () => {
    gone += 1;
  };
  return { store, sent, go, gone: () => gone };
}

describe("the card page store", () => {
  test("a description that did not change is never sent", async () => {
    const { store, sent, go, gone } = setUp();
    store.typeDescription(SEEN, "New text.");
    store.typeDescription(SEEN, SEEN.note);
    await store.leave(go);

    expect(sent).toEqual([]);
    expect(gone()).toBe(1);
  });

  test("text typed and restored by hand counts as not changed", () => {
    const { store } = setUp();
    store.typeTitle(SEEN, "Fix i");
    store.typeTitle(SEEN, "Fix it");

    expect(store.snapshot.title).toBeNull();
    expect(store.unsavedParts()).toEqual([]);
  });

  test("leaving saves the title and the description, then goes on", async () => {
    const { store, sent, go, gone } = setUp();
    store.typeTitle(SEEN, "Fix it well");
    store.typeDescription(SEEN, "New text.");
    await store.leave(go);

    expect(sent).toEqual([
      { version: 4, edit: { title: "Fix it well" } },
      { version: 5, edit: { note: "New text." } },
    ]);
    expect(gone()).toBe(1);
    expect(store.snapshot.saveState).toBe("saved");
  });

  test.each([
    ["no answer", refused(), "not_stored", true],
    ["a broken rule", BROKEN_RULE, "rule", false],
    ["a change by another", CONFLICT, "conflict", false],
  ])(
    "%s keeps the text and asks",
    async (_name, outcome, kind, canSaveAndGo) => {
      const { store, go, gone } = setUp(outcome as UpdateOutcome);
      store.typeDescription(SEEN, "New text.");
      await store.leave(go);

      expect(gone()).toBe(0);
      expect(store.snapshot.description?.text).toBe("New text.");
      expect(store.snapshot.description?.failure?.kind).toBe(kind as never);
      expect(store.snapshot.question).toEqual({
        parts: ["description"],
        canSaveAndGo: canSaveAndGo as boolean,
        isClose: false,
      });
    },
  );

  test("a typed comment is never sent by leaving, and asks", async () => {
    const { store, sent, go, gone } = setUp();
    store.typeComment("new", "typed");
    await store.leave(go);

    expect(sent).toEqual([]);
    expect(gone()).toBe(0);
    expect(store.snapshot.question?.canSaveAndGo).toBe(false);
  });

  test("Discard drops the text and goes on; Keep writing stays", async () => {
    const { store, go, gone } = setUp();
    store.typeComment("new", "typed");
    await store.leave(go);
    store.keepWriting();
    expect(store.snapshot.question).toBeNull();
    expect(gone()).toBe(0);

    await store.leave(go);
    store.discardAndGo();
    expect(gone()).toBe(1);
    expect(store.unsavedParts()).toEqual([]);
  });

  test("the last chosen way out wins while a save is on its way", async () => {
    let answer: (outcome: UpdateOutcome) => void = () => {};
    const { store, sent } = setUp(
      new Promise<UpdateOutcome>((resolve) => (answer = resolve)),
    );
    store.typeDescription(SEEN, "New text.");
    const taken: string[] = [];
    const first = store.leave(() => taken.push("first"));
    const second = store.leave(() => taken.push("second"));
    answer(kept(5));
    await Promise.all([first, second]);

    expect(sent).toHaveLength(1);
    expect(taken).toEqual(["second"]);
  });

  test("text typed while a save is on its way stays unsaved and is sent next", async () => {
    let answer: (outcome: UpdateOutcome) => void = () => {};
    const { store, sent } = setUp(
      new Promise<UpdateOutcome>((resolve) => (answer = resolve)),
    );
    store.typeDescription(SEEN, "One.");
    const saving = store.saveDescription();
    store.typeDescription(SEEN, "One. Two.");
    answer(kept(5));
    await saving;

    expect(store.snapshot.description?.text).toBe("One. Two.");
    await store.saveDescription();
    expect(sent[1]).toEqual({ version: 5, edit: { note: "One. Two." } });
  });

  // 0029/FR-005 as modified by 0104: only the person's own next change moves
  // the seen version.
  test("the person's own change of another field keeps the save", async () => {
    const { store, sent } = setUp();
    store.typeDescription(SEEN, "New text.");
    store.ownChangeKept(CARD, 5);
    await store.saveDescription();

    expect(sent[0].version).toBe(5);
  });

  test("an agent's change before the person's own leaves the seen version", async () => {
    const { store, sent } = setUp(CONFLICT);
    store.typeDescription(SEEN, "New text.");
    // The agent made version 5, the person's move version 6.
    store.ownChangeKept(CARD, 6);
    await store.saveDescription();

    expect(sent[0].version).toBe(4);
    expect(store.snapshot.saveState).toBe("changed_elsewhere");
  });

  test("an own change that was kept before the person typed counts too", async () => {
    const { store, sent } = setUp();
    store.ownChangeKept(CARD, 5);
    store.typeDescription(SEEN, "New text.");
    await store.saveDescription();

    expect(sent[0].version).toBe(5);
  });

  test("a refused title is sent again only by Enter, over the newer one", async () => {
    const { store, sent, go, gone } = setUp(CONFLICT);
    store.typeTitle(SEEN, "Mine");
    await store.saveTitle();
    await store.saveTitle();
    await store.leave(go);
    expect(sent).toHaveLength(1);
    expect(gone()).toBe(0);

    await store.saveTitle(9);
    expect(sent[1]).toEqual({ version: 9, edit: { title: "Mine" } });
    expect(store.snapshot.title).toBeNull();
  });

  test("an open conflict is not saved by itself; Save mine over it sends the description only", async () => {
    const { store, sent, go } = setUp(CONFLICT);
    store.typeDescription(SEEN, "Mine.");
    await store.saveDescription();
    await store.saveDescription();
    await store.leave(go);
    expect(sent).toHaveLength(1);

    await store.saveOverTheirs(9);
    expect(sent[1]).toEqual({ version: 9, edit: { note: "Mine." } });
  });

  test("Take theirs drops the typed text and sends nothing", async () => {
    const { store, sent } = setUp(CONFLICT);
    store.typeDescription(SEEN, "Mine.");
    await store.saveDescription();
    store.discardDescription();

    expect(store.snapshot.description).toBeNull();
    expect(sent).toHaveLength(1);
  });

  test("a deleted card is not saved to, and leaves once its text is copied", async () => {
    const { store, sent, go, gone } = setUp();
    store.typeDescription(SEEN, "Mine.");
    store.cardDeleted(CARD);
    await store.leave(go);
    expect(sent).toEqual([]);
    expect(store.snapshot.question?.canSaveAndGo).toBe(false);

    store.textCopied();
    await store.leave(go);
    expect(gone()).toBe(1);
  });

  test("the text outlives a subscriber", () => {
    const { store } = setUp();
    const stop = store.subscribe(() => {});
    store.typeComment("new", "typed");
    stop();
    let seen = "";
    store.subscribe((next) => (seen = next.comments[0]?.text ?? ""))();

    expect(seen).toBe("typed");
  });
});

describe("the card page store and a comment on its way", () => {
  test("a kept post drops its draft, also with no box on screen", async () => {
    const { store } = setUp();
    store.typeComment("new", "typed");
    await store.sendComment("new", "typed", async () => ({ saved: true }));

    expect(store.unsavedParts()).toEqual([]);
  });

  test("a refused post keeps the draft", async () => {
    const { store } = setUp();
    store.typeComment("new", "typed");
    await store.sendComment("new", "typed", async () => ({ saved: false }));

    expect(store.unsavedParts()).toEqual(["comment"]);
  });

  test("a late answer leaves the draft of the next card", async () => {
    const { store } = setUp();
    store.typeComment("new", "typed");
    let answer: (outcome: { saved: boolean }) => void = () => {};
    const posting = store.sendComment(
      "new",
      "typed",
      () => new Promise<{ saved: boolean }>((resolve) => (answer = resolve)),
    );
    expect(store.snapshot.comments[0].isSending).toBe(true);
    store.open({
      cardId: "card-2",
      title: "Next",
      startsInEdit: false,
      status: "todo",
      columnIds: ["card-2"],
    });
    store.typeComment("new", "typed");
    answer({ saved: true });
    await posting;

    expect(store.unsavedParts()).toEqual(["comment"]);
    expect(store.snapshot.comments[0].isSending).toBe(false);
  });
});
