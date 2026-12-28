// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  cardsIn,
  COLUMNS,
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
