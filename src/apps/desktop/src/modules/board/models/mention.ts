// SPDX-License-Identifier: AGPL-3.0-or-later

/** An agent that a comment can mention. */
export interface MentionAgent {
  id: string;
  name: string;
}

const MENTION_SCHEME = "mention:";
/** The `@` that opens the list starts the line or follows a space or an open
 * bracket, so an address such as `a@b.c` opens none. */
const OPEN_MENTION = /(?:^|[\s(])@([^@\n]{0,40})$/;
const MAX_SHOWN_AGENTS = 8;

/** The address that a mention of the agent has in the kept text (0090/D15). */
export const mentionAddress = (agentId: string): string =>
  `${MENTION_SCHEME}${agentId}`;

/** The agent id of a mention address, or null for another address. */
export const mentionedAgentId = (address: string): string | null =>
  address.startsWith(MENTION_SCHEME)
    ? address.slice(MENTION_SCHEME.length)
    : null;

/** What the person typed after the open `@` before the caret, or null when
 * there is none. */
export const mentionQuery = (textBeforeCaret: string): string | null =>
  OPEN_MENTION.exec(textBeforeCaret)?.[1] ?? null;

/** The agents whose name holds the typed letters; a name that starts with them
 * comes first. */
export function matchingAgents(
  agents: readonly MentionAgent[],
  query: string,
): MentionAgent[] {
  const letters = query.toLowerCase();
  const isMatch = (agent: MentionAgent): boolean =>
    agent.name.toLowerCase().includes(letters);
  const isStart = (agent: MentionAgent): boolean =>
    agent.name.toLowerCase().startsWith(letters);
  const matches = agents.filter(isMatch);
  return [
    ...matches.filter(isStart),
    ...matches.filter((agent) => !isStart(agent)),
  ].slice(0, MAX_SHOWN_AGENTS);
}
