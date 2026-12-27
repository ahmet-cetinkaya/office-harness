// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { CoreClient } from "../../../core/api";
import { createDeleteQuestion } from "./delete-question-controller";

const OPEN = "memory.delete_question.open";
const CLOSE = "memory.delete_question.close";
const TEAM = { team_id: "team-web" };

/** A core client whose answer to the open request the test gives. */
function clientWith(answer: () => Promise<unknown>) {
  const sent: [string, unknown][] = [];
  const client = {
    sendRequest: (kind: string, fields: unknown) => {
      sent.push([kind, fields]);
      return kind === OPEN ? answer() : Promise.resolve({});
    },
  } as unknown as CoreClient;
  return { client, sent };
}

const answered = () => Promise.resolve({ question_id: "q-1", entry_count: 12 });

describe("createDeleteQuestion (0100/FR-007)", () => {
  test("it counts the entries, and the close names the question once", async () => {
    const { client, sent } = clientWith(answered);
    const question = createDeleteQuestion(client, TEAM);

    expect(await question.open()).toEqual({ phase: "counted", entryCount: 12 });
    question.close();
    question.close();

    expect(sent).toEqual([
      [OPEN, TEAM],
      [CLOSE, { question_id: "q-1" }],
    ]);
  });

  test("a question that was cancelled during the count is closed after it", async () => {
    let answer: (value: unknown) => void = () => {};
    const { client, sent } = clientWith(
      () => new Promise((resolve) => (answer = resolve)),
    );
    const question = createDeleteQuestion(client, TEAM);

    const opened = question.open();
    question.close();
    answer({ question_id: "q-1", entry_count: 12 });
    await opened;

    expect(sent.at(-1)).toEqual([CLOSE, { question_id: "q-1" }]);
  });

  test("a failed count says why and leaves nothing to close", async () => {
    const { client, sent } = clientWith(() =>
      Promise.reject(new Error("the disk is full")),
    );
    const question = createDeleteQuestion(client, TEAM);

    expect(await question.open()).toEqual({
      phase: "failed",
      reason: "the disk is full",
    });
    question.close();
    expect(sent).toHaveLength(1);
  });
});
