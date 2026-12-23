// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import sharedCases from "../../../../../../modules/agent/domain/src/services/model_options.cases.json";
import {
  readModelChoice,
  withLevel,
  withModel,
  type ModelChoice,
} from "./model-options";

interface SharedCase extends ModelChoice {
  program: string;
  arguments: string;
  picks: {
    field: string;
    value: string | null;
    arguments: string;
  }[];
}

describe("the shared cases of the option table (0103/SC-002)", () => {
  for (const shared of sharedCases as SharedCase[]) {
    const { program, arguments: typed, model, level, picks } = shared;
    test(`${program} ${typed}`, () => {
      expect(readModelChoice(program, typed)).toEqual({ model, level });
      for (const pick of picks) {
        const change = pick.field === "model" ? withModel : withLevel;
        const changed = change(program, typed, pick.value);
        expect({ ...pick, arguments: changed }).toEqual(pick);
      }
    });
  }
});

describe("arguments without a model option to read", () => {
  test("an open quotation mark cannot be read and stays as typed", () => {
    expect(readModelChoice("claude", '--model "a')).toBeNull();
    expect(withModel("claude", '--model "a', "b")).toBe('--model "a');
    expect(withLevel("claude", '--model "a', "high")).toBe('--model "a');
  });

  test("an unknown program chooses nothing and keeps its arguments", () => {
    const nothing = { model: null, level: null };
    expect(readModelChoice("my-cli", "--model a")).toEqual(nothing);
    expect(withModel("my-cli", "--model a", "b")).toBe("--model a");
    expect(withLevel("my-cli", "--model a", "high")).toBe("--model a");
  });
});

test("Program default in both fields gives the arguments from before (0103/SC-001)", () => {
  for (const program of ["claude", "codex", "agy", "opencode", "pi"]) {
    const typed = '--x "a  b"';
    const chosen = withLevel(program, withModel(program, typed, "p/m"), "high");
    expect(chosen).not.toBe(typed);
    expect(withModel(program, withLevel(program, chosen, null), null)).toBe(
      typed,
    );
  }
});

test("a quotation mark that opens inside the old value leaves with it", () => {
  expect(withModel("claude", '--x --model=a"a b" --y', "n")).toBe(
    "--x --model=n --y",
  );
  expect(withModel("claude", '"--model=a"b --y', "n")).toBe("--model=n --y");
});

test("an option without a value takes no word when its neighbour leaves", () => {
  const changed = withLevel("claude", "--model --effort high text", null);
  expect(changed).toBe("--model= text");
  expect(readModelChoice("claude", changed)?.model).toEqual({
    value: null,
    count: 1,
  });
});

test("a model option that names only a level leaves with the level", () => {
  expect(withLevel("opencode", "--x --model #low text", null)).toBe("--x text");
});
