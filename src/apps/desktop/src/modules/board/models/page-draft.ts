// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CardDetails, CardEdit, CardStatus } from "./board";

/** The value of a link field that names no project or agent. */
export const NO_LINK = "";

/** The fields of the card page while the person edits; a link is an id, or
 * `NO_LINK` for none. */
export interface PageDraft {
  title: string;
  note: string;
  status: CardStatus;
  project: string;
  assignee: string;
}

/**
 * The draft that an edit starts from. A link to a project or an agent that is
 * no longer in the office shows as none, and a link that the person does not
 * touch is never sent, so a gone link never blocks a save (0029/FR-002).
 */
export function draftOf(
  card: CardDetails,
  knownProjectIds: readonly string[],
  knownAgentIds: readonly string[],
): PageDraft {
  const known = (id: string | null, ids: readonly string[]): string =>
    id !== null && ids.includes(id) ? id : NO_LINK;
  return {
    title: card.title,
    note: card.note,
    status: card.status,
    project: known(card.projectId, knownProjectIds),
    assignee: known(card.assigneeId, knownAgentIds),
  };
}

const linkOrNull = (value: string): string | null =>
  value === NO_LINK ? null : value;

/**
 * The fields that differ from what the edit started with, and no others. The
 * body is left out unless the person changed it, so an untouched body is
 * never sent and stays byte for byte (0090/FR-004).
 */
export function cardEditOf(
  opening: PageDraft,
  draft: PageDraft,
  isBodyChanged: boolean,
): CardEdit {
  const edit: CardEdit = {};
  if (draft.title !== opening.title) edit.title = draft.title;
  if (isBodyChanged && draft.note !== opening.note) edit.note = draft.note;
  if (draft.status !== opening.status) edit.status = draft.status;
  if (draft.project !== opening.project) {
    edit.projectId = linkOrNull(draft.project);
  }
  if (draft.assignee !== opening.assignee) {
    edit.assigneeId = linkOrNull(draft.assignee);
  }
  return edit;
}
