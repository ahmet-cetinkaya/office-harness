// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  UNREADABLE_ANSWER_REASON,
  UNREADABLE_RUNNING_VERSION_REASON,
  UNREADABLE_TAG_REASON,
  updateStateOf,
  updateStateText,
} from "./update-check";

const RELEASE_PAGE =
  "https://github.com/ahmet-cetinkaya/office-harness/releases/tag/v0.2.0";

function releaseTagged(tag: string): { kind: "release"; body: unknown } {
  return { kind: "release", body: { tag_name: tag, html_url: RELEASE_PAGE } };
}

describe("updateStateOf", () => {
  test("a newer release is available, with its page", () => {
    expect(updateStateOf("0.1.0", releaseTagged("v0.2.0"))).toEqual({
      kind: "available",
      version: "0.2.0",
      releaseUrl: RELEASE_PAGE,
    });
  });

  test("an equal or older release, and no release, are up to date", () => {
    expect(updateStateOf("0.2.0", releaseTagged("v0.2.0"))).toEqual({
      kind: "up-to-date",
    });
    expect(updateStateOf("0.3.0-rc.1", releaseTagged("v0.2.0"))).toEqual({
      kind: "up-to-date",
    });
    expect(updateStateOf("0.1.0", { kind: "no-release" })).toEqual({
      kind: "up-to-date",
    });
  });

  test("a release ranks above the pre-release that runs", () => {
    expect(updateStateOf("0.2.0-rc.1", releaseTagged("v0.2.0")).kind).toBe(
      "available",
    );
  });

  test("errors and unreadable answers fail with a reason", () => {
    expect(updateStateOf("0.1.0", { kind: "http-error", status: 403 })).toEqual(
      { kind: "failed", reason: "GitHub answered with HTTP 403." },
    );
    expect(
      updateStateOf("0.1.0", { kind: "unreachable", reason: "Offline." }),
    ).toEqual({ kind: "failed", reason: "Offline." });
    expect(updateStateOf("0.1.0", { kind: "release", body: "text" })).toEqual({
      kind: "failed",
      reason: UNREADABLE_ANSWER_REASON,
    });
    expect(updateStateOf("0.1.0", releaseTagged("nightly"))).toEqual({
      kind: "failed",
      reason: UNREADABLE_TAG_REASON,
    });
    expect(updateStateOf("dev", releaseTagged("v0.2.0"))).toEqual({
      kind: "failed",
      reason: UNREADABLE_RUNNING_VERSION_REASON,
    });
  });
});

describe("updateStateText", () => {
  test("names each state in one line", () => {
    expect(updateStateText({ kind: "up-to-date" })).toStartWith("Up to date");
    expect(
      updateStateText({
        kind: "available",
        version: "0.2.0",
        releaseUrl: RELEASE_PAGE,
      }),
    ).toBe("Version 0.2.0 is available.");
    expect(updateStateText({ kind: "failed", reason: "Offline." })).toBe(
      "Check failed. Offline.",
    );
  });
});
