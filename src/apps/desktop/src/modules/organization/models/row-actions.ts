// SPDX-License-Identifier: AGPL-3.0-or-later

import { isActive } from "../../agent";
import { ASLEEP_STATUS } from "../../sleep";
import type { OrganizationRow } from "./organization-tree";

/** One action of a row action menu (FR-007). */
export type RowActionId =
  | "open"
  | "new_team"
  | "new_agent"
  | "new_member"
  | "from_template"
  | "rename"
  | "move_to"
  | "make_lead"
  | "change_lead"
  | "start"
  | "wake"
  | "stop"
  | "end_temp"
  | "archive"
  | "delete_team"
  | "delete_project";

/** The menu groups, in menu order, each set off by a separator (design). */
const GROUP_ORDER = ["run", "place", "add", "remove"] as const;
export type RowActionGroup = (typeof GROUP_ORDER)[number];

export interface RowAction {
  id: RowActionId;
  label: string;
  group: RowActionGroup;
  /** A remove action, which the menu marks with the danger tone. */
  isDanger: boolean;
}

/** Where a row action menu opens: the row, the menu sign, or the pointer. */
export type MenuAnchor = HTMLElement | { getBoundingClientRect: () => DOMRect };

type ActionRow = Pick<OrganizationRow, "kind" | "agent" | "place">;

const LABEL: Record<RowActionId, string> = {
  open: "Open",
  new_team: "New team",
  new_agent: "New agent",
  new_member: "New member",
  from_template: "From template",
  rename: "Rename",
  move_to: "Move to",
  make_lead: "Make lead",
  change_lead: "Change lead",
  start: "Start",
  wake: "Wake",
  stop: "Stop",
  end_temp: "End temp",
  archive: "Archive",
  delete_team: "Delete team",
  delete_project: "Delete project",
};

const GROUP: Record<RowActionId, RowActionGroup> = {
  open: "run",
  start: "run",
  wake: "run",
  stop: "run",
  end_temp: "run",
  rename: "place",
  move_to: "place",
  make_lead: "place",
  change_lead: "place",
  new_team: "add",
  new_agent: "add",
  new_member: "add",
  from_template: "add",
  archive: "remove",
  delete_team: "remove",
  delete_project: "remove",
};

/** The actions in menu order: by group, then in the order given. */
function actionsOf(ids: readonly RowActionId[]): RowAction[] {
  const rank = (id: RowActionId) => GROUP_ORDER.indexOf(GROUP[id]);
  return [...ids]
    .sort((first, second) => rank(first) - rank(second))
    .map((id) => ({
      id,
      label: LABEL[id],
      group: GROUP[id],
      isDanger: GROUP[id] === "remove",
    }));
}

/**
 * The actions of a row's menu, in menu order (FR-007). An agent's Rename
 * comes with the agent edit request.
 */
export function rowActions(row: ActionRow): RowAction[] {
  switch (row.kind) {
    case "project":
      return actionsOf([
        "new_team",
        "new_agent",
        "from_template",
        "rename",
        "delete_project",
      ]);
    case "team":
      return actionsOf([
        "rename",
        "move_to",
        "change_lead",
        "new_member",
        "from_template",
        "delete_team",
      ]);
    case "agent":
      return row.agent === null ? [] : actionsOf(agentActionIds(row));
    default:
      return [];
  }
}

function agentActionIds(row: ActionRow): RowActionId[] {
  const agent = row.agent;
  if (agent === null) return [];
  const isTemp = row.place === "temp";
  const ids: RowActionId[] = ["open"];
  if (row.place === "member" || row.place === "none") {
    ids.push("move_to", "make_lead");
  }
  if (row.place === "lead") ids.push("change_lead");
  if (row.place === "ceo") ids.push("new_team");
  if (isActive(agent.status)) ids.push(isTemp ? "end_temp" : "stop");
  else if (agent.status === ASLEEP_STATUS) ids.push("wake");
  else ids.push("start");
  if (!isTemp) ids.push("archive");
  return ids;
}

/** The action of the Delete key on a row (FR-008), or null. */
export function removeAction(row: ActionRow): RowActionId | null {
  switch (row.kind) {
    case "project":
      return "delete_project";
    case "team":
      return "delete_team";
    case "agent":
      return row.place === "temp" ? "end_temp" : "archive";
    default:
      return null;
  }
}
