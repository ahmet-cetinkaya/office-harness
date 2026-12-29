// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { ProtectionState, ProtectionView } from "./protection";
import {
  readSharedService,
  SHARED_SERVICE_TEXT,
  sharedServiceLine,
} from "./shared-service";

const read = (state: ProtectionState): ProtectionView => ({
  kind: "read",
  protection: { state, reason: null },
});

describe("shared service", () => {
  test("only a plain yes of the server counts as a running service", () => {
    expect(readSharedService({ runs: true })).toBe(true);
    for (const answer of [{ runs: false }, { runs: "true" }, {}, null, true]) {
      expect(readSharedService(answer)).toBe(false);
    }
  });

  test("the line shows only while a session and the service run", () => {
    expect(sharedServiceLine(read("hidden_file_reads"), true)).toBe(
      SHARED_SERVICE_TEXT,
    );
    expect(sharedServiceLine(read("not_hidden"), true)).toBe(
      SHARED_SERVICE_TEXT,
    );
    expect(sharedServiceLine(read("hidden_file_reads"), false)).toBe("");
    expect(sharedServiceLine(read("no_session"), true)).toBe("");
    expect(sharedServiceLine({ kind: "loading" }, true)).toBe("");
    expect(sharedServiceLine({ kind: "failed" }, true)).toBe("");
  });
});
