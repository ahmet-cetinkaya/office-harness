// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent } from "../modules/agent";
import {
  NO_ANSWER,
  type ItemAnswer,
  type NeedsYouItem,
} from "../modules/needs-you";
import { answerChangeTexts, answersOf } from "./answer-announcements";

function agent(id: string, name: string): Agent {
  return {
    id,
    name,
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 0,
    last_line: null,
  };
}

function item(agentId: string, answer: Partial<ItemAnswer> = {}): NeedsYouItem {
  return {
    agent_id: agentId,
    kind: "report",
    detail: null,
    first_event_at: 1,
    latest_at: 1,
    origin_notification_id: null,
    report: null,
    answer: { ...NO_ANSWER, ...answer },
  };
}

const AGENTS = [agent("a", "Ada"), agent("b", "Bo")];

describe("answerChangeTexts", () => {
  test("a new answer state is said once, with the agent's name", () => {
    const known = answersOf([item("a")]);
    const next = [item("a", { state: "waits", place: 2 })];

    expect(answerChangeTexts(known, next, AGENTS)).toEqual([
      "Ada, Answer waits, place 2",
    ]);
    expect(answerChangeTexts(answersOf(next), next, AGENTS)).toEqual([]);
  });

  test("a moved place or a new wait reason says nothing", () => {
    const known = answersOf([item("a", { state: "waits", place: 2 })]);
    const next = [
      item("a", {
        state: "waits",
        place: 1,
        wait_reason: { code: "ready", status: null, count: null },
      }),
    ];
    expect(answerChangeTexts(known, next, AGENTS)).toEqual([]);
  });

  test("each state has its words, and a new reason is a change", () => {
    const known = answersOf([item("a"), item("b")]);
    const next = [
      item("a", { state: "typed_not_sent", reason: "typed" }),
      item("b", { state: "not_delivered", reason: "withdrawn by the person" }),
    ];

    expect(answerChangeTexts(known, next, AGENTS)).toEqual([
      "Ada, Answer typed but not sent: open the terminal to send or clear it",
      "Bo, Answer not delivered: withdrawn by the person",
    ]);
  });

  test("the first load, a new item, and a leaving answer say nothing", () => {
    const waiting = [item("a", { state: "waits" })];
    expect(answerChangeTexts(new Map(), waiting, AGENTS)).toEqual([]);
    expect(answerChangeTexts(answersOf(waiting), [item("a")], AGENTS)).toEqual(
      [],
    );
    expect(answerChangeTexts(answersOf(waiting), [], AGENTS)).toEqual([]);
  });
});
