// SPDX-License-Identifier: AGPL-3.0-or-later

import { confirmationText } from "../../agent";
import type { RoleKind } from "./placement";

/** The words a role reads as, in dialogs and refusals (FR-001, FR-003). */
export const ROLE_WORDS: Record<RoleKind, string> = {
  ceo: "CEO",
  lead: "team lead",
  member: "member",
};

/** A role as text. */
export function roleKindText(role: RoleKind): string {
  return ROLE_WORDS[role];
}

/** A count as spoken text: "1 agent", "3 agents". */
export function countAgentsText(count: number): string {
  return count === 1 ? "1 agent" : `${count} agents`;
}

/** The question a delete asks, with the counted descendants (FR-006). */
export function deleteQuestionText(
  agentName: string,
  descendantCount: number,
): { title: string; body: string } {
  const below = countAgentsText(descendantCount);
  const inAll = countAgentsText(descendantCount + 1);
  return {
    title: `Delete ${agentName}?`,
    body:
      descendantCount === 0
        ? `This deletes ${agentName}. The action record keeps the entries.`
        : `This deletes ${agentName} and ${below} below ${agentName}, ${inAll} in all. The action record keeps the entries.`,
  };
}

/** The question a permanent delete of an archived agent asks (0044/FR-007). */
export function permanentDeleteQuestionText(
  agentName: string,
  belowNames: readonly string[],
  teamName: string | null,
): { title: string; body: string } {
  const removed =
    belowNames.length === 0
      ? `This removes ${agentName}, its sessions, office additions, and secret grants.`
      : `This removes ${agentName} and ${countAgentsText(belowNames.length)} below ${agentName} (${belowNames.join(", ")}), ${countAgentsText(belowNames.length + 1)} in all, with their sessions, office additions, and secret grants.`;
  const team =
    teamName === null ? "" : ` The team ${teamName} is removed with its lead.`;
  return {
    title: `Delete ${agentName} permanently?`,
    body: `${removed}${team} This cannot be undone. The action record keeps the entries.`,
  };
}

/** What a done delete says, for the window's live region. */
export function deletedText(agentName: string, belowCount: number): string {
  return belowCount === 0
    ? `${agentName} was deleted.`
    : `${agentName} and ${countAgentsText(belowCount)} were deleted.`;
}

/** Who a stop is for: a temp is ended, and its words say "End temp". */
export interface StopSubject {
  name: string;
  isTemp: boolean;
}

interface StopWords {
  /** "Stop" or "End", as it starts a label. */
  verb: string;
  /** "stop" or "end", in running text. */
  infinitive: string;
  /** "stops" or "ends". */
  thirdPerson: string;
  /** "stopping" or "ending". */
  gerund: string;
}

const STOP_WORDS: StopWords = {
  verb: "Stop",
  infinitive: "stop",
  thirdPerson: "stops",
  gerund: "stopping",
};
const END_WORDS: StopWords = {
  verb: "End",
  infinitive: "end",
  thirdPerson: "ends",
  gerund: "ending",
};

function wordsOf(subject: StopSubject): StopWords {
  return subject.isTemp ? END_WORDS : STOP_WORDS;
}

function aloneConfirmation(subject: StopSubject) {
  return confirmationText(
    { kind: subject.isTemp ? "end_temp" : "stop" },
    subject.name,
  );
}

/** The question a stop asks, with the counted descendants (FR-007). When the
 * agent has descendants the answer is a choice: stop only this agent, or
 * stop it with the agents below it. Each body says what happens, not which
 * wire field carries it. */
export function stopQuestionText(
  subject: StopSubject,
  descendantCount: number,
): { title: string; body: string } {
  const alone = aloneConfirmation(subject);
  if (descendantCount === 0) return { title: alone.title, body: alone.body };
  const words = wordsOf(subject);
  const below = countAgentsText(descendantCount);
  return {
    title: alone.title,
    body: `Only ${subject.name} ${words.thirdPerson}, and ${below} below ${subject.name} keep running. To ${words.infinitive} them too in the same action, choose ${words.gerund} them with it.`,
  };
}

/** The two answers of a stop that has descendants: this agent alone, or with the agents below it. */
export function stopChoiceTexts(
  subject: StopSubject,
  descendantCount: number,
): { label: string; body: string }[] {
  const words = wordsOf(subject);
  const below = countAgentsText(descendantCount);
  return [
    {
      label: `${words.verb} only ${subject.name}`,
      body: `${below} below ${subject.name} keep running.`,
    },
    {
      label: `${words.verb} ${subject.name} and ${below}`,
      body: `The agents below ${words.infinitive} in the same action.`,
    },
  ];
}

/** The label of the button that sends the stop, for the answer picked. */
export function stopConfirmLabel(
  subject: StopSubject,
  descendantCount: number,
  stopsDescendants: boolean,
): string {
  if (descendantCount === 0) return aloneConfirmation(subject).confirmLabel;
  const [alone, withDescendants] = stopChoiceTexts(subject, descendantCount);
  return stopsDescendants ? withDescendants.label : alone.label;
}
