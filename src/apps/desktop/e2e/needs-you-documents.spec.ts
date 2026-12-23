// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "@playwright/test";
import { installMockCore } from "./support/mock-core";

const PART_BYTES = 524_288;
const CONTENT = "a".repeat(700 * 1024);

interface Part {
  data: string;
  size: number;
  end: boolean;
  fingerprint: string;
}

test("the faked office serves a kept document in parts", async ({ page }) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { documents: { d1: CONTENT } },
  });
  await page.goto("/");

  const parts = await page.evaluate(async (partBytes) => {
    const { invoke } = (
      window as unknown as {
        __TAURI_INTERNALS__: {
          invoke: (command: string, args: unknown) => Promise<unknown>;
        };
      }
    ).__TAURI_INTERNALS__;
    const read = (offset: number) =>
      invoke("send_request", {
        kind: "needs_you.document.read",
        fields: { document_id: "d1", offset },
      });
    return [await read(0), await read(partBytes)];
  }, PART_BYTES);

  const [first, second] = parts as Part[];
  expect([first.end, second.end]).toEqual([false, true]);
  expect(atob(first.data).length + atob(second.data).length).toBe(
    CONTENT.length,
  );
  expect(first.fingerprint).toBe(second.fingerprint);
});
