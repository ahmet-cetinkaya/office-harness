// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  matchingAgents,
  mentionAddress,
  mentionedAgentId,
  mentionQuery,
} from "./mention";

describe("mention address", () => {
  test("holds the id, and another address holds none", () => {
    expect(mentionedAgentId(mentionAddress("a-1"))).toBe("a-1");
    expect(mentionedAgentId("https://a")).toBeNull();
  });
});

describe("mention query", () => {
  test("is the text after an @ that starts a word", () => {
    expect(mentionQuery("@")).toBe("");
    expect(mentionQuery("ask @Ad")).toBe("Ad");
    expect(mentionQuery("(@Release bo")).toBe("Release bo");
  });

  test("an address, a closed line, and a text with no @ open nothing", () => {
    expect(mentionQuery("me@host")).toBeNull();
    expect(mentionQuery("@Ada\nnext")).toBeNull();
    expect(mentionQuery("plain")).toBeNull();
  });
});

describe("matching agents", () => {
  const AGENTS = ["Lead", "Ada", "Release Ada", "Bob"].map((name) => ({
    id: name,
    name,
  }));
  const names = (query: string) =>
    matchingAgents(AGENTS, query).map((agent) => agent.name);

  test("a name that starts with the letters comes before one that holds them", () => {
    expect(names("a")).toEqual(["Ada", "Lead", "Release Ada"]);
    expect(names("ADA")).toEqual(["Ada", "Release Ada"]);
    expect(names("Ada and")).toEqual([]);
  });

  test("at most 8 agents show", () => {
    const many = Array.from({ length: 20 }, (_, index) => ({
      id: `${index}`,
      name: `Agent ${index}`,
    }));
    expect(matchingAgents(many, "")).toHaveLength(8);
  });
});
