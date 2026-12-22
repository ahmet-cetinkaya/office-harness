// SPDX-License-Identifier: AGPL-3.0-or-later

import { CoreRequestError, type CoreClient } from "../../../core/api";
import {
  readCard,
  readCardPage,
  readCards,
  readComment,
  type Card,
  type CardPage,
  type Comment,
  type CardEdit,
  type CardStatus,
} from "../models/board";

/**
 * How long a change waits for its answer before it counts as not confirmed.
 * It is shorter than the 2 seconds of 0028/SC-001, so the revert and the notice
 * show within them.
 */
export const CHANGE_TIMEOUT_MS = 1500;
/** The error code of a change that got no answer in time. */
export const NOT_CONFIRMED = "not_confirmed";

const MALFORMED_COMMENT =
  "The server answered with a comment that is unreadable.";
const MALFORMED_ANSWER = "The server answered with a card that is unreadable.";
const NO_ANSWER_TEXT =
  "The background server is not reachable: it did not answer in time.";

export interface NewCard {
  title: string;
  note: string;
  status: CardStatus;
  /** The project and the assignee of the card, or none. */
  projectId?: string | null;
  assigneeId?: string | null;
  /** Made when the form opened; a repeated save with it keeps one card. */
  requestKey: string;
}

export interface CardChange {
  card: Card;
  /** The server's flag: `repeated` for a create, `changed` for a move. */
  flag: boolean;
}

function field(answer: unknown, name: string): unknown {
  return typeof answer === "object" && answer !== null
    ? (answer as Record<string, unknown>)[name]
    : undefined;
}

/** The links that a request sends: a link that is absent is not sent, and
 * `null` clears it. */
function linkFields(source: {
  projectId?: string | null;
  assigneeId?: string | null;
}): Record<string, string | null> {
  return {
    ...(source.projectId === undefined ? {} : { project_id: source.projectId }),
    ...(source.assigneeId === undefined
      ? {}
      : { assignee_id: source.assigneeId }),
  };
}

function textFields(edit: CardEdit): Record<string, string> {
  return {
    ...(edit.title === undefined ? {} : { title: edit.title }),
    ...(edit.note === undefined ? {} : { note: edit.note }),
    ...(edit.status === undefined ? {} : { status: edit.status }),
  };
}

function cardChangeOf(answer: unknown, flagName: string): CardChange {
  const card = readCard(field(answer, "card"));
  if (card === null) throw new Error(MALFORMED_ANSWER);
  return { card, flag: field(answer, flagName) === true };
}

function commentOf(answer: unknown): Comment {
  const comment = readComment(field(answer, "comment"));
  if (comment === null) throw new Error(MALFORMED_COMMENT);
  return comment;
}

/** Rejects with `not_confirmed` when the work has no answer in time. */
function withinTimeout<T>(work: Promise<T>, timeoutMs: number): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const expiry = new Promise<never>((_, reject) => {
    timer = setTimeout(
      () => reject(new CoreRequestError(NOT_CONFIRMED, NO_ANSWER_TEXT)),
      timeoutMs,
    );
  });
  return Promise.race([work, expiry]).finally(() => clearTimeout(timer));
}

/**
 * The typed face of the `board.*` requests. A create or a move races a
 * timer, so a lost server never leaves a change waiting (0028/FR-002).
 */
export function createBoardService(
  client: CoreClient,
  timeoutMs: number = CHANGE_TIMEOUT_MS,
) {
  const listCards = async (): Promise<Card[]> =>
    readCards(await client.sendRequest("board.list"));

  return {
    list: listCards,

    /** The same read, which rejects with `not_confirmed` when it is slow. */
    listWithinTimeout: (): Promise<Card[]> =>
      withinTimeout(listCards(), timeoutMs),

    /** The card with its note, its comments, and its activity. */
    get: async (cardId: string): Promise<CardPage> => {
      const page = readCardPage(
        await client.sendRequest("board.get", { card_id: cardId }),
      );
      if (page === null) throw new Error(MALFORMED_ANSWER);
      return page;
    },

    create: async (card: NewCard): Promise<CardChange> =>
      cardChangeOf(
        await withinTimeout(
          client.sendRequest("board.create", {
            title: card.title,
            note: card.note,
            status: card.status,
            request_key: card.requestKey,
            ...linkFields(card),
          }),
          timeoutMs,
        ),
        "repeated",
      ),

    /** Sends the fields of an edit only; the answer says whether anything
     * changed. */
    update: async (
      cardId: string,
      expectedVersion: number,
      edit: CardEdit,
    ): Promise<CardChange> =>
      cardChangeOf(
        await withinTimeout(
          client.sendRequest("board.update", {
            card_id: cardId,
            expected_version: expectedVersion,
            ...textFields(edit),
            ...linkFields(edit),
          }),
          timeoutMs,
        ),
        "changed",
      ),

    /** Deletes the card; resolves when the office kept the delete. */
    remove: async (cardId: string, expectedVersion: number): Promise<void> => {
      await withinTimeout(
        client.sendRequest("board.delete", {
          card_id: cardId,
          expected_version: expectedVersion,
        }),
        timeoutMs,
      );
    },

    /** A comment is not a change of the card, so it names no version; it
     * sends no request key either, which the office refuses. */
    addComment: async (cardId: string, text: string): Promise<Comment> =>
      commentOf(
        await withinTimeout(
          client.sendRequest("board.comment.add", {
            card_id: cardId,
            text,
          }),
          timeoutMs,
        ),
      ),

    editComment: async (commentId: string, text: string): Promise<Comment> =>
      commentOf(
        await withinTimeout(
          client.sendRequest("board.comment.edit", {
            comment_id: commentId,
            text,
          }),
          timeoutMs,
        ),
      ),

    removeComment: async (commentId: string): Promise<void> => {
      await withinTimeout(
        client.sendRequest("board.comment.delete", { comment_id: commentId }),
        timeoutMs,
      );
    },

    move: async (
      cardId: string,
      status: CardStatus,
      expectedVersion: number,
    ): Promise<CardChange> =>
      cardChangeOf(
        await withinTimeout(
          client.sendRequest("board.move", {
            card_id: cardId,
            status,
            expected_version: expectedVersion,
          }),
          timeoutMs,
        ),
        "changed",
      ),
  };
}

export type BoardService = ReturnType<typeof createBoardService>;
