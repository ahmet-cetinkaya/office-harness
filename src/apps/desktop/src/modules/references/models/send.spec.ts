// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { WaitingEntry } from "../../waiting";
import type { Reference } from "./reference";
import {
  beginSend,
  EMPTY_SEND,
  followWaitingList,
  lockedIdsOf,
  MESSAGE_WAITS_TEXT,
  messageOf,
  moveUnlocked,
  NOT_RUNNING_TEXT,
  NOT_SUBMITTED_TEXT,
  OUTCOME_UNKNOWN_TEXT,
  readSendAnswer,
  readSettled,
  sendBlock,
  sendQueued,
  sendRefused,
  sendRequestFields,
  settle,
  unlockUnknown,
  waitingText,
  withoutReferences,
  type SendState,
  type SettledEvent,
} from "./send";

function reference(id: string, overrides: Partial<Reference> = {}): Reference {
  return {
    id,
    agentId: "a-1",
    path: `src/${id}.ts`,
    side: "new",
    source: "file",
    first: 1,
    last: 2,
    text: [],
    commit: null,
    isSecret: false,
    note: "",
    ...overrides,
  };
}

const READY_REASON = { code: "ready", status: null, count: null };

function queued(ids: string[] = ["r1", "r2"]): SendState {
  return sendQueued(
    EMPTY_SEND,
    { entryId: "e-1", position: 2, reason: READY_REASON },
    ids,
  );
}

function settled(
  outcome: string,
  reason: string | null = null,
  entryId = "e-1",
): SettledEvent {
  return { agentId: "a-1", entryId, outcome, reason };
}

function waitingEntry(changes: Partial<WaitingEntry> = {}): WaitingEntry {
  return {
    entryId: "e-1",
    version: 1,
    place: 1,
    kind: "references",
    reportKind: null,
    quotedAt: null,
    taskId: null,
    taskName: null,
    sender: { kind: "person", id: null, name: "" },
    acceptedAt: 0,
    text: "",
    beingTyped: false,
    editable: false,
    reason: READY_REASON,
    ...changes,
  };
}

describe("sendBlock (US4/S5)", () => {
  test.each(["starting", "working", "waiting_for_input", "asleep"])(
    "Send is offered while the agent is %s",
    (status) => {
      expect(sendBlock(status, EMPTY_SEND)).toBeNull();
    },
  );

  test.each(["exited", "failed", "stopped", "interrupted", "later_status"])(
    "Send is not offered while the agent is %s",
    (status) => {
      expect(sendBlock(status, EMPTY_SEND)).toBe(NOT_RUNNING_TEXT);
    },
  );

  test("Send is not offered while a message of the tray waits", () => {
    expect(sendBlock("working", queued())).toBe(MESSAGE_WAITS_TEXT);
  });

  test("Send is offered again once the outcome is not known", () => {
    expect(sendBlock("working", unlockUnknown(queued()))).toBeNull();
  });

  test("Send is not offered between the press and the answer", () => {
    expect(sendBlock("working", beginSend(EMPTY_SEND))).not.toBeNull();
  });
});

describe("the lock", () => {
  test("a queued message locks the references it holds, with its place", () => {
    const send = queued();
    expect(lockedIdsOf(send)).toEqual(["r1", "r2"]);
    expect(waitingText(send)).toBe("Waiting, place 2, ready to be typed");
  });

  test("a new reference after the locked ones is not locked", () => {
    expect(lockedIdsOf(queued())).not.toContain("r3");
  });

  test("an unlocked reference cannot move over a locked one", () => {
    const tray = [reference("r1"), reference("r2"), reference("r3")];
    const locked = ["r1", "r2"];
    expect(moveUnlocked(tray, "r3", -1, locked)).toBe(tray);
    expect(moveUnlocked(tray, "r2", 1, locked)).toBe(tray);
  });

  test("unlocked references still move among themselves", () => {
    const tray = [reference("r1"), reference("r3"), reference("r4")];
    const moved = moveUnlocked(tray, "r4", -1, ["r1"]);
    expect(moved.map(({ id }) => id)).toEqual(["r1", "r4", "r3"]);
  });
});

describe("the waiting list (US4/S2)", () => {
  test("the place and the reason come from the entry of the list", () => {
    const entry = waitingEntry({
      place: 1,
      reason: { code: "behind", status: null, count: 3 },
    });
    const follow = followWaitingList(queued(), [entry]);
    expect(follow.isEntryMissing).toBe(false);
    expect(waitingText(follow.state)).toBe(
      "Waiting, place 1, waits behind 3 entries",
    );
  });

  test("a list without the entry says it is missing and keeps the state", () => {
    const send = queued();
    const follow = followWaitingList(send, [waitingEntry({ entryId: "e-9" })]);
    expect(follow.isEntryMissing).toBe(true);
    expect(follow.state).toBe(send);
  });

  test("a state without a waiting message is never missing", () => {
    expect(followWaitingList(EMPTY_SEND, []).isEntryMissing).toBe(false);
    expect(followWaitingList(unlockUnknown(queued()), []).isEntryMissing).toBe(
      false,
    );
  });
});

describe("settle (US4/S1, S3, SC-007)", () => {
  test("submitted removes exactly the locked references and announces", () => {
    const send = { ...queued(["r1", "r2"]), message: "Look here" };
    const change = settle(send, settled("submitted"), "Lead");
    expect(change.removedIds).toEqual(["r1", "r2"]);
    expect(change.announcement).toBe("References sent to Lead");
    expect(change.state).toEqual(EMPTY_SEND);
  });

  test("not_submitted unlocks in place and says the text is in the input line", () => {
    const change = settle(
      queued(),
      settled("not_submitted", "the text did not show at the input line"),
      "Lead",
    );
    expect(change.removedIds).toEqual([]);
    expect(change.state.pending).toBeNull();
    expect(change.state.outcome).toBe(NOT_SUBMITTED_TEXT);
    expect(change.announcement).toBe(NOT_SUBMITTED_TEXT);
  });

  test("withdrawn and cut_off unlock with their reason", () => {
    const withdrawn = settle(
      queued(),
      settled("withdrawn", "withdrawn by the person"),
      "Lead",
    );
    expect(withdrawn.state.outcome).toBe("Not sent: withdrawn by the person");
    expect(lockedIdsOf(withdrawn.state)).toEqual([]);
    const cutOff = settle(
      queued(),
      settled("cut_off", "cut off, it may have reached the agent"),
      "Lead",
    );
    expect(cutOff.state.outcome).toBe(
      "Not sent: cut off, it may have reached the agent",
    );
  });

  test("an outcome word of a later version shows with its word when it has no reason", () => {
    const change = settle(queued(), settled("later_outcome"), "Lead");
    expect(change.state.outcome).toBe("Not sent: later_outcome");
  });

  test("the message of the person stays after an outcome that is not submitted", () => {
    const send = { ...queued(), message: "Look here" };
    const change = settle(send, settled("withdrawn", "gone"), "Lead");
    expect(change.state.message).toBe("Look here");
  });

  test("an event for another entry changes nothing", () => {
    const send = queued();
    const change = settle(send, settled("submitted", null, "e-9"), "Lead");
    expect(change.state).toBe(send);
    expect(change.removedIds).toEqual([]);
    expect(change.announcement).toBeNull();
  });

  test("a refused request keeps the tray unlocked with its reason", () => {
    const refused = sendRefused(
      beginSend(EMPTY_SEND),
      "the queue of Lead is full: 20 directives wait",
    );
    expect(refused.isSending).toBe(false);
    expect(lockedIdsOf(refused)).toEqual([]);
    expect(refused.outcome).toBe(
      "Not sent: the queue of Lead is full: 20 directives wait",
    );
  });

  test("a reason shows in visible form", () => {
    const refused = sendRefused(EMPTY_SEND, "bad\u0007text");
    expect(refused.outcome).toBe("Not sent: bad␇text");
  });
});

describe("a missed event (D14)", () => {
  test("the references unlock in place with the outcome not known", () => {
    const unknown = unlockUnknown(queued());
    expect(lockedIdsOf(unknown)).toEqual([]);
    expect(unknown.outcome).toBe(OUTCOME_UNKNOWN_TEXT);
    expect(waitingText(unknown)).toBeNull();
  });

  test("a state that is not locked is not changed", () => {
    expect(unlockUnknown(EMPTY_SEND)).toBe(EMPTY_SEND);
  });

  test("a late submitted removes only the locked references still in the tray", () => {
    const unknown = unlockUnknown(queued(["r1", "r2"]));
    const change = settle(unknown, settled("submitted"), "Lead");
    expect(change.removedIds).toEqual(["r1", "r2"]);
    const tray = [reference("r2"), reference("r3")];
    expect(
      withoutReferences(tray, change.removedIds).map(({ id }) => id),
    ).toEqual(["r3"]);
  });

  test("a late withdrawn replaces the unknown outcome with its reason", () => {
    const unknown = unlockUnknown(queued());
    const change = settle(unknown, settled("withdrawn", "gone"), "Lead");
    expect(change.state.outcome).toBe("Not sent: gone");
    expect(change.state.pending).toBeNull();
  });
});

describe("the request and its answer", () => {
  test("blank message counts as none and a blank note as null", () => {
    expect(messageOf({ ...EMPTY_SEND, message: "   " })).toBeNull();
    expect(messageOf({ ...EMPTY_SEND, message: "Look" })).toBe("Look");
    const fields = sendRequestFields("a-1", null, [
      reference("r1", { side: "old", commit: "c".repeat(40), note: "" }),
      reference("r2", { note: "why" }),
    ]);
    expect(fields).toEqual({
      agent_id: "a-1",
      message: null,
      references: [
        {
          path: "src/r1.ts",
          side: "old",
          source: "file",
          first: 1,
          last: 2,
          note: null,
          commit: "c".repeat(40),
        },
        {
          path: "src/r2.ts",
          side: "new",
          source: "file",
          first: 1,
          last: 2,
          note: "why",
          commit: null,
        },
      ],
    });
  });

  test("the answer carries the entry id, the place, and the reason", () => {
    const answer = readSendAnswer({
      entry_id: "e-1",
      position: 3,
      reason: { code: "behind", count: 2 },
      waits_for_wake: false,
    });
    expect(answer).toMatchObject({ entryId: "e-1", position: 3 });
    expect(answer.reason.code).toBe("behind");
  });

  test("a malformed answer throws", () => {
    expect(() => readSendAnswer({ position: 1 })).toThrow();
    expect(() => readSendAnswer(null)).toThrow();
  });

  test("an event reads as settled only with its three words", () => {
    expect(
      readSettled({
        type: "agent.references.settled",
        agent_id: "a-1",
        entry_id: "e-1",
        outcome: "submitted",
        reason: null,
      }),
    ).toEqual(settled("submitted"));
    expect(readSettled({ type: "other" })).toBeNull();
    expect(readSettled({ type: "agent.references.settled" })).toBeNull();
  });
});
