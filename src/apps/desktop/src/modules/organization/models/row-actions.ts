// SPDX-License-Identifier: AGPL-3.0-or-later

import { isActive } from "../../agent";
import { ASLEEP_STATUS } from "../../sleep";
import type { OrganizationRow } from "./organization-tree";

/** One action of a row action menu (FR-007). */
export type RowActionId =
  | "open"
  | "new_team"
  | "new_agent"
  | "add_lead"
  | "add_member"
  | "from_template"
  | "rename"
  | "move_to"
  | "make_lead"
  | "change_lead"
  | "start"
  | "wake"
  | "stop"
  | "end_temp"
  | "archive_agent"
  | "restore_agent"
  | "delete_permanently"
  | "delete_team"
  | "delete_project";

/**
 * The menu groups, in menu order, each set off by a separator (design). The
 * floor group holds the entries that a view adds, such as those of a floor.
 */
const GROUP_ORDER = ["run", "place", "add", "remove", "floor"] as const;
export type RowActionGroup = (typeof GROUP_ORDER)[number];

export interface RowAction {
  id: RowActionId;
  label: string;
  group: RowActionGroup;
  /** A remove action that cannot be undone, which the menu marks with the danger tone. */
  isDanger: boolean;
}

/** Where a row action menu opens: the row, the menu sign, or the pointer. */
export type MenuAnchor = HTMLElement | { getBoundingClientRect: () => DOMRect };

type ActionRow = Pick<
  OrganizationRow,
  "kind" | "agent" | "place" | "archive" | "hasNoLead"
>;

const LABEL: Record<RowActionId, string> = {
  open: "Open",
  new_team: "New team",
  new_agent: "New agent",
  add_lead: "Add lead",
  add_member: "Add member",
  from_template: "From template",
  rename: "Rename",
  move_to: "Move to",
  make_lead: "Make lead",
  change_lead: "Change lead",
  start: "Start",
  wake: "Wake",
  stop: "Stop",
  end_temp: "End temp",
  archive_agent: "Archive",
  restore_agent: "Restore",
  delete_permanently: "Delete permanently",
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
  add_lead: "add",
  add_member: "add",
  from_template: "add",
  restore_agent: "run",
  archive_agent: "remove",
  delete_permanently: "remove",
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
      isDanger: GROUP[id] === "remove" && id !== "archive_agent",
    }));
}

/**
 * The actions of a row's menu, in menu order (FR-007).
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
        row.hasNoLead ? "add_lead" : "change_lead",
        "add_member",
        "from_template",
        "delete_team",
      ]);
    case "agent":
      return row.agent === null ? [] : actionsOf(agentActionIds(row));
    default:
      return [];
  }
}

/** One entry that a view adds to the end of a row menu. */
export interface AddedEntry {
  id: string;
  label: string;
}

/** An entry of a row menu, with or without the entries that a view added. */
export interface MenuItem {
  id: string;
  label: string;
  group: RowActionGroup;
  isDanger: boolean;
}

/**
 * The row actions followed by the added entries, which the menu sets off in
 * the floor group. An entry that the row already offers shows once, as the
 * row's own action.
 */
export function withAddedEntries(
  actions: readonly RowAction[],
  added: readonly AddedEntry[],
): MenuItem[] {
  const addedItems = added
    .filter((entry) => !actions.some((action) => action.id === entry.id))
    .map((entry) => ({ ...entry, group: "floor" as const, isDanger: false }));
  return [...actions, ...addedItems];
}

/** An archived agent offers Open, Restore, and Delete permanently, and no other action (0044/FR-005). */
const ARCHIVED_ACTION_IDS: readonly RowActionId[] = [
  "open",
  "restore_agent",
  "delete_permanently",
];

function agentActionIds(row: ActionRow): RowActionId[] {
  const agent = row.agent;
  if (agent === null) return [];
  if (row.archive !== null) return [...ARCHIVED_ACTION_IDS];
  const isTemp = row.place === "temp";
  const ids: RowActionId[] = ["open", "rename"];
  if (row.place === "member" || row.place === "none") {
    ids.push("move_to", "make_lead");
  }
  if (row.place === "lead") ids.push("change_lead");
  if (row.place === "ceo") ids.push("new_team");
  if (isActive(agent.status)) ids.push(isTemp ? "end_temp" : "stop");
  else if (agent.status === ASLEEP_STATUS) ids.push("wake");
  else ids.push("start");
  if (!isTemp) ids.push("archive_agent");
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
      return agentRemoveAction(row);
    default:
      return null;
  }
}

function agentRemoveAction(row: ActionRow): RowActionId {
  if (row.archive !== null) return "delete_permanently";
  return row.place === "temp" ? "end_temp" : "archive_agent";
}
