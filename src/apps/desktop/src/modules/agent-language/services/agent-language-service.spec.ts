// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import { reportSystemLanguage } from "./agent-language-service";

/** An office that stores `stored` as the system language. */
function officeWith(stored: string) {
  const writes: unknown[] = [];
  let requests = 0;
  const client = {
    sendRequest: async (kind: string, fields: unknown) => {
      requests += 1;
      if (kind === "settings.get") return { value: stored };
      writes.push(fields);
      return null;
    },
  } as unknown as CoreClient;
  return { client, writes, requestCount: () => requests };
}

describe("the report of the system language", () => {
  test("writes a language that differs from the stored one", async () => {
    const office = officeWith("");
    await reportSystemLanguage(office.client, "tr-TR");
    expect(office.writes).toEqual([{ key: "system_language", value: "tr" }]);
  });

  test("writes nothing when the office has it already", async () => {
    const office = officeWith("tr");
    await reportSystemLanguage(office.client, "tr-TR");
    expect(office.writes).toEqual([]);
  });

  test("forgets the earlier one for a language that is not in the list", async () => {
    const office = officeWith("tr");
    await reportSystemLanguage(office.client, "is-IS");
    expect(office.writes).toEqual([{ key: "system_language", value: "" }]);
  });

  test("sends nothing when the web view reports no language", async () => {
    const office = officeWith("tr");
    await reportSystemLanguage(office.client, undefined);
    expect(office.requestCount()).toBe(0);
  });
});
