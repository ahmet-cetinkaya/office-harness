// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  cardsIn,
  COLUMNS,
  visibleCards,
  type Card,
  type CardStatus,
} from "../../modules/board";
import { teamAgentIds, type HierarchyTreeTeam } from "../../modules/hierarchy";

/*
 * The tasks of a team, as the cork board of its floor and the text of the
 * floor show them (0115/FR-001): the cards whose assignee is the lead or a
 * member of the team, in the columns of the Tasks view.
 */

/** The ids of the cards of a team in each column, in the order of the Tasks view. */
export type TeamTasks = Record<CardStatus, readonly string[]>;

export function teamTasksOf(
  team: HierarchyTreeTeam,
  cards: readonly Card[],
): TeamTasks {
  const agentIds = new Set(teamAgentIds(team));
  const teamCards = cards.filter(
    ({ assigneeId }) => assigneeId !== null && agentIds.has(assigneeId),
  );
  const idsIn = (status: CardStatus): string[] =>
    cardsIn(teamCards, status).map(({ id }) => id);
  return {
    todo: idsIn("todo"),
    doing: idsIn("doing"),
    blocked: idsIn("blocked"),
    done: idsIn("done"),
  };
}

/** The number of tasks in each column as text: "Tasks: 3 to do, 2 doing, 0 blocked, 5 done". */
export function teamTasksText(tasks: TeamTasks): string {
  const counts = COLUMNS.map(
    ({ status, label }) => `${tasks[status].length} ${label.toLowerCase()}`,
  );
  return `Tasks: ${counts.join(", ")}`;
}

/** What the Tasks view says after a press on a cork board changed the project choice. */
export function allProjectsShownText(
  projectName: string,
  teamName: string,
): string {
  return `Now showing all projects, because ${projectName} has no tasks of the team ${teamName}.`;
}

/**
 * Whether the project choice of the Tasks view leaves none of the tasks of a
 * team that has some, so that a press on its board would show none of the
 * notes on it (0115/FR-007).
 */
export function isEveryTaskHidden(
  tasks: TeamTasks | null,
  cards: readonly Card[],
  projectChoice: string | null,
): boolean {
  if (tasks === null) return false;
  const taskIds = new Set(COLUMNS.flatMap(({ status }) => tasks[status]));
  const teamCards = cards.filter(({ id }) => taskIds.has(id));
  return (
    teamCards.length > 0 && visibleCards(teamCards, projectChoice).length === 0
  );
}
