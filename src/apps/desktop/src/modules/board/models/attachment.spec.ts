// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  base64Of,
  bytesOf,
  imageAddress,
  readAttachment,
  readAttachments,
  refusalText,
  sizeText,
  viewOf,
  withAttachment,
  withoutAttachment,
} from "./attachment";

const WIRE = {
  id: "a1",
  card_id: "c1",
  name: "plan.png",
  kind: "png",
  size: 2048,
  author: { kind: "person" },
  created_at: 5,
  missing: false,
};

describe("attachment reading", () => {
  test("reads the fields of the wire form", () => {
    expect(readAttachment(WIRE)).toEqual({
      id: "a1",
      cardId: "c1",
      name: "plan.png",
      kind: "png",
      size: 2048,
      author: { kind: "person" },
      createdAt: 5,
      isMissing: false,
    });
  });

  test("reads an agent author and the missing flag", () => {
    const read = readAttachment({
      ...WIRE,
      author: { kind: "agent", id: "g1", name: "Ada" },
      missing: true,
    });
    expect(read?.author).toEqual({ kind: "agent", id: "g1", name: "Ada" });
    expect(read?.isMissing).toBe(true);
  });

  test("a malformed attachment is null and left out of a list", () => {
    expect(readAttachment({ ...WIRE, kind: "exe" })).toBeNull();
    expect(readAttachment({ ...WIRE, author: { kind: "agent" } })).toBeNull();
    expect(readAttachment(null)).toBeNull();
    expect(readAttachments([WIRE, { id: 3 }])).toHaveLength(1);
    expect(readAttachments("no list")).toEqual([]);
  });

  test("a changed attachment replaces itself in place; a new one goes last", () => {
    const first = readAttachment(WIRE)!;
    const second = { ...first, id: "a2" };
    const renamed = { ...first, isMissing: true };
    expect(withAttachment([first, second], renamed)).toEqual([renamed, second]);
    expect(withAttachment([first], second)).toEqual([first, second]);
    expect(withoutAttachment([first, second], "a1")).toEqual([second]);
  });
});

describe("attachment views", () => {
  test("each kind has the view of 0090/D14", () => {
    expect(viewOf("png")).toBe("image");
    expect(viewOf("webp")).toBe("image");
    expect(viewOf("text")).toBe("text");
    expect(viewOf("pdf")).toBe("pdf");
    expect(viewOf("zip")).toBe("zip");
  });

  test("an image address has the media type of its checked kind only", () => {
    expect(imageAddress("jpeg", "QQ==")).toBe("data:image/jpeg;base64,QQ==");
    expect(imageAddress("pdf", "QQ==")).toBeNull();
    expect(imageAddress("text", "QQ==")).toBeNull();
  });
});

describe("attachment texts", () => {
  test("a size reads in whole bytes, KiB, or MiB, never larger than it is", () => {
    expect(sizeText(0)).toBe("0 B");
    expect(sizeText(1023)).toBe("1023 B");
    expect(sizeText(2048)).toBe("2.0 KiB");
    expect(sizeText(1_048_575)).toBe("1023.9 KiB");
    expect(sizeText(10_485_760)).toBe("10.0 MiB");
  });

  test("a refusal names the file and then the rule", () => {
    expect(refusalText("a.sh", "the type of the file is not allowed")).toBe(
      "a.sh: the type of the file is not allowed",
    );
  });
});

describe("base64", () => {
  test("bytes of a part round trip, a large part included", () => {
    const bytes = Uint8Array.from({ length: 524_288 }, (_, i) => i % 251);
    expect(bytesOf(base64Of(bytes))).toEqual(bytes);
    expect(base64Of(new Uint8Array())).toBe("");
  });
});
