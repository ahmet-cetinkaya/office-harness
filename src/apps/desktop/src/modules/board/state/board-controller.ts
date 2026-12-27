// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  CORE_UNAVAILABLE,
  NOT_CONNECTED,
  capLimit,
  conflictCurrent,
  fieldFailures,
  toCoreRequestError,
  type CoreClient,
  type FieldFailure,
  type ServerEvent,
} from "../../../core/api";
import {
  readAttachment,
  refusalText,
  type Attachment,
} from "../models/attachment";
import {
  addedText,
  commentAddedText,
  addNotConfirmedText,
  addRefusedText,
  alreadyInText,
  atEdgeText,
  capText,
  conflictText,
  deleteNotConfirmedText,
  deleteRefusedText,
  deletedByAgentText,
  deletedElsewhereText,
  deletedText,
  EDIT_FIELD_LABELS,
  editNotConfirmedText,
  editRefusedText,
  movedText,
  moveNotConfirmedText,
  moveRefusedText,
  neighbourStatus,
  notVisibleText,
  placeOf,
  readActivityEntry,
  readCard,
  readChanger,
  readComment,
  savedText,
  visibleCards,
  type Card,
  type CardDetails,
  type ActivityEntry,
  type CardEdit,
  type CardStatus,
  type Changer,
  type Comment,
} from "../models/board";
import {
  createBoardService,
  NOT_CONFIRMED,
  type CardChange,
} from "../services/board-service";

export interface BoardSnapshot {
  phase: "loading" | "ready" | "failed";
  /** Why the first read failed, or null. */
  failure: string | null;
  /** The cards as shown: the office's cards with this window's moves applied. */
  cards: Card[];
  /** A change of this window that the office did not keep, or null. */
  notice: string | null;
  /**
   * Says in the window that a card is already in the column where it was
   * moved; the next change clears it. Null when there is nothing to say.
   */
  alreadyThere: string | null;
  /**
   * Says that a card is kept but not visible under the project choice, after
   * a change that took it out of the choice; the next change clears it. It is
   * text for the window, announced only for this window's own change
   * (0029/FR-010).
   */
  hiddenText: string | null;
  /** The text for the live region; only this window's changes set it. */
  announcement: string | null;
  /** Counts the announcements, so a repeated text is spoken again. */
  announcementCount: number;
  /** True while the board view is open; the app mounts the live region by it. */
  isViewOpen: boolean;
  /**
   * True while a move, a new card, an edit, or a delete waits for its answer,
   * or a move for the read that follows a lost one; the app mounts the live
   * region by it, before the result comes.
   */
  hasChangesInFlight: boolean;
}

/** What a save of a new card answered: it was kept, or why not. */
export type CreateOutcome =
  | { saved: true; card: Card }
  | {
      saved: false;
      /** The failing fields, as the server words them; may be empty. */
      problems: FieldFailure[];
      message: string;
      /** True when the card may be kept: the office did not answer. */
      isNotConfirmed: boolean;
    };

export type DetailsOutcome =
  | {
      card: CardDetails;
      comments: Comment[];
      attachments: Attachment[];
      activity: ActivityEntry[];
      isActivityTrimmed: boolean;
    }
  | { failure: string };

/** What a post or an edit of a comment answered. */
export type CommentOutcome =
  | { saved: true; comment: Comment }
  | {
      saved: false;
      message: string;
      /** True when the office did not answer, so the comment may be kept. */
      isNotConfirmed: boolean;
      /** True when the card already holds the most comments. */
      isCapReached: boolean;
    };

export type CommentDeleteOutcome =
  | { deleted: true }
  | { deleted: false; message: string; isNotConfirmed: boolean };

/** What one file of a drop, a pick, or a paste came to: kept, or refused with
 * the file named and the rule. */
export type AttachmentFileOutcome = { name: string } & (
  { saved: true; attachment: Attachment } | { saved: false; message: string }
);

export type AttachmentRemoveOutcome =
  { removed: true } | { removed: false; message: string };

export type AttachmentReadOutcome = { bytes: Uint8Array } | { failure: string };

/** What the card page hears about the comments, the attachments, and the
 * activity of a card. */
export type CommentEvent =
  | { kind: "changed"; cardId: string; comment: Comment }
  | { kind: "deleted"; cardId: string; commentId: string }
  | { kind: "attachment_changed"; cardId: string; attachment: Attachment }
  | { kind: "attachment_removed"; cardId: string; attachmentId: string }
  | { kind: "activity"; cardId: string; entry: ActivityEntry }
  | { kind: "resync" };

export interface CardDraft {
  title: string;
  note: string;
  status: CardStatus;
  projectId?: string | null;
  assigneeId?: string | null;
}

/** What a save of an edit answered. `current` is the card as the office keeps
 * it now, when the answer was a conflict. */
export type UpdateOutcome =
  | { saved: true; card: Card; changed: boolean }
  | {
      saved: false;
      problems: FieldFailure[];
      message: string;
      isNotConfirmed: boolean;
      /** True when another changed the card after this window saw it. */
      isConflict: boolean;
    };

/** What a delete answered: the card is gone, or why it is not. */
export type DeleteOutcome =
  | { deleted: true }
  | { deleted: false; message: string; isNotConfirmed: boolean };

/** A card that left the board, for the view that moves the focus. */
export interface Removal {
  cardId: string;
  title: string;
  changer: Changer;
  /** True for a delete that this window made. */
  isOwn: boolean;
}

/** The project choice as the board shows it: the project id, or null for All
 * projects, and its name for the texts. */
export interface ProjectFilter {
  choice: string | null;
  label: string | null;
}

export const INITIAL_BOARD: BoardSnapshot = {
  phase: "loading",
  failure: null,
  cards: [],
  notice: null,
  alreadyThere: null,
  hiddenText: null,
  announcement: null,
  announcementCount: 0,
  isViewOpen: false,
  hasChangesInFlight: false,
};

const EVENT_CARD_CHANGED = "board.card_changed";
const EVENT_CARD_DELETED = "board.card_deleted";
const EVENT_COMMENT_CHANGED = "board.comment_changed";
const EVENT_COMMENT_DELETED = "board.comment_deleted";
const EVENT_ATTACHMENT_CHANGED = "board.attachment_changed";
const EVENT_ATTACHMENT_REMOVED = "board.attachment_removed";
const EVENT_ACTIVITY_ADDED = "board.activity_added";
const COMMENT_CAP_TEXT =
  "This task holds the most comments that it can hold, so no new comment is kept.";
const COMMENT_EVENTS: readonly string[] = [
  EVENT_COMMENT_CHANGED,
  EVENT_COMMENT_DELETED,
  EVENT_ATTACHMENT_CHANGED,
  EVENT_ATTACHMENT_REMOVED,
  EVENT_ACTIVITY_ADDED,
];
/** How long a closed form needs before the page behind it is spoken again. */
export const FORM_CLOSE_SETTLE_MS = 150;
const EVENT_RESYNC = "client.resync";
const REQUEST_FAILED = "The request failed.";
const NOT_REACHABLE_TEXT = "The background server is not reachable.";
// The codes of a request that never got a server answer.
const NO_ANSWER_CODES: readonly string[] = [
  NOT_CONFIRMED,
  CORE_UNAVAILABLE,
  NOT_CONNECTED,
];

/** The error code of a change that another made first (0028/FR-001). */
const CONFLICT = "conflict";

const CARD_NOT_FOUND: DeleteOutcome = {
  deleted: false,
  message: "",
  isNotConfirmed: false,
};

/** A move that this window shows before the office has answered. */
interface ShownMove {
  status: CardStatus;
  seq: number;
}

/**
 * Owns the board: the office's cards, this window's moves that wait for an
 * answer, and the notice and announcement for this window's own changes. A
 * card has one change in flight at a time; later moves of it wait and are sent
 * with the version of the answer before, so a window never conflicts with
 * itself (0028/FR-001).
 */
export function createBoardController(
  client: CoreClient,
  changeTimeoutMs?: number,
) {
  const service = createBoardService(client, changeTimeoutMs);
  const confirmed = new Map<string, Card>();
  const shown = new Map<string, ShownMove>();
  // The version of the last answer of this window's own change of a card, for
  // as long as the card has changes in flight. It is kept even when a newer
  // event already replaced the card. A change that waited sends it,
  // not a version that an event brought meanwhile, so another window's change
  // is refused and never overwritten.
  const answeredVersions = new Map<string, number>();
  // The targets of the moves of a card that still wait; the first is in flight.
  const queues = new Map<string, CardStatus[]>();
  const listeners = new Set<(snapshot: BoardSnapshot) => void>();
  const removalListeners = new Set<(removal: Removal) => void>();
  const ownChangeListeners = new Set<
    (cardId: string, version: number) => void
  >();
  const commentListeners = new Set<(event: CommentEvent) => void>();
  // Ids of the cards that left the board. A late answer, event, or list entry
  // for one never brings it back: ids are not reused.
  const removed = new Set<string>();
  // The deletes of this window whose event has not come yet.
  const ownDeletes = new Set<string>();
  let projectFilter: ProjectFilter = { choice: null, label: null };
  let snapshot: BoardSnapshot = INITIAL_BOARD;
  let latestRead = 0;
  let pendingCreates = 0;
  // The edits and deletes that wait for their answer, or for an earlier change
  // of the same card.
  let pendingEdits = 0;
  // The last change of each card that is still in flight (a chain of moves, an
  // edit, or a delete); the next change of the card starts after it.
  const chains = new Map<string, Promise<unknown>>();

  function displayedCards(): Card[] {
    return [...confirmed.values()]
      .map((card) => {
        const move = shown.get(card.id);
        return move === undefined ? card : { ...card, ...move };
      })
      .sort((first, second) => first.seq - second.seq);
  }

  function publish(changes: Partial<BoardSnapshot> = {}): void {
    snapshot = {
      ...snapshot,
      ...changes,
      cards: displayedCards(),
      hasChangesInFlight:
        queues.size > 0 || pendingCreates > 0 || pendingEdits > 0,
    };
    for (const listener of listeners) listener(snapshot);
  }

  const isNoAnswer = (rejection: unknown): boolean =>
    NO_ANSWER_CODES.includes(toCoreRequestError(rejection).code);

  /** The reason, with a lost server worded as the person knows it. */
  function describe(rejection: unknown): string {
    const error = toCoreRequestError(rejection);
    if (error.code === NOT_CONNECTED || error.code === CORE_UNAVAILABLE) {
      return NOT_REACHABLE_TEXT;
    }
    return error.message || REQUEST_FAILED;
  }

  /**
   * Keeps the card unless the stored one is newer by revision, so a late
   * answer or event never undoes a newer state, in any arrival order, and
   * unless the card already left the board. True when it took the card.
   */
  function keep(card: Card): boolean {
    if (removed.has(card.id)) return false;
    const stored = confirmed.get(card.id);
    if (stored !== undefined && stored.revision > card.revision) return false;
    confirmed.set(card.id, withKnownExcerpt(card, stored));
    return true;
  }

  /** An answer without the start of the body never clears the excerpt; the
   * change event that follows a kept change brings the new one. */
  function withKnownExcerpt(card: Card, stored: Card | undefined): Card {
    if (card.excerpt !== null) return card;
    return { ...card, excerpt: stored?.excerpt ?? "" };
  }

  /** The cards that the board view shows now, under the project choice. */
  const visibleNow = (): Card[] =>
    visibleCards([...confirmed.values()], projectFilter.choice);

  /** Takes a card off the board for good and tells the view. */
  function forget(removal: Removal): void {
    confirmed.delete(removal.cardId);
    shown.delete(removal.cardId);
    // The answer and the event of one delete both arrive: tell the view once.
    if (removed.has(removal.cardId)) return;
    removed.add(removal.cardId);
    for (const listener of removalListeners) listener(removal);
  }

  /**
   * The text for a card that this change took out of the project choice, or
   * null when it is still shown (0029/FR-010).
   */
  function hiddenTextOf(card: Card): string | null {
    const { choice, label } = projectFilter;
    if (choice === null || card.projectId === choice) return null;
    return notVisibleText(card.title, label ?? "this project");
  }

  /** Shows the list that `list` reads, unless a newer read began meanwhile. */
  async function showList(
    read: number,
    list: () => Promise<Card[]>,
  ): Promise<void> {
    const cards = await list();
    if (read !== latestRead) return;
    const listed = new Set(cards.map((card) => card.id));
    for (const id of [...confirmed.keys()]) {
      if (!listed.has(id)) confirmed.delete(id);
    }
    cards.forEach(keep);
    publish({ phase: "ready", failure: null });
  }

  async function load(): Promise<void> {
    const read = ++latestRead;
    try {
      await showList(read, service.list);
    } catch (rejection) {
      if (read !== latestRead || snapshot.phase === "ready") return;
      publish({ phase: "failed", failure: describe(rejection) });
    }
  }

  /** The comment and attachment events: the page merges them, and the list
   * is read again for the count of each card, which the office keeps
   * (0090/FR-002). */
  function handleCommentEvent(event: ServerEvent): void {
    const cardId = typeof event.card_id === "string" ? event.card_id : null;
    if (cardId === null) return;
    if (event.type === EVENT_ACTIVITY_ADDED) {
      const entry = readActivityEntry(event.entry);
      if (entry !== null) tellPage({ kind: "activity", cardId, entry });
      return;
    }
    if (event.type === EVENT_ATTACHMENT_REMOVED) {
      if (typeof event.attachment_id !== "string") return;
      tellPage({
        kind: "attachment_removed",
        cardId,
        attachmentId: event.attachment_id,
      });
    } else if (event.type === EVENT_ATTACHMENT_CHANGED) {
      const attachment = readAttachment(event.attachment);
      if (attachment === null) return;
      tellPage({ kind: "attachment_changed", cardId, attachment });
    } else if (event.type === EVENT_COMMENT_DELETED) {
      if (typeof event.comment_id !== "string") return;
      tellPage({ kind: "deleted", cardId, commentId: event.comment_id });
    } else {
      const comment = readComment(event.comment);
      if (comment === null) return;
      tellPage({ kind: "changed", cardId, comment });
    }
    void load();
  }

  function tellPage(event: CommentEvent): void {
    for (const listener of commentListeners) listener(event);
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type === EVENT_RESYNC) {
      tellPage({ kind: "resync" });
      void load();
      return;
    }
    if (COMMENT_EVENTS.includes(event.type)) {
      handleCommentEvent(event);
      return;
    }
    if (event.type === EVENT_CARD_DELETED) {
      handleDeleted(event);
      return;
    }
    if (event.type !== EVENT_CARD_CHANGED) return;
    const card = readCard(event.card);
    if (card === null) return;
    const before = confirmed.get(card.id);
    if (!keep(card)) return;
    // Another window, an agent, or the office took the card out of the
    // choice: text for the window, never announced (0029/FR-010).
    const wasShown =
      before !== undefined &&
      visibleCards([before], projectFilter.choice).length > 0;
    const hiddenText = wasShown ? hiddenTextOf(card) : null;
    publish(hiddenText === null ? {} : { hiddenText });
  }

  /** A card that another window or an agent deleted (or this window did). */
  function handleDeleted(event: ServerEvent): void {
    const cardId = typeof event.card_id === "string" ? event.card_id : null;
    const title = typeof event.title === "string" ? event.title : null;
    const changer = readChanger(event.changer);
    if (cardId === null || title === null || changer === null) return;
    const isOwn = ownDeletes.delete(cardId);
    const isNew = !removed.has(cardId);
    forget({ cardId, title, changer, isOwn });
    // An agent's delete is the one that every window announces once, because
    // the card leaves the board without a trace (0030/FR-006). The delete of
    // a person in another window is announced by the view when it moved the
    // focus (0029/FR-006).
    if (isNew && !isOwn && changer.kind === "agent") {
      announce(deletedByAgentText(changer.name, title));
      return;
    }
    publish();
  }

  function announce(text: string, changes: Partial<BoardSnapshot> = {}): void {
    publish({
      ...changes,
      announcement: text,
      announcementCount: snapshot.announcementCount + 1,
    });
  }

  // A saved card closes the form, whose region leaves with it, and the page
  // behind a dialog is hidden from a screen reader until the dialog is gone.
  // The text is written after that, into the region that stays.
  function announceAfterFormCloses(text: string): void {
    clearTimeout(pendingAddedAnnouncement);
    pendingAddedAnnouncement = setTimeout(
      () => announce(text),
      FORM_CLOSE_SETTLE_MS,
    );
  }

  let pendingAddedAnnouncement: ReturnType<typeof setTimeout> | undefined;

  function announceAlreadyThere(card: Card): void {
    const text = alreadyInText(card.title, card.status);
    announce(text, { alreadyThere: text });
  }

  /** The text of a failed move, as the notice and the announcement. A
   * conflict names who changed the card, as for an edit (0028/FR-001). */
  function failureText(
    rejection: unknown,
    title: string,
    texts: {
      notConfirmed: typeof moveNotConfirmedText;
      refused: typeof moveRefusedText;
    },
  ): string {
    const reason = reasonOf(rejection);
    return isNoAnswer(rejection)
      ? texts.notConfirmed(title, reason)
      : texts.refused(title, reason);
  }

  /**
   * Runs a change of a card after the changes of it that are in flight, so a
   * window never conflicts with itself. `job` learns whether it waited: then
   * the version of the answer before is the one to send.
   */
  function afterPrevious<T>(
    cardId: string,
    job: (hasWaited: boolean) => Promise<T>,
  ): Promise<T> {
    const previous = chains.get(cardId);
    const run =
      previous === undefined ? job(false) : previous.then(() => job(true));
    const tail = run.then(
      () => undefined,
      () => undefined,
    );
    chains.set(cardId, tail);
    void tail.then(() => {
      if (chains.get(cardId) !== tail) return;
      chains.delete(cardId);
      answeredVersions.delete(cardId);
    });
    return run;
  }

  /** Keeps the version of an answer to this window's own change. */
  function noteAnswer(change: CardChange): void {
    const { id, version } = change.card;
    answeredVersions.set(id, version);
    // An answer that changed nothing may carry a version that another made.
    if (!change.flag) return;
    for (const listener of ownChangeListeners) listener(id, version);
  }

  // ---- moves ------------------------------------------------------------

  function showMove(cardId: string, status: CardStatus): void {
    const lastSeq = Math.max(0, ...displayedCards().map((card) => card.seq));
    shown.set(cardId, { status, seq: lastSeq + 1 });
    publish({ notice: null, alreadyThere: null, hiddenText: null });
  }

  function announceKept(change: CardChange): void {
    const { card } = change;
    if (!change.flag) {
      announceAlreadyThere(card);
      return;
    }
    const { place, total } = placeOf(visibleNow(), card);
    announce(movedText(card.title, card.status, place, total));
  }

  /** Sends one move; resolves to whether the office kept (or knew) it. */
  async function sendMove(card: Card, status: CardStatus): Promise<boolean> {
    try {
      const change = await service.move(
        card.id,
        status,
        answeredVersions.get(card.id) ?? card.version,
      );
      // A card that left the board meanwhile is not announced as moved.
      noteAnswer(change);
      if (keep(change.card)) announceKept(change);
      return true;
    } catch (rejection) {
      answeredVersions.delete(card.id);
      const text = failureText(rejection, card.title, {
        notConfirmed: moveNotConfirmedText,
        refused: moveRefusedText,
      });
      announce(text, { notice: text });
      return false;
    }
  }

  /** Shows the card as the office keeps it, when the answer was a conflict. */
  function keepConflictCurrent(rejection: unknown): Card | null {
    const currentCard = readCard(
      conflictCurrent(toCoreRequestError(rejection)),
    );
    if (currentCard !== null) keep(currentCard);
    return currentCard;
  }

  /** Reverts the moves that wait for a read that got no answer. */
  function dropWaitingMoves(
    cardId: string,
    queue: CardStatus[],
    rejection: unknown,
  ): void {
    const card = confirmed.get(cardId);
    if (queue.length === 0 || card === undefined) return;
    queue.length = 0;
    shown.delete(cardId);
    const text = failureText(rejection, card.title, {
      notConfirmed: moveNotConfirmedText,
      refused: moveRefusedText,
    });
    announce(text, { notice: text });
  }

  // The window holds the old version until the read lands, and a move sent
  // with it would conflict with this window's own late change. Moves made
  // meanwhile wait in the queue and use the version that the read brings. The
  // read races the same timer as a change, so a server that does not answer
  // ends the wait with the moves reverted (0028/FR-002).
  async function revertAndRead(
    cardId: string,
    queue: CardStatus[],
  ): Promise<void> {
    queue.length = 0;
    shown.delete(cardId);
    answeredVersions.delete(cardId);
    publish();
    try {
      await showList(++latestRead, service.listWithinTimeout);
    } catch (rejection) {
      dropWaitingMoves(cardId, queue, rejection);
    }
  }

  async function drainQueue(
    cardId: string,
    queue: CardStatus[],
  ): Promise<void> {
    while (queue.length > 0) {
      const card = confirmed.get(cardId);
      // The card was deleted while the move waited: there is nothing to send.
      if (card === undefined) {
        queue.length = 0;
        break;
      }
      const isKept = await sendMove(card, queue[0]);
      queue.shift();
      if (!isKept) await revertAndRead(cardId, queue);
    }
    queues.delete(cardId);
    shown.delete(cardId);
    publish();
  }

  async function moveCard(cardId: string, status: CardStatus): Promise<void> {
    const card = snapshot.cards.find((candidate) => candidate.id === cardId);
    if (card === undefined) return;
    if (card.status === status) {
      announceAlreadyThere(card);
      return;
    }
    const isRunning = queues.has(cardId);
    const queue = queues.get(cardId) ?? [];
    queues.set(cardId, queue);
    queue.push(status);
    showMove(cardId, status);
    if (!isRunning)
      await afterPrevious(cardId, () => drainQueue(cardId, queue));
  }

  async function shiftCard(cardId: string, step: -1 | 1): Promise<void> {
    const card = snapshot.cards.find((candidate) => candidate.id === cardId);
    if (card === undefined) return;
    const status = neighbourStatus(card.status, step);
    if (status === null) {
      announce(atEdgeText(card.title, step));
      return;
    }
    await moveCard(cardId, status);
  }

  // ---- new cards --------------------------------------------------------

  /** The announcement of a kept change, with the text for a card that the
   * change took out of the project choice. */
  function withHidden(text: string, hiddenText: string | null): string {
    return hiddenText === null ? text : `${text}. ${hiddenText}`;
  }

  function problemsText(problems: FieldFailure[], message: string): string {
    return problems.length === 0
      ? message
      : problems.map((item) => `${item.field} ${item.message}`).join("; ");
  }

  async function createCard(
    draft: CardDraft,
    requestKey: string,
  ): Promise<CreateOutcome> {
    pendingCreates += 1;
    publish({ notice: null, alreadyThere: null, hiddenText: null });
    try {
      const { card } = await service.create({ ...draft, requestKey });
      keep(card);
      const hiddenText = hiddenTextOf(card);
      publish({ hiddenText });
      announceAfterFormCloses(
        withHidden(addedText(card.title, card.status), hiddenText),
      );
      return { saved: true, card };
    } catch (rejection) {
      const error = toCoreRequestError(rejection);
      const isNotConfirmed = isNoAnswer(rejection);
      const problems = fieldFailures(error);
      const cap = capLimit(error);
      // Under one project the refusal says that the cap is for all of them
      // (0029/FR-009); under All projects the office's own text is enough.
      const message =
        cap === undefined || projectFilter.label === null
          ? error.message || REQUEST_FAILED
          : capText(cap, projectFilter.label);
      const reason = problemsText(problems, message);
      const title = draft.title.trim();
      // A blank title leaves a space at the start of the refusal text.
      const text = (
        isNotConfirmed
          ? addNotConfirmedText(title, reason)
          : addRefusedText(title, reason)
      ).trim();
      // A refusal shows in the form; only a lost answer needs the notice.
      announce(text, { notice: isNotConfirmed ? text : snapshot.notice });
      if (isNotConfirmed) void load();
      return { saved: false, problems, message, isNotConfirmed };
    } finally {
      pendingCreates -= 1;
      publish();
    }
  }

  // ---- edits and deletes ------------------------------------------------

  /** The reason of a refused edit or delete. A conflict names who changed the
   * card, when an agent or the office did, and shows the card as it is now. */
  function reasonOf(rejection: unknown): string {
    const currentCard = keepConflictCurrent(rejection);
    return conflictText(currentCard, describe(rejection));
  }

  /**
   * Saves an edit of a card. `expectedVersion` is the version of the card as
   * the form opened, so a change that anyone made after that is refused
   * (0029/FR-005). When it waits for an earlier change of this window, the
   * version of that answer is sent instead. A caller that follows the seen
   * version itself gives a function, which is asked at send time and never
   * replaced. Nothing is shown before the answer.
   */
  async function updateCard(
    cardId: string,
    expectedVersion: number | (() => number),
    edit: CardEdit,
  ): Promise<UpdateOutcome> {
    const versionToSend = (hasWaited: boolean): number => {
      if (typeof expectedVersion === "function") return expectedVersion();
      if (!hasWaited) return expectedVersion;
      return answeredVersions.get(cardId) ?? expectedVersion;
    };
    pendingEdits += 1;
    publish({ notice: null, alreadyThere: null, hiddenText: null });
    try {
      return await afterPrevious(cardId, (hasWaited) =>
        saveEdit(cardId, versionToSend(hasWaited), edit),
      );
    } finally {
      pendingEdits -= 1;
      publish();
    }
  }

  async function saveEdit(
    cardId: string,
    expectedVersion: number,
    edit: CardEdit,
  ): Promise<UpdateOutcome> {
    const before = confirmed.get(cardId);
    const title = (edit.title ?? before?.title ?? "").trim();
    try {
      const change = await service.update(cardId, expectedVersion, edit);
      noteAnswer(change);
      const isKept = keep(change.card);
      const fields = change.flag
        ? (Object.keys(edit) as (keyof CardEdit)[]).map(
            (key) => EDIT_FIELD_LABELS[key],
          )
        : [];
      // A card that left the board meanwhile is not announced as saved.
      if (isKept) {
        const hiddenText = hiddenTextOf(change.card);
        publish({ hiddenText });
        announceAfterFormCloses(
          withHidden(savedText(change.card.title, fields), hiddenText),
        );
      }
      return { saved: true, card: change.card, changed: change.flag };
    } catch (rejection) {
      answeredVersions.delete(cardId);
      const error = toCoreRequestError(rejection);
      const isNotConfirmed = isNoAnswer(rejection);
      const problems = fieldFailures(error);
      const reason = reasonOf(rejection);
      const message = problemsText(problems, reason);
      const text = (
        isNotConfirmed
          ? editNotConfirmedText(title, message)
          : editRefusedText(title, message)
      ).trim();
      announce(text, { notice: isNotConfirmed ? text : snapshot.notice });
      if (isNotConfirmed) void load();
      const isConflict = error.code === CONFLICT;
      return {
        saved: false,
        problems,
        message: reason,
        isNotConfirmed,
        isConflict,
      };
    }
  }

  /** Deletes a card after the person confirmed it, once the earlier changes
   * of the card in this window have answered. */
  async function deleteCard(cardId: string): Promise<DeleteOutcome> {
    if (!confirmed.has(cardId)) return CARD_NOT_FOUND;
    pendingEdits += 1;
    publish({ notice: null, alreadyThere: null, hiddenText: null });
    try {
      return await afterPrevious(cardId, () => removeCard(cardId));
    } finally {
      pendingEdits -= 1;
      publish();
    }
  }

  async function removeCard(cardId: string): Promise<DeleteOutcome> {
    const card = confirmed.get(cardId);
    if (card === undefined) return CARD_NOT_FOUND;
    ownDeletes.add(cardId);
    try {
      await service.remove(
        cardId,
        answeredVersions.get(cardId) ?? card.version,
      );
      forget({
        cardId,
        title: card.title,
        changer: { kind: "person" },
        isOwn: true,
      });
      publish();
      announceAfterFormCloses(deletedText(card.title));
      return { deleted: true };
    } catch (rejection) {
      const isNotConfirmed = isNoAnswer(rejection);
      // With no answer the delete may be stored, and its event is still ours.
      if (!isNotConfirmed) ownDeletes.delete(cardId);
      const error = toCoreRequestError(rejection);
      const reason = reasonOf(rejection);
      // The card is gone: another window or an agent deleted it first.
      if (error.code === "not_found") {
        forget({
          cardId,
          title: card.title,
          changer: { kind: "person" },
          isOwn: false,
        });
      }
      const text = isNotConfirmed
        ? deleteNotConfirmedText(card.title, reason)
        : deleteRefusedText(card.title, reason);
      announce(text, { notice: isNotConfirmed ? text : snapshot.notice });
      if (isNotConfirmed) void load();
      return { deleted: false, message: reason, isNotConfirmed };
    }
  }

  // ---- comments ---------------------------------------------------------

  /** A refused or lost comment request as an outcome. A comment has no
   * request key, so the text of a lost answer tells the person to look. */
  function commentFailure(rejection: unknown): CommentOutcome & {
    saved: false;
  } {
    const error = toCoreRequestError(rejection);
    const isCapReached = capLimit(error) !== undefined;
    const problems = fieldFailures(error);
    const message = isCapReached
      ? COMMENT_CAP_TEXT
      : problemsText(problems, describe(rejection));
    return {
      saved: false,
      message,
      isNotConfirmed: isNoAnswer(rejection),
      isCapReached,
    };
  }

  /** Posts a comment of the person. Only this window announces it, once
   * (0090/FR-007); the event of the office adds the comment to every page. */
  async function postComment(
    cardId: string,
    text: string,
  ): Promise<CommentOutcome> {
    try {
      const comment = await service.addComment(cardId, text);
      const title = confirmed.get(cardId)?.title ?? "";
      announce(commentAddedText(title));
      return { saved: true, comment };
    } catch (rejection) {
      return commentFailure(rejection);
    }
  }

  async function editComment(
    commentId: string,
    text: string,
  ): Promise<CommentOutcome> {
    try {
      return {
        saved: true,
        comment: await service.editComment(commentId, text),
      };
    } catch (rejection) {
      return commentFailure(rejection);
    }
  }

  async function deleteComment(
    commentId: string,
  ): Promise<CommentDeleteOutcome> {
    try {
      await service.removeComment(commentId);
      return { deleted: true };
    } catch (rejection) {
      return {
        deleted: false,
        message: describe(rejection),
        isNotConfirmed: isNoAnswer(rejection),
      };
    }
  }

  // ---- attachments ------------------------------------------------------

  // The files of every drop go up one after another, across drops too: a
  // window may hold only a few open uploads (0090/D12).
  let uploadsEnd: Promise<unknown> = Promise.resolve();

  async function addAttachment(
    cardId: string,
    file: File,
  ): Promise<AttachmentFileOutcome> {
    try {
      const attachment = await service.uploadAttachment(cardId, file);
      return { name: file.name, saved: true, attachment };
    } catch (rejection) {
      return {
        name: file.name,
        saved: false,
        message: refusalText(file.name, describe(rejection)),
      };
    }
  }

  async function addAttachmentsInTurn(
    cardId: string,
    files: File[],
  ): Promise<AttachmentFileOutcome[]> {
    const outcomes: AttachmentFileOutcome[] = [];
    for (const file of files) outcomes.push(await addAttachment(cardId, file));
    return outcomes;
  }

  function addAttachments(
    cardId: string,
    files: File[],
  ): Promise<AttachmentFileOutcome[]> {
    const outcomes = uploadsEnd.then(() => addAttachmentsInTurn(cardId, files));
    uploadsEnd = outcomes;
    return outcomes;
  }

  async function removeAttachment(
    attachmentId: string,
  ): Promise<AttachmentRemoveOutcome> {
    try {
      await service.removeAttachment(attachmentId);
      return { removed: true };
    } catch (rejection) {
      return { removed: false, message: describe(rejection) };
    }
  }

  async function readAttachmentFile(
    attachmentId: string,
  ): Promise<AttachmentReadOutcome> {
    try {
      return { bytes: await service.readAttachmentBytes(attachmentId) };
    } catch (rejection) {
      return { failure: describe(rejection) };
    }
  }

  return {
    get snapshot(): BoardSnapshot {
      return snapshot;
    },

    /** Calls back on each change, starting with the current snapshot. */
    subscribe(listener: (snapshot: BoardSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },

    /** Listens for the server's events. Call it once. */
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Without events the board still reads the list on load and reconnect.
      }
    },

    /** Reads the board; the app calls it on each new connection. */
    load,

    /** The board view opened. */
    open: async (): Promise<void> => {
      publish({ isViewOpen: true });
      if (snapshot.phase !== "ready") await load();
    },

    /** The board view closed. */
    close(): void {
      // Dropped on purpose: a kept card is not a failure, so no region outside
      // the board view needs its text, and a failure is announced at once.
      clearTimeout(pendingAddedAnnouncement);
      publish({ isViewOpen: false, alreadyThere: null });
    },

    dismissNotice(): void {
      publish({ notice: null, hiddenText: null });
    },

    moveCard,
    shiftCard,
    createCard,
    updateCard,
    deleteCard,
    postComment,
    editComment,
    deleteComment,
    addAttachments,

    /** Shows and speaks a text of a task page that is closed. */
    showNotice: (text: string): void => announce(text, { notice: text }),

    removeAttachment,
    readAttachmentFile,

    /** Calls back for each comment event of the office and for a resync, so
     * the open page reads again. */
    subscribeCommentEvents(
      listener: (event: CommentEvent) => void,
    ): () => void {
      commentListeners.add(listener);
      return () => commentListeners.delete(listener);
    },

    /** Tells the controller the project choice, for the places "n of m", the
     * cap text, and the text for a card that left the choice. */
    setProjectFilter(filter: ProjectFilter): void {
      const isChoiceChange = filter.choice !== projectFilter.choice;
      projectFilter = filter;
      // The view sets the choice again on every office update; only a new
      // choice drops the text of a card kept out of the old one.
      if (isChoiceChange) publish({ hiddenText: null });
    },

    /** Calls back for each card that leaves the board, by any sender. */
    subscribeOwnChanges(
      listener: (cardId: string, version: number) => void,
    ): () => void {
      ownChangeListeners.add(listener);
      return () => ownChangeListeners.delete(listener);
    },
    subscribeRemovals(listener: (removal: Removal) => void): () => void {
      removalListeners.add(listener);
      return () => removalListeners.delete(listener);
    },

    /** Says that a card the person was on was deleted in another window. */
    announceDeletedElsewhere(title: string): void {
      announce(deletedElsewhereText(title));
    },

    /** Reads one card with its note, for the details dialog. */
    async loadDetails(cardId: string): Promise<DetailsOutcome> {
      try {
        const page = await service.get(cardId);
        return {
          card: page.card,
          comments: page.comments,
          attachments: page.attachments,
          activity: page.activity,
          isActivityTrimmed: page.isActivityTrimmed,
        };
      } catch (rejection) {
        return { failure: describe(rejection) };
      }
    },
  };
}

export type BoardController = ReturnType<typeof createBoardController>;
