// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { MeaningOverview } from "./meaning";
import {
  failedText,
  modelSizeText,
  privateNetworkTexts,
  reasonText,
  spokenStateText,
  stateText,
  textsNotice,
} from "./meaning-text";

const ON: MeaningOverview = {
  enabled: true,
  address: "http://127.0.0.1:11434",
  program: "ollama",
  model: "embeddinggemma-2:270m",
  reach: "this_computer",
  state: "preparing",
  reason: null,
  prepared: 340,
  total: 2000,
  failed: 0,
  unknown_secrets: [],
};

describe("the texts of the search by meaning", () => {
  test("say each state (0120, States)", () => {
    expect(stateText({ ...ON, enabled: false, state: "off" })).toBe(
      "Off. Agents search by words.",
    );
    expect(stateText(ON)).toBe(
      "Preparing 340 of 2,000. Searches use words until it is done.",
    );
    expect(stateText({ ...ON, state: "ready" })).toBe("Ready");
    expect(stateText({ ...ON, state: "unavailable" })).toBe(
      "On, but searching by words",
    );
  });

  test("give a reason only while the search by meaning cannot work", () => {
    expect(reasonText(ON)).toBeNull();
    expect(reasonText({ ...ON, reason: "model_unknown" })).toContain(
      "embeddinggemma-2:270m",
    );
  });

  test("name the secrets that the office cannot open, a long list in short", () => {
    const textFor = (unknown_secrets: string[]) =>
      reasonText({ ...ON, reason: "secrets_locked", unknown_secrets });
    expect(textFor(["API_KEY"])).toBe(
      'The office cannot open the secret API_KEY. The card "Secrets", under Security on this page, says why and what to do. Before you delete or replace a lost secret, make sure that no memory entry holds its old value.',
    );
    expect(textFor(["API_KEY", "B"])).toContain("API_KEY and 1 other.");
    expect(textFor(["API_KEY", "B", "C", "D", "E"])).toContain(
      "API_KEY and 4 others.",
    );
  });

  test("are spoken without the numbers of the preparing", () => {
    expect(spokenStateText(ON)).toBe(spokenStateText({ ...ON, prepared: 341 }));
    expect(spokenStateText({ ...ON, state: "ready" })).not.toBe(
      spokenStateText(ON),
    );
  });

  test("say where the texts go, and keep every warning (0120/FR-009)", () => {
    const program = { program: "ollama" } as const;
    const far = textsNotice({
      ...program,
      models: [],
      address: "http://box:1",
      reach: "private_network",
    });
    expect([far.short, ...far.details]).toEqual(
      privateNetworkTexts("http://box:1"),
    );
    expect(far.short).toContain("not encrypted");
    const here = textsNotice({
      ...program,
      models: [],
      address: "http://127.0.0.1:1",
      reach: "this_computer",
    });
    expect(here.short).toContain("on this computer");
    expect(here.details.join(" ")).toContain("is set in that program");
    expect(here.details.join(" ")).toContain("can take its place");
  });

  test("count entries and sizes", () => {
    expect(failedText(1)).toStartWith("1 entry ");
    expect(failedText(1200)).toStartWith("1,200 entries ");
    expect(modelSizeText(319_000_000)).toBe("319 MB");
    expect(modelSizeText(4_680_000_000)).toBe("4.7 GB");
  });
});
