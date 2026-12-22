// SPDX-License-Identifier: AGPL-3.0-or-later

import { columnLabel, type ActivityEntry, type CardStatus } from "./board";

/** How the page names the project and the assignee of an entry by id; null
 * when none of the office has that id now. */
export interface ActivityNames {
  project: (id: string) => string | null;
  assignee: (id: string) => string | null;
}

const NO_PROJECT_TEXT = "No project";
const NO_ASSIGNEE_TEXT = "No assignee";
const GONE_PROJECT_TEXT = "a project that is gone";
const GONE_ASSIGNEE_TEXT = "an agent that is gone";

function actorText(entry: ActivityEntry): string {
  switch (entry.actor.kind) {
    case "person":
      return "You";
    case "agent":
      return entry.actor.name;
    case "office":
      return "The office";
  }
}

function linkName(
  id: string | null,
  none: string,
  gone: string,
  nameOf: (id: string) => string | null,
): string {
  if (id === null) return none;
  return nameOf(id) ?? gone;
}

function columnText(status: string | null): string {
  return status === null ? "" : columnLabel(status as CardStatus);
}

/** The file name of an attachment entry: the new value of an add or a copy,
 * the old value of a remove. */
function attachmentName(entry: ActivityEntry): string {
  return entry.newValue ?? entry.oldValue ?? "";
}

function removedCommentText(entry: ActivityEntry): string {
  if (entry.oldValue === null) return "You removed your comment";
  return `${actorText(entry)} removed the comment by ${entry.oldValue}`;
}

/** One line for an entry, with the actor first. A body entry says only that
 * the body changed (0090/FR-009). */
export function activityText(
  entry: ActivityEntry,
  names: ActivityNames,
): string {
  const actor = actorText(entry);
  switch (entry.kind) {
    case "history_not_kept":
      return "Earlier history was not kept";
    case "created":
      return `${actor} made the card`;
    case "title":
      return `${actor} changed the title from ${entry.oldValue ?? ""} to ${entry.newValue ?? ""}`;
    case "body":
      return `${actor} changed the description`;
    case "status":
      return `${actor} moved the card from ${columnText(entry.oldValue)} to ${columnText(entry.newValue)}`;
    case "project": {
      const from = linkName(
        entry.oldValue,
        NO_PROJECT_TEXT,
        GONE_PROJECT_TEXT,
        names.project,
      );
      const to = linkName(
        entry.newValue,
        NO_PROJECT_TEXT,
        GONE_PROJECT_TEXT,
        names.project,
      );
      return `${actor} changed the project from ${from} to ${to}`;
    }
    case "assignee": {
      const from = linkName(
        entry.oldValue,
        NO_ASSIGNEE_TEXT,
        GONE_ASSIGNEE_TEXT,
        names.assignee,
      );
      const to = linkName(
        entry.newValue,
        NO_ASSIGNEE_TEXT,
        GONE_ASSIGNEE_TEXT,
        names.assignee,
      );
      return `${actor} changed the assignee from ${from} to ${to}`;
    }
    case "attachment_added":
      return `${actor} added the attachment ${attachmentName(entry)}`;
    case "attachment_removed":
      return `${actor} removed the attachment ${attachmentName(entry)}`;
    case "attachment_copied":
      return `${actor} got a copy of the attachment ${attachmentName(entry)}`;
    case "comment_removed":
      return removedCommentText(entry);
  }
}
