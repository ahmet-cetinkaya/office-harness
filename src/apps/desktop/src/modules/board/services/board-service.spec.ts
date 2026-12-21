// SPDX-License-Identifier: AGPL-3.0-or-later

import { afterEach, beforeEach, describe, expect, jest, test } from "bun:test";
import { CoreRequestError, type CoreClient } from "../../../core/api";
import { ATTACHMENT_PART_BYTES } from "../models/attachment";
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

const ATTACHMENT_WIRE = {
  id: "a1",
  card_id: "c1",
  name: "big.png",
  kind: "png",
  size: 3,
  author: { kind: "person" },
  created_at: 1,
  missing: false,
};

const encode = (bytes: number[]) => btoa(String.fromCharCode(...bytes));

function scriptedClient(
  answer: (kind: string, fields: Record<string, unknown>) => unknown,
) {
  const sent: { kind: string; fields: Record<string, unknown> }[] = [];
  const client = {
    sendRequest: async (kind: string, fields: Record<string, unknown> = {}) => {
      sent.push({ kind, fields });
      return answer(kind, fields);
    },
  } as unknown as CoreClient;
  return { client, sent };
}

describe("board service attachments", () => {
  test("a file goes up as begin, parts in order from 0, and finish, one after another", async () => {
    const size = ATTACHMENT_PART_BYTES * 2 + 5;
    const file = new File([new Uint8Array(size).fill(7)], "big.png");
    const { client, sent } = scriptedClient((kind) => {
      if (kind === "board.attachment.begin") return { upload_id: "u1" };
      if (kind === "board.attachment.part") return { received: 1 };
      return { attachment: { ...ATTACHMENT_WIRE, size } };
    });

    const attachment = await createBoardService(client).uploadAttachment(
      "c1",
      file,
    );

    expect(attachment.id).toBe("a1");
    expect(sent.map((request) => request.kind)).toEqual([
      "board.attachment.begin",
      "board.attachment.part",
      "board.attachment.part",
      "board.attachment.part",
      "board.attachment.finish",
    ]);
    expect(sent[0].fields).toEqual({ card_id: "c1", name: "big.png", size });
    expect(sent.slice(1, 4).map((request) => request.fields.index)).toEqual([
      0, 1, 2,
    ]);
    expect(sent[1].fields.upload_id).toBe("u1");
    expect(atob(String(sent[3].fields.data))).toHaveLength(5);
    expect(sent[4].fields).toEqual({ upload_id: "u1" });
  });

  test("an empty file still goes as begin and finish", async () => {
    const { client, sent } = scriptedClient((kind) =>
      kind === "board.attachment.begin"
        ? { upload_id: "u1" }
        : { attachment: ATTACHMENT_WIRE },
    );
    await createBoardService(client).uploadAttachment(
      "c1",
      new File([], "empty.txt"),
    );
    expect(sent.map((request) => request.kind)).toEqual([
      "board.attachment.begin",
      "board.attachment.finish",
    ]);
  });

  test("a refusal at begin ends the upload and no part is sent", async () => {
    const { client, sent } = scriptedClient((kind) => {
      if (kind === "board.attachment.begin") {
        throw new CoreRequestError("invalid", "the file is over 10 MB");
      }
      return {};
    });
    await expect(
      createBoardService(client).uploadAttachment(
        "c1",
        new File(["x"], "a.png"),
      ),
    ).rejects.toThrow("the file is over 10 MB");
    expect(sent).toHaveLength(1);
  });

  test("a read joins the parts from offset 0 until the end", async () => {
    const parts = [
      { data: encode([1, 2]), size: 3, end: false, missing: false },
      { data: encode([3]), size: 3, end: true, missing: false },
    ];
    const { client, sent } = scriptedClient(() => parts.shift());

    const bytes = await createBoardService(client).readAttachmentBytes("a1");

    expect([...bytes]).toEqual([1, 2, 3]);
    expect(sent.map((request) => request.fields)).toEqual([
      { attachment_id: "a1", offset: 0 },
      { attachment_id: "a1", offset: 2 },
    ]);
  });

  test("a read of a missing file or of a part that stalls fails", async () => {
    const missing = scriptedClient(() => ({
      data: "",
      size: 3,
      end: true,
      missing: true,
    }));
    await expect(
      createBoardService(missing.client).readAttachmentBytes("a1"),
    ).rejects.toThrow("missing");
    const stalled = scriptedClient(() => ({
      data: "",
      size: 3,
      end: false,
      missing: false,
    }));
    await expect(
      createBoardService(stalled.client).readAttachmentBytes("a1"),
    ).rejects.toThrow();
  });

  test("a remove sends the attachment id", async () => {
    const { client, sent } = scriptedClient(() => ({ attachment_id: "a1" }));
    await createBoardService(client).removeAttachment("a1");
    expect(sent).toEqual([
      { kind: "board.attachment.delete", fields: { attachment_id: "a1" } },
    ]);
  });
});
