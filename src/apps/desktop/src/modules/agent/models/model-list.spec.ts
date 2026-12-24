// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  failureText,
  listingPresetOf,
  listingText,
  listSourceText,
  matchingModels,
  NOT_ASKED,
  readModelListAnswer,
} from "./model-list";

const MODEL = {
  name: "m-1",
  label: "M One",
  levels: ["low"],
  default_level: "low",
};

describe("the answer of agent.model_list", () => {
  test("is read, each name once, and a broken model is left out", () => {
    const answer = {
      models: [MODEL, MODEL, { label: "x" }, null, { name: "m-2", levels: 5 }],
      read_at: 7,
    };
    expect(readModelListAnswer(answer)).toEqual({
      list: {
        readAt: 7,
        models: [
          { name: "m-1", label: "M One", levels: ["low"], defaultLevel: "low" },
          { name: "m-2", label: null, levels: [], defaultLevel: null },
        ],
      },
      failure: null,
    });
  });

  test("can be a failure alone or with the last known list", () => {
    expect(readModelListAnswer({ failure: "timed_out" })).toEqual({
      list: null,
      failure: "timed_out",
    });
    const both = readModelListAnswer({
      models: [MODEL],
      read_at: 7,
      failure: "timed_out",
    });
    expect(both.list?.models).toHaveLength(1);
    expect(both.failure).toBe("timed_out");
  });
});

describe("the texts of a list (0103/FR-006, FR-008)", () => {
  test("each reason has its own sentence", () => {
    const reasons = [
      "not_found",
      "not_signed_in",
      "no_connection",
      "timed_out",
      "ended_with_error",
      "no_models",
      "unreadable",
      "not_hidden",
      "office",
    ];
    const texts = reasons.map((reason) => failureText("agy", reason));
    expect(new Set(texts).size).toBe(reasons.length);
    expect(texts[1]).toBe(
      "agy is not signed in. Sign in to it in your own terminal, then press Refresh.",
    );
    expect(failureText("pi", "no_models")).toContain("press Refresh");
    expect(failureText("agy", null)).toBeNull();
  });

  test("the state says the ask, the failure, or the count", () => {
    const list = readModelListAnswer({ models: [MODEL], read_at: 0 }).list;
    expect(listingText("pi", NOT_ASKED)).toBe("");
    expect(listingText("pi", { ...NOT_ASKED, isAsking: true })).toBe(
      "Asking pi for its models",
    );
    expect(listingText("pi", { ...NOT_ASKED, list })).toBe("pi lists 1 model.");
    expect(listSourceText("pi", 0, 120_000)).toBe("From pi, 2 min ago");
  });
});

test("only the four programs with a list command have a preset to ask", () => {
  const programs = ["claude", "codex", "agy", "opencode", "pi", "my-cli"];
  expect(programs.map(listingPresetOf)).toEqual([
    null,
    "codex",
    "antigravity",
    "opencode",
    "pi",
    null,
  ]);
});

test("a search looks at the name and the label in any letter case", () => {
  const models = [
    { name: "m-1", label: "Fast One" },
    { name: "fast-2", label: null },
    { name: "m-3", label: "Slow" },
  ];
  expect(matchingModels(models, "FAST").map(({ name }) => name)).toEqual([
    "m-1",
    "fast-2",
  ]);
});
