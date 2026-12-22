// SPDX-License-Identifier: AGPL-3.0-or-later

import { readAttachments, type Attachment } from "./attachment";
import { excerpt } from "./markdown";

export type CardStatus = "todo" | "doing" | "blocked" | "done";

/** Who made the last change of a card (0030/FR-005). */
export type Changer =
  { kind: "person" } | { kind: "agent"; name: string } | { kind: "office" };

/** A card as `board.list`, an answer, and `board.card_changed` carry it. */
export interface Card {
  id: string;
  title: string;
  status: CardStatus;
  /** The project of the office that the card names, or none (0029). */
  projectId: string | null;
  /** The agent that the card is assigned to, or none (0029). */
  assigneeId: string | null;
  changer: Changer;
  /** Orders the cards of the board; the place in a column is the rank by it. */
  seq: number;
  /** Rises with each kept change by a window or an agent; a change names the
   * version it saw. */
  version: number;
  /** Rises with every kept change of the card, the office's clear of a gone
   * link included: of two states of one card, the higher revision is newer. */
  revision: number;
  /** When the card was made and last changed, in milliseconds since the epoch;
   * null for a card that kept no time (0090/D2). */
  createdAt: number | null;
  changedAt: number | null;
  /** How many comments and attachments the card holds; 0 until the server
   * sends them (0090/FR-002). */
  commentCount: number;
  attachmentCount: number;
  /** The first words of the body as plain text, "" when there is none;
   * null when the answer did not carry the start of the body, which only
   * the list and the change event of the person's windows carry
   * (0090 Deviation 4). */
  excerpt: string | null;
}

/** What the picture of a card's assignee needs: its program and status word. */
export interface AssigneeLook {
  command: string;
  status: string;
}

/** A card with its note, as `board.get` answers it. */
export interface CardDetails extends Card {
  note: string;
}

export interface Column {
  status: CardStatus;
  label: string;
}

/** The columns in board order, left to right. */
export const COLUMNS: readonly Column[] = [
  { status: "todo", label: "To do" },
  { status: "doing", label: "Doing" },
  { status: "blocked", label: "Blocked" },
  { status: "done", label: "Done" },
];

/** The fields that an edit changes; a field that is absent stays as it is. A
 * link that is `null` is cleared. */
export interface CardEdit {
  title?: string;
  note?: string;
  status?: CardStatus;
  projectId?: string | null;
  assigneeId?: string | null;
}

/** The names of the fields of an edit, for the announcement of a save. */
export const EDIT_FIELD_LABELS: Record<keyof CardEdit, string> = {
  title: "title",
  note: "note",
  status: "column",
  projectId: "project",
  assigneeId: "assignee",
};

export const FIRST_COLUMN_TEXT = "first column";
export const LAST_COLUMN_TEXT = "last column";
export const CARD_CAP = 200;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isStatus(value: unknown): value is CardStatus {
  return COLUMNS.some((column) => column.status === value);
}

function timeOf(value: unknown): number | null {
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

function countOf(value: unknown): number {
  return typeof value === "number" && Number.isInteger(value) && value > 0
    ? value
    : 0;
}

function isLink(value: unknown): value is string | null {
  return value === null || typeof value === "string";
}

/** The changer from its wire form, or null when it is malformed. */
export function readChanger(value: unknown): Changer | null {
  if (!isRecord(value)) return null;
  if (value.kind === "person" || value.kind === "office") {
    return { kind: value.kind };
  }
  if (value.kind === "agent" && typeof value.name === "string") {
    return { kind: "agent", name: value.name };
  }
  return null;
}

/** The card inside an answer or an event, or null when it is malformed. */
export function readCard(value: unknown): Card | null {
  if (!isRecord(value)) return null;
  const changer = readChanger(value.changer);
  if (
    typeof value.id !== "string" ||
    typeof value.title !== "string" ||
    !isStatus(value.status) ||
    !isLink(value.project_id) ||
    !isLink(value.assignee_id) ||
    changer === null ||
    typeof value.seq !== "number" ||
    typeof value.version !== "number" ||
    typeof value.revision !== "number"
  ) {
    return null;
  }
  return {
    id: value.id,
    title: value.title,
    status: value.status,
    projectId: value.project_id,
    assigneeId: value.assignee_id,
    changer,
    seq: value.seq,
    version: value.version,
    revision: value.revision,
    createdAt: timeOf(value.created_at),
    changedAt: timeOf(value.changed_at),
    commentCount: countOf(value.comment_count),
    attachmentCount: countOf(value.attachment_count),
    excerpt:
      typeof value.body_start === "string" ? excerpt(value.body_start) : null,
  };
}

/** The card with its note from a `board.get` answer, or null. */
export function readCardDetails(value: unknown): CardDetails | null {
  const card = readCard(value);
  if (card === null || !isRecord(value) || typeof value.note !== "string") {
    return null;
  }
  return { ...card, note: value.note };
}

/** The cards of a `board.list` answer; malformed entries are left out. */
export function readCards(result: unknown): Card[] {
  if (!isRecord(result) || !Array.isArray(result.cards)) return [];
  return result.cards
    .map(readCard)
    .filter((card): card is Card => card !== null);
}

/** The most comments that a card holds (0090/FR-007). */
export const COMMENT_CAP = 500;

/** Who wrote a comment; the office writes the author apart from the text, so
 * no comment text can pass as an author (0090/FR-007). */
export type CommentAuthor =
  { kind: "person" } | { kind: "agent"; id: string; name: string };

export interface Comment {
  id: string;
  cardId: string;
  /** Markdown, rendered like a body (0090/FR-005). */
  text: string;
  author: CommentAuthor;
  createdAt: number | null;
  /** When the person last edited it, or null when it was never edited. */
  editedAt: number | null;
  /** The agents that the text mentions, as the office keeps them. */
  mentionIds: string[];
}

export type ActivityKind =
  | "history_not_kept"
  | "created"
  | "title"
  | "body"
  | "status"
  | "project"
  | "assignee"
  | "attachment_added"
  | "attachment_removed"
  | "attachment_copied"
  | "comment_removed";

const ACTIVITY_KINDS: readonly string[] = [
  "history_not_kept",
  "created",
  "title",
  "body",
  "status",
  "project",
  "assignee",
  "attachment_added",
  "attachment_removed",
  "attachment_copied",
  "comment_removed",
] satisfies ActivityKind[];

/** One entry of the activity of a card; it never holds body text. */
export interface ActivityEntry {
  /** Rises with each entry of the card, so it orders them. */
  id: number;
  kind: ActivityKind;
  oldValue: string | null;
  newValue: string | null;
  actor: Changer;
  at: number | null;
}

/** What `board.get` answers for the person's window. */
export interface CardPage {
  card: CardDetails;
  comments: Comment[];
  /** Oldest first. */
  attachments: Attachment[];
  /** Newest first. */
  activity: ActivityEntry[];
  /** True when older entries were removed to keep the last 500. */
  isActivityTrimmed: boolean;
}

function readCommentAuthor(value: unknown): CommentAuthor | null {
  if (!isRecord(value)) return null;
  if (value.kind === "person") return { kind: "person" };
  if (
    value.kind === "agent" &&
    typeof value.id === "string" &&
    typeof value.name === "string"
  ) {
    return { kind: "agent", id: value.id, name: value.name };
  }
  return null;
}

/** A comment from its wire form, or null when it is malformed. */
export function readComment(value: unknown): Comment | null {
  if (!isRecord(value)) return null;
  const author = readCommentAuthor(value.author);
  if (
    typeof value.id !== "string" ||
    typeof value.card_id !== "string" ||
    typeof value.text !== "string" ||
    author === null
  ) {
    return null;
  }
  return {
    id: value.id,
    cardId: value.card_id,
    text: value.text,
    author,
    createdAt: timeOf(value.created_at),
    editedAt: timeOf(value.edited_at),
    mentionIds: readIds(value.mention_ids),
  };
}

function readIds(value: unknown): string[] {
  if (!Array.isArray(value)) return [];
  return value.filter((id): id is string => typeof id === "string");
}

/** The comments of a list, in the order sent; malformed ones are left out. */
export function readComments(value: unknown): Comment[] {
  if (!Array.isArray(value)) return [];
  return value
    .map(readComment)
    .filter((comment): comment is Comment => comment !== null);
}

export function readActivityEntry(value: unknown): ActivityEntry | null {
  if (!isRecord(value)) return null;
  const actor = readChanger(value.actor);
  if (
    typeof value.id !== "number" ||
    typeof value.kind !== "string" ||
    !ACTIVITY_KINDS.includes(value.kind) ||
    actor === null
  ) {
    return null;
  }
  return {
    id: value.id,
    kind: value.kind as ActivityKind,
    oldValue: typeof value.old_value === "string" ? value.old_value : null,
    newValue: typeof value.new_value === "string" ? value.new_value : null,
    actor,
    at: timeOf(value.at),
  };
}

/** The entries of an activity list; malformed ones are left out. */
export function readActivity(value: unknown): ActivityEntry[] {
  if (!Array.isArray(value)) return [];
  return value
    .map(readActivityEntry)
    .filter((entry): entry is ActivityEntry => entry !== null);
}

/** The card page of a `board.get` answer, or null when its card is malformed. */
export function readCardPage(answer: unknown): CardPage | null {
  if (!isRecord(answer)) return null;
  const card = readCardDetails(answer.card);
  if (card === null) return null;
  return {
    card,
    comments: readComments(answer.comments),
    attachments: readAttachments(answer.attachments),
    activity: readActivity(answer.activity),
    isActivityTrimmed: answer.activity_trimmed === true,
  };
}

/** The comments with this one: a known comment is replaced in place, a new
 * one goes last (oldest first). */
export function withComment(comments: Comment[], comment: Comment): Comment[] {
  return comments.some((known) => known.id === comment.id)
    ? comments.map((known) => (known.id === comment.id ? comment : known))
    : [...comments, comment];
}

export function withoutComment(comments: Comment[], id: string): Comment[] {
  return comments.filter((comment) => comment.id !== id);
}

/** The activity with this entry, newest first, and each entry once. */
export function withActivityEntry(
  entries: ActivityEntry[],
  entry: ActivityEntry,
): ActivityEntry[] {
  if (entries.some((known) => known.id === entry.id)) return entries;
  return [entry, ...entries].sort((first, second) => second.id - first.id);
}

export function columnLabel(status: CardStatus): string {
  return COLUMNS.find((column) => column.status === status)?.label ?? status;
}

/** The cards of one column, in board order (by `seq`). */
export function cardsIn(cards: readonly Card[], status: CardStatus): Card[] {
  return cards
    .filter((card) => card.status === status)
    .sort((first, second) => first.seq - second.seq);
}

/** True once the board is loaded and holds no card; before that it is unknown. */
export function isBoardEmpty(
  cards: readonly Card[],
  isLoaded: boolean,
): boolean {
  return isLoaded && cards.length === 0;
}

/** The place of a card: 1-based rank by `seq` in its column, and the count. */
export function placeOf(
  cards: readonly Card[],
  card: Card,
): { place: number; total: number } {
  const column = cardsIn(cards, card.status);
  return {
    place: column.findIndex((member) => member.id === card.id) + 1,
    total: column.length,
  };
}

/** "Column, n of m": the description of a card for assistive tech. */
export function placeText(cards: readonly Card[], card: Card): string {
  const { place, total } = placeOf(cards, card);
  return `${columnLabel(card.status)}, ${place} of ${total}`;
}

/** The status that lies `step` columns from this one, or null at an edge. */
export function neighbourStatus(
  status: CardStatus,
  step: -1 | 1,
): CardStatus | null {
  const index = COLUMNS.findIndex((column) => column.status === status);
  return COLUMNS[index + step]?.status ?? null;
}

/** The statuses a card can move to from the Actions list, in column order. */
export function moveTargets(card: Card): Column[] {
  return COLUMNS.filter((column) => column.status !== card.status);
}

/** The cards that the board view shows under the project choice (0029/FR-008):
 * all of them for All projects (`null`), else only the cards of that project,
 * so a card with no project shows under All projects only. */
export function visibleCards(
  cards: readonly Card[],
  projectChoice: string | null,
): Card[] {
  return projectChoice === null
    ? [...cards]
    : cards.filter((card) => card.projectId === projectChoice);
}

/** Who changed a card last, as text: "Changed by you", "Changed by NAME",
 * or "Changed by the office" (0030/FR-005). */
export function changerText(changer: Changer): string {
  switch (changer.kind) {
    case "person":
      return "Changed by you";
    case "agent":
      return `Changed by ${changer.name}`;
    case "office":
      return "Changed by the office";
  }
}

/** The muted recency line of a card: who last changed it, in few words. */
export function shortChangerText(changer: Changer): string {
  switch (changer.kind) {
    case "person":
      return "by you";
    case "agent":
      return `by ${changer.name}`;
    case "office":
      return "by the office";
  }
}

const MS_PER_MINUTE = 60_000;
const MS_PER_HOUR = 60 * MS_PER_MINUTE;
const MS_PER_DAY = 24 * MS_PER_HOUR;
const RELATIVE_UNITS: readonly (readonly [
  Intl.RelativeTimeFormatUnit,
  number,
])[] = [
  ["day", MS_PER_DAY],
  ["hour", MS_PER_HOUR],
  ["minute", MS_PER_MINUTE],
];
const JUST_NOW_TEXT = "just now";
const relativeFormat = new Intl.RelativeTimeFormat("en", { numeric: "auto" });

/** How long ago a time was, in its largest whole unit: "5 minutes ago". */
export function relativeTimeText(timeMs: number, nowMs: number): string {
  const elapsed = Math.max(0, nowMs - timeMs);
  const unit = RELATIVE_UNITS.find(([, size]) => elapsed >= size);
  if (unit === undefined) return JUST_NOW_TEXT;
  return relativeFormat.format(-Math.floor(elapsed / unit[1]), unit[0]);
}

/** The full date and time of a card time, for hover and assistive tech. */
export function fullDateText(timeMs: number): string {
  return new Date(timeMs).toLocaleString();
}

/** A card time as the three forms of a `<time>` element. */
export interface TimeLook {
  relative: string;
  full: string;
  iso: string;
}

/** The look of a card time, or null for a card that kept none (0090/D2). */
export function timeLook(
  timeMs: number | null,
  nowMs: number,
): TimeLook | null {
  if (timeMs === null) return null;
  return {
    relative: relativeTimeText(timeMs, nowMs),
    full: fullDateText(timeMs),
    iso: new Date(timeMs).toISOString(),
  };
}

/** "2 comments", "1 comment": a count with its noun. */
export function countText(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

/** What the confirmation of a card delete says is lost with the card. */
export function deleteBodyText(card: Card): string {
  const lostParts = [
    card.commentCount > 0 ? countText(card.commentCount, "comment") : null,
    card.attachmentCount > 0
      ? countText(card.attachmentCount, "attachment")
      : null,
  ].filter((part) => part !== null);
  const lost =
    lostParts.length > 0 ? ` with its ${lostParts.join(" and ")}` : "";
  return `The card${lost} leaves the board in every window. It cannot be undone.`;
}

/** The first letters of the first two words of a name, in upper case. */
export function initialsOf(name: string): string {
  return name
    .split(/\s+/)
    .filter((word) => word !== "")
    .slice(0, 2)
    .map((word) => Array.from(word)[0].toUpperCase())
    .join("");
}

export function savedText(title: string, fields: readonly string[]): string {
  return fields.length === 0
    ? `${title}, nothing to change`
    : `${title}, saved: ${fields.join(", ")}`;
}

export function deletedText(title: string): string {
  return `${title}, deleted`;
}

export function commentAddedText(title: string): string {
  return `Comment added to ${title}`;
}

export function deletedByAgentText(name: string, title: string): string {
  return `${name} deleted ${title}`;
}

export function deletedElsewhereText(title: string): string {
  return `${title} was deleted in another window`;
}

export function editRefusedText(title: string, reason: string): string {
  return `${title} was not saved, ${reason}`;
}

export function editNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have been saved. ${reason}`;
}

export function deleteRefusedText(title: string, reason: string): string {
  return `${title} was not deleted, ${reason}`;
}

export function deleteNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have been deleted. ${reason}`;
}

/** The refusal of a change that another sender got in before, in words that
 * name an agent that made the change (0030/FR-005). */
export function conflictText(current: Card | null, fallback: string): string {
  if (current?.changer.kind === "agent") {
    return `The card was changed by ${current.changer.name}, so your change was not kept.`;
  }
  if (current?.changer.kind === "office") {
    return "The card was changed by the office, so your change was not kept.";
  }
  return fallback;
}

/** The text that a card kept under another project than the choice is not
 * shown (0029/FR-010). */
export function notVisibleText(title: string, projectLabel: string): string {
  return `${title} is kept and is not visible under ${projectLabel}`;
}

/** The card cap refusal, which names all projects (0029/FR-009). */
export function capText(cap: number, projectLabel: string): string {
  return `The board holds ${cap} cards in all projects, not only in ${projectLabel}.`;
}

export function movedText(
  title: string,
  status: CardStatus,
  place: number,
  total: number,
): string {
  return `${title}, moved to ${columnLabel(status)}, ${place} of ${total}`;
}

export function addedText(title: string, status: CardStatus): string {
  return `${title}, added to ${columnLabel(status)}`;
}

export function alreadyInText(title: string, status: CardStatus): string {
  return `${title} is already in ${columnLabel(status)}`;
}

export function atEdgeText(title: string, step: -1 | 1): string {
  const edge = step === -1 ? FIRST_COLUMN_TEXT : LAST_COLUMN_TEXT;
  return `${title} is already in the ${edge}`;
}

export function moveRefusedText(title: string, reason: string): string {
  return `${title} was not moved, ${reason}`;
}

export function moveNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have moved. ${reason}`;
}

export function addRefusedText(title: string, reason: string): string {
  return `${title} was not added, ${reason}`;
}

export function addNotConfirmedText(title: string, reason: string): string {
  return `Not confirmed: ${title} may not have been added. ${reason}`;
}

/** What the comment box says after a post got no answer: a comment has no
 * request key, so a second post is not a safe check. */
export const COMMENT_NOT_CONFIRMED_HINT =
  "The comment may have been kept. Look in Comments before you post it again.";

export const COMMENT_PICTURE_REFUSAL = "A picture cannot go into a comment";

/** What a form says after a new card got no answer. */
export const ADD_NOT_CONFIRMED_HINT =
  "The card may have been saved. Save again to check: a repeated save keeps one card.";

/** What a form says after an edit got no answer: a save has no request key,
 * so a second one is not a safe check. */
export const EDIT_NOT_CONFIRMED_HINT =
  "The change may have been kept, and the window shows the board again when the server answers. Saving again may be refused as changed in another window.";
