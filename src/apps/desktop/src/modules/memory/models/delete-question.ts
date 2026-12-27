// SPDX-License-Identifier: AGPL-3.0-or-later

/** What a delete takes the memory entries of, as `memory.delete_question.open`
 * names it. An agent is the archived agent of a permanent delete. */
export type DeleteTarget =
  { team_id: string } | { project_id: string } | { agent_id: string };

/** The memory entries that go with a delete, while its question shows. */
export type DeleteQuestion =
  | { phase: "counting" }
  | { phase: "counted"; entryCount: number }
  | { phase: "failed"; reason: string };

/** The line that a delete question or its item says (0100/FR-007). */
export function deletedEntriesText(entryCount: number): string {
  if (entryCount === 0) return "No memory entries";
  return entryCount === 1
    ? "1 memory entry is deleted with it"
    : `${entryCount} memory entries are deleted with it`;
}

/** The line under a delete question; `isAskedAgain` after a delete that the
 * office refused because the number was another one. */
export function deleteQuestionText(
  question: DeleteQuestion,
  isAskedAgain: boolean,
): string {
  switch (question.phase) {
    case "counting":
      return "Counting the memory entries";
    case "failed":
      return `The memory entries could not be counted, so nothing can be deleted now: ${question.reason}`;
    case "counted": {
      const text = deletedEntriesText(question.entryCount);
      return isAskedAgain
        ? `The number of memory entries changed. ${text}`
        : text;
    }
  }
}
