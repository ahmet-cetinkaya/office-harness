// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent } from "../modules/agent";
import {
  answerStateText,
  NO_ANSWER,
  type NeedsYouItem,
} from "../modules/needs-you";

/** The answer state of each item by agent id, to compare with the next list. */
export type KnownAnswers = ReadonlyMap<string, string>;

// The place and the wait reason move often while an answer waits; only a new
// state or a new reason of the state is worth saying.
function answerKey(item: NeedsYouItem): string {
  const answer = item.answer ?? NO_ANSWER;
  return `${answer.state}|${answer.reason ?? ""}`;
}

export function answersOf(items: readonly NeedsYouItem[]): KnownAnswers {
  return new Map(items.map((item) => [item.agent_id, answerKey(item)]));
}

/**
 * One text for each item whose answer state differs from the known one and
 * is not "none", in the order of the items. An item the known answers lack is
 * new, not changed, so it says nothing: the first load stays quiet. An answer
 * that leaves with its item says nothing either.
 */
export function answerChangeTexts(
  known: KnownAnswers,
  items: readonly NeedsYouItem[],
  agents: readonly Agent[],
): string[] {
  return items.flatMap((item) => {
    const before = known.get(item.agent_id);
    const agent = agents.find((candidate) => candidate.id === item.agent_id);
    if (before === undefined || before === answerKey(item)) return [];
    const text = answerStateText(item.answer ?? NO_ANSWER);
    if (agent === undefined || text === null) return [];
    return [`${agent.name}, ${text}`];
  });
}
