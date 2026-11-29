// SPDX-License-Identifier: AGPL-3.0-or-later

import { CoreRequestError, type CoreClient } from "../../../core/api";
import {
  readCard,
  readCardDetails,
  readCards,
  type Card,
  type CardDetails,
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

const MALFORMED_ANSWER = "The server answered with a card that is unreadable.";
const NO_ANSWER_TEXT =
  "The background server is not reachable: it did not answer in time.";

export interface NewCard {
  title: string;
  note: string;
  status: CardStatus;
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

function cardChangeOf(answer: unknown, flagName: string): CardChange {
  const card = readCard(field(answer, "card"));
  if (card === null) throw new Error(MALFORMED_ANSWER);
  return { card, flag: field(answer, flagName) === true };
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

    get: async (cardId: string): Promise<CardDetails> => {
      const details = readCardDetails(
        field(
          await client.sendRequest("board.get", { card_id: cardId }),
          "card",
        ),
      );
      if (details === null) throw new Error(MALFORMED_ANSWER);
      return details;
    },

    create: async (card: NewCard): Promise<CardChange> =>
      cardChangeOf(
        await withinTimeout(
          client.sendRequest("board.create", {
            title: card.title,
            note: card.note,
            status: card.status,
            request_key: card.requestKey,
          }),
          timeoutMs,
        ),
        "repeated",
      ),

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
