// SPDX-License-Identifier: AGPL-3.0-or-later

import { countAgentsText } from "../../hierarchy";

/** What the archive question says about the agents it covers (0044 design, "Archive question"). */
export interface ArchiveFacts {
  name: string;
  /** The agents archived with the agent, not counting it. */
  belowCount: number;
  tempNames: readonly string[];
  teamNames: readonly string[];
  isCeo: boolean;
}

export const ARCHIVE_SET_CHANGED_TEXT =
  "The agents changed. The question shows the current ones.";
export const RESTORE_CEO_EXISTS_TEXT = "The office already has a CEO.";

const KEPT_TEXT =
  "The archived agents stop. They keep their sessions, files, memory, record, and secret grants. You can restore them.";
const CEO_KEEPS_TEXT = "Agents without a role stay active.";
const RESTORE_HOLDS_TEXT =
  "Schedules that the archive switched off stay off. Holds stay on.";

function listText(names: readonly string[]): string {
  if (names.length < 2) return names.join("");
  return `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

function tempsText(names: readonly string[]): string {
  const subject =
    names.length === 1
      ? "1 temp below them ends"
      : `${names.length} temps below them end`;
  return `${subject}: ${names.join(", ")}.`;
}

function teamsText(names: readonly string[]): string {
  return names.length === 1
    ? `The team ${names[0]} goes to the archive with its lead.`
    : `The teams ${listText(names)} go to the archive with their leads.`;
}

/** The title and the paragraphs of the archive question; each paragraph only where it applies. */
export function archiveQuestionText(facts: ArchiveFacts): {
  title: string;
  paragraphs: string[];
} {
  const total = facts.belowCount + 1;
  const covered =
    facts.belowCount === 0
      ? `${facts.name} goes to the archive.`
      : `${facts.name} and ${countAgentsText(facts.belowCount)} below it go to the archive, ${countAgentsText(total)} in all.`;
  return {
    title: `Archive ${facts.name}?`,
    paragraphs: [
      covered,
      ...(facts.tempNames.length === 0 ? [] : [tempsText(facts.tempNames)]),
      ...(facts.teamNames.length === 0 ? [] : [teamsText(facts.teamNames)]),
      KEPT_TEXT,
      ...(facts.isCeo ? [CEO_KEEPS_TEXT] : []),
    ],
  };
}

/** The sentence that the window speaks after an archive. */
export function archivedText(name: string, belowCount: number): string {
  return belowCount === 0
    ? `${name} was archived.`
    : `${name} and ${countAgentsText(belowCount)} were archived.`;
}

/** What a refused archive did before one of its stops failed. */
export interface StopFailedFacts {
  name: string;
  /** The agents and temps whose stop failed. */
  failedNames: readonly string[];
  /** The other agents of the set: the office tried every stop, so they are stopped. */
  stoppedNames: readonly string[];
  /** The temps below the set that the office ended before it refused. */
  endedTempNames: readonly string[];
}

/** The refusal of an archive whose stop failed: nothing was archived, but
 * the other stops and the temp ends of the attempt stay. */
export function stopFailedText(facts: StopFailedFacts): string {
  const refusal = `${facts.name} was not archived because ${listText(facts.failedNames)} did not stop.`;
  const changes = [
    ...(facts.stoppedNames.length === 0
      ? []
      : [
          `${listText(facts.stoppedNames)} ${facts.stoppedNames.length === 1 ? "is" : "are"} stopped`,
        ]),
    ...(facts.endedTempNames.length === 0
      ? []
      : [`${listText(facts.endedTempNames)} ended`]),
  ];
  return changes.length === 0
    ? refusal
    : `${refusal} ${changes.join(", and ")}. Every agent stays active.`;
}

/** What the restore question says about the agents it brings back. */
export interface RestoreFacts {
  name: string;
  belowCount: number;
  teamName: string | null;
  /** The agents that the office will most likely place without a role. */
  withoutTeamNames: readonly string[];
}

/** The title and the paragraphs of the restore question. */
export function restoreQuestionText(facts: RestoreFacts): {
  title: string;
  paragraphs: string[];
} {
  const total = facts.belowCount + 1;
  const covered =
    facts.belowCount === 0
      ? `${facts.name} comes back stopped.`
      : `${facts.name} and ${countAgentsText(facts.belowCount)} of its archive come back, ${countAgentsText(total)} in all. They come back stopped.`;
  return {
    title: `Restore ${facts.name}?`,
    paragraphs: [
      covered,
      ...(facts.teamName === null
        ? []
        : [`The team ${facts.teamName} comes back with its lead.`]),
      ...facts.withoutTeamNames.map(
        (name) => `${name}: no team, because its team is not active.`,
      ),
      RESTORE_HOLDS_TEXT,
    ],
  };
}

/** One restored agent, as the result names it. */
export interface RestoredFact {
  name: string;
  /** The text of the reason, null at its last place. */
  reasonText: string | null;
}

/** The sentences that the window speaks and shows after a restore. */
export function restoredText(
  name: string,
  belowCount: number,
  restored: readonly RestoredFact[],
): string {
  const done =
    belowCount === 0
      ? `${name} was restored.`
      : `${name} and ${countAgentsText(belowCount)} were restored.`;
  const reasons = restored
    .filter((agent) => agent.reasonText !== null)
    .map(
      (agent) =>
        `${agent.name} is now an agent without a role in No team, because ${agent.reasonText}.`,
    );
  return [done, ...reasons].join(" ");
}
