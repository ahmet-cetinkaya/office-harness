// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import { createNeedsYouService } from "./needs-you-service";

const base64 = (bytes: Uint8Array) => Buffer.from(bytes).toString("base64");

/** A client that answers `needs_you.document.read` with the parts in turn. */
function clientOf(parts: unknown[]) {
  const offsets: number[] = [];
  const client = {
    sendRequest: async (_kind: string, fields?: Record<string, unknown>) => {
      offsets.push(fields?.offset as number);
      return parts[Math.min(offsets.length, parts.length) - 1];
    },
  } as unknown as CoreClient;
  return { service: createNeedsYouService(client), offsets };
}

const part = (bytes: Uint8Array, end: boolean, fingerprint = "a") => ({
  data: base64(bytes),
  end,
  size: bytes.length,
  fingerprint,
});

describe("readDocument", () => {
  const bytes = new TextEncoder().encode("Ünï");

  test("joins the parts, also over a character cut in two", async () => {
    const { service, offsets } = clientOf([
      part(bytes.slice(0, 1), false),
      part(bytes.slice(1), true),
    ]);

    expect(await service.readDocument("d1")).toBe("Ünï");
    expect(offsets).toEqual([0, 1]);
  });

  test("starts again when the content changes under it", async () => {
    const { service, offsets } = clientOf([
      part(bytes.slice(0, 2), false, "a"),
      part(bytes.slice(2), true, "b"),
      part(bytes, true, "b"),
    ]);

    expect(await service.readDocument("d1")).toBe("Ünï");
    expect(offsets).toEqual([0, 2, 0]);
  });

  test("gives up on a part that is none or brings nothing", async () => {
    for (const bad of [null, { data: "" }, part(new Uint8Array(), false)]) {
      const { service } = clientOf([bad]);

      await expect(service.readDocument("d1")).rejects.toThrow(
        "the document cannot be shown",
      );
    }
  });
});
