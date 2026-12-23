// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  AGENT_LANGUAGES,
  LANGUAGE_CHOICES,
  listedTagOf,
  NO_LANGUAGE,
} from "./agent-languages";

const SERVER_LIST = join(
  import.meta.dir,
  "../../../../../../modules/agent/domain/src/value_objects/agent_language.rs",
);
const SERVER_ROW = /AgentLanguage::new\("([^"]+)", "([^"]+)"\)/g;

describe("the language list", () => {
  test("has the same tags and English names as the server", () => {
    const rows = [...readFileSync(SERVER_LIST, "utf8").matchAll(SERVER_ROW)];
    expect(AGENT_LANGUAGES).toHaveLength(30);
    expect(
      AGENT_LANGUAGES.map(({ tag, englishName }) => [tag, englishName]),
    ).toEqual(rows.map((row) => [row[1], row[2]]));
  });

  test("starts with the system language and names each one twice", () => {
    expect(LANGUAGE_CHOICES[0]).toEqual({
      value: NO_LANGUAGE,
      label: "System language",
    });
    const labels = LANGUAGE_CHOICES.map((choice) => choice.label);
    expect(labels).toContain("Türkçe · Turkish");
    expect(labels).toContain("English");
  });
});

describe("the language that the web view reports", () => {
  test.each([
    ["tr-TR", "tr"],
    ["en", "en"],
    ["pt", "pt-BR"],
    ["pt-BR", "pt-BR"],
    ["pt-PT", "pt-PT"],
    ["pt-AO", "pt-PT"],
    ["zh", "zh-Hans"],
    ["zh-CN", "zh-Hans"],
    ["zh-SG", "zh-Hans"],
    ["zh-TW", "zh-Hant"],
    ["zh-HK", "zh-Hant"],
    ["zh-MO", "zh-Hant"],
    ["zh-Hant-CN", "zh-Hant"],
    ["zh-Hans-HK", "zh-Hans"],
    ["no", "nb"],
    ["nb-NO", "nb"],
    ["nn-NO", "nb"],
    ["iw", "he"],
    ["in", "id"],
  ])("%s is %s", (reported, tag) => {
    expect(listedTagOf(reported)).toBe(tag);
  });

  test("is none when it is known and not in the list", () => {
    expect(listedTagOf("is-IS")).toBe(NO_LANGUAGE);
  });

  test("is not known when the report names no language", () => {
    expect(listedTagOf(undefined)).toBeNull();
    expect(listedTagOf("")).toBeNull();
    expect(listedTagOf("C")).toBeNull();
  });
});
