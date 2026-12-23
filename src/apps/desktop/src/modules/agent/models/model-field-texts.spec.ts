// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  choiceTextsOf,
  levelNotes,
  levelsOf,
  modelNotes,
  type ModelSettings,
} from "./model-field-texts";

const CONFIGURATION = "OPENCODE_CONFIG_CONTENT";

function settings(
  program: string,
  argumentsText: string,
  other: Partial<ModelSettings> = {},
): ModelSettings {
  return {
    program,
    argumentsText,
    flags: [],
    environment: [],
    isExistingAgent: false,
    ...other,
  };
}

describe("the closed fields", () => {
  test("show the values, the program default, and an option without a value", () => {
    expect(choiceTextsOf("claude --model opus --effort high")).toEqual({
      model: "opus",
      level: "high",
    });
    expect(choiceTextsOf("codex --search")).toEqual({
      model: "Program default",
      level: "Program default",
    });
    expect(choiceTextsOf("claude --model --effort")).toEqual({
      model: "The option has no name",
      level: "The option has no value",
    });
    expect(choiceTextsOf("opencode --model p/m#")).toEqual({
      model: "p/m",
      level: "The option has no value",
    });
    expect(choiceTextsOf("my-cli --model a")).toBeNull();
  });
});

describe("the levels that need no ask (0103/FR-005)", () => {
  test("follow the order of each program", () => {
    expect(levelsOf("claude").join()).toBe("low,medium,high,xhigh,max");
    expect(levelsOf("agy").join()).toBe("none,low,medium,high,xhigh,max");
    expect(levelsOf("pi").join()).toBe("off,minimal,low,medium,high,xhigh,max");
    expect(levelsOf("codex")).toEqual([]);
    expect(levelsOf("opencode")).toEqual([]);
  });

  test("a level that is not offered is named, but not for OpenCode", () => {
    expect(levelNotes(settings("claude", "--effort odd"))).toEqual([
      "odd is not in the list.",
      "Not every model has each level.",
    ]);
    expect(levelNotes(settings("claude", "--effort low"))).toHaveLength(1);
    expect(levelNotes(settings("opencode", "--model p/m#odd"))).toEqual([
      expect.stringContaining("provider/model#high"),
    ]);
  });
});

describe("the texts under the fields (0103/FR-003)", () => {
  test("a repeated option says how many times it is there", () => {
    const repeated = settings("claude", "--model a --model b --effort low");
    expect(modelNotes(repeated)[0]).toContain("name the model 2 times");
    expect(levelNotes(repeated)).toHaveLength(1);
  });

  test("unreadable arguments give one reason at each field", () => {
    const unreadable = settings("claude", '--model "a');
    expect(modelNotes(unreadable)).toEqual(levelNotes(unreadable));
    expect(modelNotes(unreadable)).toEqual([
      expect.stringContaining("quotation mark is not closed"),
    ]);
  });

  test("options in the flags of the office additions are named", () => {
    const flags = ["--model", "a b", "--effort=low"];
    const withFlags = settings("claude", "", { flags });
    expect(modelNotes(withFlags)[0]).toContain("set a model too");
    expect(levelNotes(withFlags)[0]).toContain("set a thinking level too");
  });

  test("an existing agent says when a change is used", () => {
    const isExistingAgent = true;
    expect(modelNotes(settings("claude", "", { isExistingAgent }))).toEqual([
      "Used from the next start, also for a continued session.",
    ]);
    expect(modelNotes(settings("opencode", "", { isExistingAgent }))[0]).toBe(
      "Used from the next new session.",
    );
  });
});

describe("the model of OpenCode (0103/FR-009)", () => {
  const notesWith = (argumentsText: string, value: string | null) =>
    modelNotes(
      settings("opencode", argumentsText, {
        environment: [{ name: CONFIGURATION, value }],
      }),
    ).join(" ");

  test("a model of the inline configuration is named, never its text", () => {
    const value = `{
      // the "model": of the team
      "url": "http://a//b", /* , */
      "model": "p/secret",
    }`;
    const notes = notesWith("--model p/m", value);
    expect(notes).toContain(`in place of the model in ${CONFIGURATION}`);
    expect(notes).not.toContain("p/secret");
  });

  test("nothing is said without a model on both sides", () => {
    for (const value of [null, "", "[]", "{", '{"a":{"model":"p/x"}}'])
      expect(notesWith("--model p/m", value)).not.toContain(CONFIGURATION);
    expect(notesWith("", '{"model":"p/x"}')).not.toContain(CONFIGURATION);
  });

  test("a named server may ignore the model", () => {
    const named = settings("opencode", "--model p/m --server=http://x");
    expect(modelNotes(named)[0]).toContain("may ignore the model");
    const inFlags = settings("opencode", "--model p/m", {
      flags: ["--server", "http://x"],
    });
    expect(modelNotes(inFlags)[0]).toContain("may ignore the model");
    const noModel = settings("opencode", "--server http://x");
    expect(modelNotes(noModel)).toHaveLength(1);
  });
});
