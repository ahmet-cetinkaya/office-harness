// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { CoreRequestError } from "../../../core/api";
import { createAttachmentCopies } from "./attachment-copies";

describe("attachment copies", () => {
  test("a PDF opens from the bytes that the page sends", async () => {
    const opened: Uint8Array[] = [];
    const copies = createAttachmentCopies(async (bytes) => {
      opened.push(bytes);
    });
    expect(await copies.openPdf(Uint8Array.from([1, 2]))).toEqual({
      isDone: true,
      savedName: null,
    });
    expect(opened).toEqual([Uint8Array.from([1, 2])]);
  });

  test("a save names the attachment and the file and answers the saved name", async () => {
    const asked: string[][] = [];
    const copies = createAttachmentCopies(
      async () => {},
      async (id, name) => {
        asked.push([id, name]);
        return "plan.zip";
      },
    );
    expect(await copies.save("a1", "plan.zip")).toEqual({
      isDone: true,
      savedName: "plan.zip",
    });
    expect(asked).toEqual([["a1", "plan.zip"]]);
  });

  test("a closed save dialog is done with no saved name", async () => {
    const copies = createAttachmentCopies(
      async () => {},
      async () => null,
    );
    expect(await copies.save("a1", "x.zip")).toEqual({
      isDone: true,
      savedName: null,
    });
  });

  test("a refusal of the core comes back as its text", async () => {
    const copies = createAttachmentCopies(async () => {
      throw new CoreRequestError("attachment_copy_failed", "not a PDF");
    });
    expect(await copies.openPdf(new Uint8Array())).toEqual({
      isDone: false,
      message: "not a PDF",
    });
  });
});
