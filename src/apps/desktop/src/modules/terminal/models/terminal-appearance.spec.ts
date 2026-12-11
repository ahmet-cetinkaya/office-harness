// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  appearanceFromForm,
  appearanceSummary,
  DEFAULT_APPEARANCE,
  formOf,
  readAppearance,
  storedAppearance,
} from "./terminal-appearance";

describe("terminal appearance", () => {
  test("an empty or broken text keeps every default", () => {
    expect(readAppearance("")).toEqual(DEFAULT_APPEARANCE);
    expect(readAppearance("not json")).toEqual(DEFAULT_APPEARANCE);
    expect(readAppearance("[]")).toEqual(DEFAULT_APPEARANCE);
  });

  test("reads every stored field", () => {
    expect(
      readAppearance(
        '{"font_family": "Fira Code", "font_size": 16, "line_height": 1.2, "cursor_style": "bar"}',
      ),
    ).toEqual({
      fontFamily: "Fira Code",
      fontSize: 16,
      lineHeight: 1.2,
      cursorStyle: "bar",
    });
  });

  test("a field this version cannot read keeps its default", () => {
    expect(
      readAppearance(
        '{"font_size": 40, "line_height": "2", "cursor_style": "beam", "later": 1}',
      ),
    ).toEqual(DEFAULT_APPEARANCE);
  });

  test("a stored font family that could leave its style rule keeps the default", () => {
    expect(readAppearance('{"font_family": "x; } body { color: red"}')).toEqual(
      DEFAULT_APPEARANCE,
    );
    expect(
      readAppearance(JSON.stringify({ font_family: "a".repeat(201) })),
    ).toEqual(DEFAULT_APPEARANCE);
  });

  test("stores only the fields that differ from the defaults", () => {
    expect(storedAppearance(DEFAULT_APPEARANCE)).toBe("");
    expect(
      storedAppearance({
        ...DEFAULT_APPEARANCE,
        fontFamily: "  Fira Code ",
        fontSize: 16,
      }),
    ).toBe('{"font_family":"Fira Code","font_size":16}');
  });

  test("a stored text reads back as the same appearance", () => {
    const appearance = {
      fontFamily: "Fira Code",
      fontSize: 9,
      lineHeight: 2,
      cursorStyle: "underline" as const,
    };
    expect(readAppearance(storedAppearance(appearance))).toEqual(appearance);
  });
});

describe("terminal appearance form", () => {
  test("a valid form names its appearance", () => {
    expect(
      appearanceFromForm({
        fontFamily: " Fira Code ",
        fontSize: "16",
        lineHeight: "1.25",
        cursorStyle: "bar",
      }),
    ).toEqual({
      fontFamily: "Fira Code",
      fontSize: 16,
      lineHeight: 1.25,
      cursorStyle: "bar",
    });
  });

  test.each([
    ["7", "1.5", "text size"],
    ["12.5", "1.5", "text size"],
    ["", "1.5", "text size"],
    ["12", "0.9", "line height"],
    ["12", "two", "line height"],
  ])(
    "size %p and line height %p are refused",
    (fontSize, lineHeight, field) => {
      const result = appearanceFromForm({
        ...formOf(DEFAULT_APPEARANCE),
        fontSize,
        lineHeight,
      });
      expect("problem" in result && result.problem).toContain(field);
    },
  );

  test.each(["Mono; color: red", "Mono} .x {", "a".repeat(201)])(
    "font family %p is refused",
    (fontFamily) => {
      const result = appearanceFromForm({
        ...formOf(DEFAULT_APPEARANCE),
        fontFamily,
      });
      expect("problem" in result && result.problem).toContain("font family");
    },
  );
});

describe("appearanceSummary", () => {
  test("names the app font when the family is empty (0049)", () => {
    expect(appearanceSummary(DEFAULT_APPEARANCE)).toBe(
      "App monospace font, 12 px, line height 1.5, block cursor.",
    );
  });

  test("names a chosen family and every value", () => {
    expect(
      appearanceSummary({
        fontFamily: "Test Mono",
        fontSize: 14,
        lineHeight: 1.2,
        cursorStyle: "bar",
      }),
    ).toBe("Test Mono, 14 px, line height 1.2, bar cursor.");
  });
});
