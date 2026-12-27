// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError, type CoreClient } from "../../../core/api";
import type { DeleteQuestion, DeleteTarget } from "../models/delete-question";

const REQUEST_FAILED = "The request failed.";

/**
 * The number of memory entries in one delete question. While the question is
 * open the office lets no agent write to the memory that the delete takes, so
 * `close` belongs to each open question, whatever ended it.
 */
export function createDeleteQuestion(client: CoreClient, target: DeleteTarget) {
  let questionId: string | null = null;
  let isClosed = false;

  function closeAtOffice(): void {
    if (questionId === null) return;
    // The office ends each question by itself after 5 minutes, so a close that
    // fails needs no answer from the person.
    client
      .sendRequest("memory.delete_question.close", { question_id: questionId })
      .catch(() => {});
    questionId = null;
  }

  return {
    /** Counts the entries and holds the number until `close`. */
    open: async (): Promise<DeleteQuestion> => {
      try {
        const answer = (await client.sendRequest(
          "memory.delete_question.open",
          { ...target },
        )) as { question_id: string; entry_count: number };
        questionId = answer.question_id;
        // The person cancelled while the office still counted.
        if (isClosed) closeAtOffice();
        return { phase: "counted", entryCount: answer.entry_count };
      } catch (rejection) {
        return {
          phase: "failed",
          reason: toCoreRequestError(rejection).message || REQUEST_FAILED,
        };
      }
    },

    close: (): void => {
      isClosed = true;
      closeAtOffice();
    },
  };
}

export type DeleteQuestionController = ReturnType<typeof createDeleteQuestion>;
