// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  hasPersona,
  isNearPersonaLimit,
  PERSONA_CONTROL_TEXT,
  PERSONA_MAX_CHARACTERS,
  PERSONA_NEAR_LIMIT,
  PERSONA_TOO_LONG_TEXT,
  personaCount,
  personaCountText,
  personaProblem,
} from "./persona";

describe("persona rules", () => {
  test("keeps a persona of exactly 2,000 characters and refuses 2,001", () => {
    expect(personaProblem("a".repeat(PERSONA_MAX_CHARACTERS))).toBeNull();
    expect(personaProblem("a".repeat(PERSONA_MAX_CHARACTERS + 1))).toBe(
      PERSONA_TOO_LONG_TEXT,
    );
  });

  test("counts Unicode scalar values and reads CRLF as one line break", () => {
    expect(personaCount("😀😀")).toBe(2);
    expect(personaCount("a\r\nb")).toBe(3);
    expect(personaProblem("😀".repeat(PERSONA_MAX_CHARACTERS))).toBeNull();
  });

  test("keeps line breaks and refuses every other control character", () => {
    expect(personaProblem("Be brief.\nBe kind.\r\nBe sure.")).toBeNull();
    for (const refused of [
      "a\rb",
      "a\u0000b",
      "a\tb",
      "a\u007fb",
      "a\u0085b",
    ]) {
      expect(personaProblem(refused)).toBe(PERSONA_CONTROL_TEXT);
    }
  });

  test("names the control rule before the length rule", () => {
    const text = `\u0007${"a".repeat(PERSONA_MAX_CHARACTERS + 1)}`;
    expect(personaProblem(text)).toBe(PERSONA_CONTROL_TEXT);
  });

  test("speaks the count only above 1,900", () => {
    expect(isNearPersonaLimit(PERSONA_NEAR_LIMIT)).toBe(false);
    expect(isNearPersonaLimit(PERSONA_NEAR_LIMIT + 1)).toBe(true);
  });

  test("words the count with a thousands separator", () => {
    expect(personaCountText(300)).toBe("300 of 2,000 characters");
    expect(personaCountText(2000)).toBe("2,000 of 2,000 characters");
  });

  test("a blank text is no persona", () => {
    expect(hasPersona(" \n ")).toBe(false);
    expect(hasPersona(" Be brief ")).toBe(true);
  });
});
