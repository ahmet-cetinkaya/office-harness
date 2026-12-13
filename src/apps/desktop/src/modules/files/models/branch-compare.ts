// SPDX-License-Identifier: AGPL-3.0-or-later

import { SHORT_COMMIT_LENGTH } from "../../agent";
import { visibleLine, type ChangedFile } from "./file-view";

/** The largest commit count the office sends exactly (contract 0062). */
export const COUNT_CAP = 10_000;

export const CHOICE_GROUP_NAME = "Changes shown";
export const NO_SHARED_HISTORY_TEXT =
  "The local history holds no commit that the base and the checkout share.";
export const NO_COMMIT_TEXT = "The checkout has no commit.";
export const NO_CONTENT_CHANGE_TEXT = "No change in content.";
export const NO_CHANGE_AGAINST_BASE_TEXT = "No change against base";

export type ChangesChoice = "since_last_commit" | "against_base";

export const DEFAULT_CHANGES_CHOICE: ChangesChoice = "since_last_commit";

export const CHANGES_CHOICES: readonly ChangesChoice[] = [
  "since_last_commit",
  "against_base",
];

const CHOICE_LABELS: Record<ChangesChoice, string> = {
  since_last_commit: "Since last commit",
  against_base: "Against base",
};

export type BaseKind = "branch" | "commit";

export type ComparedTip =
  { kind: "branch"; name: string } | { kind: "detached"; commit: string };

export interface ComparedAnswer {
  state: "compared";
  base: string;
  base_kind: BaseKind;
  tip: ComparedTip;
  agent_branch: string;
  tip_is_agent_branch: boolean;
  merge_base: string;
  merge_base_ambiguous: boolean;
  ahead: number;
  ahead_more: boolean;
  behind: number;
  behind_more: boolean;
  files: ChangedFile[];
  more: number;
  read_at: number;
}

export interface StoppedAnswer {
  state: "base_missing" | "no_shared_history";
  base: string;
  base_kind: BaseKind;
  read_at: number;
}

export interface NoCommitAnswer {
  state: "no_commit";
  read_at: number;
}

export type BranchComparison = ComparedAnswer | StoppedAnswer | NoCommitAnswer;

/** The value that Left or Right selects from the current one, or null for another key. */
export function nextChangesChoice(
  current: ChangesChoice,
  key: string,
): ChangesChoice | null {
  const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1 };
  const step = steps[key];
  if (step === undefined) return null;
  const count = CHANGES_CHOICES.length;
  const index = CHANGES_CHOICES.indexOf(current);
  return CHANGES_CHOICES[(index + step + count) % count];
}

/** The label of one value of the choice. */
export function choiceLabel(choice: ChangesChoice): string {
  return CHOICE_LABELS[choice];
}

/** The accessible name of the choice group; it holds the selected value. */
export function choiceGroupName(selected: ChangesChoice): string {
  return `${CHOICE_GROUP_NAME}: ${choiceLabel(selected)}`;
}

/** A commit id as the details tab shows a commit base. */
export function shortCommit(commit: string): string {
  return commit.slice(0, SHORT_COMMIT_LENGTH);
}

/** The base as 0010 shows it: a branch by name, a commit by its short id. */
export function baseText(base: string, kind: BaseKind): string {
  return kind === "commit" ? shortCommit(base) : visibleLine(base);
}

function tipText(tip: ComparedTip): string {
  return tip.kind === "branch"
    ? visibleLine(tip.name)
    : `detached at ${shortCommit(tip.commit)}`;
}

/** A commit count: exact up to the cap, else "more than 10,000". */
export function commitCountText(count: number, isMore: boolean): string {
  if (isMore) return `more than ${COUNT_CAP.toLocaleString("en-US")} commits`;
  return count === 1 ? "1 commit" : `${count.toLocaleString("en-US")} commits`;
}

function mergeBaseText(answer: ComparedAnswer): string {
  const short = shortCommit(answer.merge_base);
  return answer.merge_base_ambiguous
    ? `${short} (more than one merge base exists)`
    : short;
}

/** The lines above the list of a made comparison (FR-002), as plain text. */
export function comparisonHeader(answer: ComparedAnswer): string[] {
  const lines = [
    `Base: ${baseText(answer.base, answer.base_kind)}`,
    `Tip: ${tipText(answer.tip)}`,
    `Merge base: ${mergeBaseText(answer)}`,
    `Ahead: ${commitCountText(answer.ahead, answer.ahead_more)}`,
    `Behind: ${commitCountText(answer.behind, answer.behind_more)}`,
  ];
  if (!answer.tip_is_agent_branch) {
    lines.push(
      `The checkout is on ${tipText(answer.tip)}, not on the agent's branch ${visibleLine(answer.agent_branch)}.`,
    );
  }
  return lines;
}

/** The empty state: names the base and the tip, and the net-zero commits (FR-006). */
export function emptyAgainstBaseText(answer: ComparedAnswer): string {
  const named = `${NO_CHANGE_AGAINST_BASE_TEXT}: ${baseText(answer.base, answer.base_kind)} and ${tipText(answer.tip)}.`;
  if (answer.ahead === 0 && !answer.ahead_more) return named;
  const ahead = commitCountText(answer.ahead, answer.ahead_more);
  return `${named} The branch is ${ahead} ahead with no net change inside the root.`;
}

/** The text of a state that shows no list and no counts (FR-005). */
export function stoppedText(answer: StoppedAnswer | NoCommitAnswer): string {
  if (answer.state === "no_commit") return NO_COMMIT_TEXT;
  if (answer.state === "no_shared_history") return NO_SHARED_HISTORY_TEXT;
  return `The base ${baseText(answer.base, answer.base_kind)} cannot be found.`;
}
