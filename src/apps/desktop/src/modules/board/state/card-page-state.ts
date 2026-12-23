// SPDX-License-Identifier: AGPL-3.0-or-later

// The open card page: every text the person typed and did not yet keep, and
// the one rule for leaving the card (0104 design). It outlives the components,
// so a view change or a lost connection drops nothing.

import {
  EDIT_NOT_CONFIRMED_HINT,
  type CardEdit,
  type CardStatus,
  type Comment,
} from "../models/board";
import type { UpdateOutcome } from "./board-controller";

/** Sends an edit; `version` is asked at send time, after any earlier change. */
export type SaveCard = (
  cardId: string,
  version: () => number,
  edit: CardEdit,
) => Promise<UpdateOutcome>;

export interface SaveFailure {
  /** "not_stored" is no answer or a failed store, where a retry can help. */
  kind: "not_stored" | "rule" | "conflict";
  reason: string;
}

/** A typed text that the office does not have yet. */
export interface TextDraft {
  text: string;
  /** The kept text that the typing started from. */
  start: string;
  /** The card version at which the person saw `start` (0029/FR-005). */
  version: number;
  failure: SaveFailure | null;
}

export interface CommentDraft {
  /** "new" for the box that adds a comment, else the id of the comment. */
  boxId: string;
  text: string;
  /** The edited comment as it was, for when it is deleted during the edit. */
  comment?: Comment;
  /** True while a post or a save of this box waits for its answer. */
  isSending?: boolean;
}

/** The card that the page shows, and where it stood when it opened, for the
 * focus rule when the page closes. */
export interface OpenCard {
  cardId: string;
  /** The title when the page opened, for a card that left the board. */
  title: string;
  /** True opens the page with focus in the description (Edit). */
  startsInEdit: boolean;
  status: CardStatus;
  columnIds: string[];
}

export type UnsavedPart = "title" | "description" | "comment";

export type SaveState =
  | "untouched"
  | "unsaved"
  | "saving"
  | "saved"
  | "not_saved"
  | "changed_elsewhere";

export interface LeaveQuestion {
  parts: UnsavedPart[];
  /** True when saving again can keep all of the unsaved text. */
  canSaveAndGo: boolean;
  /** True when the way out closes the page or the window. */
  isClose: boolean;
}

export interface CardPageSnapshot {
  open: OpenCard | null;
  title: TextDraft | null;
  description: TextDraft | null;
  comments: CommentDraft[];
  saveState: SaveState;
  isSavingTitle: boolean;
  question: LeaveQuestion | null;
  /** The description that the last save of this page kept, which the page
   * shows until it has read the card again. */
  keptDescription: { note: string; version: number } | null;
}

type Field = "title" | "description";

const EDIT_KEYS = { title: "title", description: "note" } as const;
const RULE_LABELS: Record<string, string> = { note: "description" };

function failureOf(
  outcome: Extract<UpdateOutcome, { saved: false }>,
): SaveFailure {
  if (outcome.isConflict) {
    return { kind: "conflict", reason: outcome.message };
  }
  if (outcome.problems.length > 0) {
    const reason = outcome.problems
      .map((item) => `${RULE_LABELS[item.field] ?? item.field} ${item.message}`)
      .join(", ");
    return { kind: "rule", reason };
  }
  const hint = outcome.isNotConfirmed ? ` ${EDIT_NOT_CONFIRMED_HINT}` : "";
  return { kind: "not_stored", reason: `${outcome.message}${hint}` };
}

export function createCardPageStore(save: SaveCard) {
  let openCard: OpenCard | null = null;
  // The page takes the focus once after the person shows a card, not each time
  // that it is drawn again.
  let isFocusWanted = false;
  let isClosing = false;
  const drafts: Record<Field, TextDraft | null> = {
    title: null,
    description: null,
  };
  const saving: Record<Field, Promise<void> | null> = {
    title: null,
    description: null,
  };
  let comments: CommentDraft[] = [];
  // The boxes whose post waits, by card and box.
  const sendingBoxes = new Set<string>();
  // Versions that changes of this window made on the open card.
  const ownVersions = new Set<number>();
  let hasSaved = false;
  let isDeleted = false;
  let isCopied = false;
  let question: LeaveQuestion | null = null;
  let keptDescription: CardPageSnapshot["keptDescription"] = null;
  // The text that "Keep writing" goes back to, until a page takes it.
  let focusRequest: UnsavedPart | null = null;
  // Where the person wants to go: the last choice counts while a save runs.
  let wayOut: (() => void) | null = null;
  let isLeaving = false;
  const listeners = new Set<(snapshot: CardPageSnapshot) => void>();

  function saveStateNow(): SaveState {
    if (saving.title !== null || saving.description !== null) return "saving";
    const failures = [drafts.title?.failure, drafts.description?.failure];
    if (failures.some((item) => item?.kind === "conflict")) {
      return "changed_elsewhere";
    }
    if (failures.some((item) => item != null)) return "not_saved";
    if (unsavedParts().length > 0) return "unsaved";
    return hasSaved ? "saved" : "untouched";
  }

  function takeSnapshot(): CardPageSnapshot {
    return {
      open: openCard,
      title: drafts.title && { ...drafts.title },
      description: drafts.description && { ...drafts.description },
      comments: comments.map((item) => ({
        ...item,
        isSending: sendingBoxes.has(sendingKey(openCard?.cardId, item.boxId)),
      })),
      saveState: saveStateNow(),
      isSavingTitle: saving.title !== null,
      question,
      keptDescription,
    };
  }

  const sendingKey = (cardId: string | undefined, boxId: string): string =>
    `${cardId}\n${boxId}`;

  /** Sends the text of a comment box. A kept text is no longer a draft, also
   * when the box is gone by the time the answer comes. */
  async function sendComment<Outcome extends { saved: boolean }>(
    boxId: string,
    text: string,
    send: () => Promise<Outcome>,
  ): Promise<Outcome> {
    const sentCardId = openCard?.cardId;
    const key = sendingKey(sentCardId, boxId);
    sendingBoxes.add(key);
    publish();
    const outcome = await send();
    sendingBoxes.delete(key);
    if (outcome.saved && openCard?.cardId === sentCardId) {
      comments = comments.filter(
        (item) => item.boxId !== boxId || item.text !== text,
      );
    }
    publish();
    return outcome;
  }

  function publish(): void {
    const snapshot = takeSnapshot();
    for (const listener of listeners) listener(snapshot);
  }

  function unsavedParts(): UnsavedPart[] {
    const parts: UnsavedPart[] = [];
    if (drafts.title !== null) parts.push("title");
    if (drafts.description !== null) parts.push("description");
    if (comments.length > 0) parts.push("comment");
    return parts;
  }

  function dropAll(): void {
    drafts.title = null;
    drafts.description = null;
    comments = [];
    question = null;
  }

  function open(card: OpenCard | null): void {
    openCard = card;
    isFocusWanted = card !== null;
    dropAll();
    ownVersions.clear();
    keptDescription = null;
    focusRequest = null;
    hasSaved = false;
    isDeleted = false;
    isCopied = false;
    publish();
  }

  // Only the person's own next change moves the seen version on: any other
  // version in between is a change the person did not see (0029/FR-005).
  function followOwnVersions(draft: TextDraft): void {
    while (ownVersions.has(draft.version + 1)) draft.version += 1;
  }

  function type(
    field: Field,
    seen: { version: number; text: string },
    text: string,
  ): void {
    const draft = drafts[field];
    isCopied = false;
    const start = draft?.start ?? seen.text;
    if (text === start && saving[field] === null) {
      drafts[field] = null;
    } else if (draft === null) {
      drafts[field] = { text, start, version: seen.version, failure: null };
      followOwnVersions(drafts[field] as TextDraft);
    } else {
      draft.text = text;
      // A changed text may be kept now; only the choice of a conflict stays.
      if (draft.failure?.kind !== "conflict") draft.failure = null;
    }
    publish();
  }

  async function send(field: Field): Promise<void> {
    const draft = drafts[field];
    if (draft === null || openCard === null) return;
    const sentCardId = openCard.cardId;
    const sentText = draft.text;
    draft.failure = null;
    const outcome = await save(sentCardId, () => draft.version, {
      [EDIT_KEYS[field]]: sentText,
    });
    // The person discarded the text or left the card while the save ran.
    if (openCard?.cardId !== sentCardId || drafts[field] !== draft) return;
    if (!outcome.saved) {
      draft.failure = failureOf(outcome);
      return;
    }
    hasSaved = true;
    if (field === "description") {
      keptDescription = { note: sentText, version: outcome.card.version };
    }
    ownChangeKept(sentCardId, outcome.card.version);
    if (draft.text === sentText) drafts[field] = null;
    else {
      draft.start = sentText;
      draft.version = outcome.card.version;
    }
  }

  // One save of a field runs at a time.
  async function startSave(field: Field): Promise<void> {
    while (saving[field] !== null) await saving[field];
    if (drafts[field] === null || isDeleted) return;
    saving[field] = send(field).finally(() => {
      saving[field] = null;
      publish();
    });
    publish();
    await saving[field];
  }

  /** Saves by itself: never over an open choice after a change by another,
   * never a text that broke a rule, and not a second time when the save that
   * just ran failed. */
  async function saveByItself(field: Field): Promise<void> {
    let hasWaited = false;
    while (saving[field] !== null) {
      hasWaited = true;
      await saving[field];
    }
    const kind = drafts[field]?.failure?.kind;
    if (kind === "conflict" || kind === "rule") return;
    if (hasWaited && kind === "not_stored") return;
    await startSave(field);
  }

  async function saveOver(field: Field, seenVersion: number): Promise<void> {
    const draft = drafts[field];
    if (draft === null) return;
    draft.version = seenVersion;
    await startSave(field);
  }

  function questionNow(): LeaveQuestion {
    const failures = [drafts.title?.failure, drafts.description?.failure];
    const isRefused = failures.some(
      (item) => item?.kind === "rule" || item?.kind === "conflict",
    );
    return {
      parts: unsavedParts(),
      canSaveAndGo: !isDeleted && !isRefused && comments.length === 0,
      isClose: isClosing,
    };
  }

  /** Leaves the card: saves what can be saved, then goes, or asks (FR-010). */
  async function leave(next: () => void, isClose = false): Promise<void> {
    wayOut = next;
    isClosing = isClose;
    if (isLeaving) return;
    isLeaving = true;
    question = null;
    await saveByItself("title");
    await saveByItself("description");
    isLeaving = false;
    // A copy of the text of a deleted card is all that can be kept of it.
    const isSafe = unsavedParts().length === 0 || (isDeleted && isCopied);
    if (isSafe) goOn();
    else {
      question = questionNow();
      publish();
    }
  }

  /** A close of the app window asks at once, and nothing is sent before the
   * person chooses. With nothing to lose it goes on. */
  function askToClose(next: () => void): void {
    wayOut = next;
    isClosing = true;
    if (unsavedParts().length === 0) return goOn();
    question = questionNow();
    publish();
  }

  function goOn(): void {
    const next = wayOut;
    wayOut = null;
    next?.();
  }

  function ownChangeKept(changedCardId: string, version: number): void {
    if (changedCardId !== openCard?.cardId) return;
    ownVersions.add(version);
    hasSaved = true;
    for (const draft of [drafts.title, drafts.description]) {
      if (draft !== null) followOwnVersions(draft);
    }
    publish();
  }

  return {
    get snapshot(): CardPageSnapshot {
      return takeSnapshot();
    },
    subscribe(listener: (snapshot: CardPageSnapshot) => void): () => void {
      listeners.add(listener);
      listener(takeSnapshot());
      return () => listeners.delete(listener);
    },
    unsavedParts,
    open,
    sendComment,
    leave,
    askToClose,
    typeTitle(seen: { version: number; title: string }, text: string): void {
      type("title", { version: seen.version, text: seen.title }, text);
    },
    typeDescription(
      seen: { version: number; note: string },
      text: string,
    ): void {
      type("description", { version: seen.version, text: seen.note }, text);
    },
    typeComment(boxId: string, text: string | null, comment?: Comment): void {
      const known = comments.find((item) => item.boxId === boxId);
      if (text === (known?.text ?? null)) return;
      const others = comments.filter((item) => item.boxId !== boxId);
      comments = text === null ? others : [...others, { boxId, text, comment }];
      isCopied = false;
      publish();
    },
    /** A title that was refused for a change by another goes on Enter only,
     * with the version of the card that the person sees then. */
    async saveTitle(enterSeenVersion?: number): Promise<void> {
      if (enterSeenVersion === undefined) return saveByItself("title");
      if (drafts.title?.failure?.kind !== "conflict") return startSave("title");
      await saveOver("title", enterSeenVersion);
    },
    saveDescription: (): Promise<void> => saveByItself("description"),
    /** "Save mine over it", at the version whose text the page shows. */
    saveOverTheirs: (seenVersion: number): Promise<void> =>
      saveOver("description", seenVersion),
    discardTitle(): void {
      drafts.title = null;
      publish();
    },
    discardDescription(): void {
      drafts.description = null;
      publish();
    },
    /** The text to focus after "Keep writing", once. */
    takeFocusRequest(): UnsavedPart | null {
      const part = focusRequest;
      focusRequest = null;
      return part;
    },
    keepWriting(): void {
      focusRequest = question?.parts[0] ?? null;
      question = null;
      wayOut = null;
      publish();
    },
    /** True once, for the page that the person just showed. */
    takeFocusWish(): boolean {
      const isWanted = isFocusWanted;
      isFocusWanted = false;
      return isWanted;
    },
    saveAndGo(): Promise<void> {
      const next = wayOut;
      return next === null ? Promise.resolve() : leave(next, isClosing);
    },
    discardAndGo(): void {
      dropAll();
      publish();
      goOn();
    },
    ownChangeKept,
    cardDeleted(deletedCardId: string): void {
      if (deletedCardId !== openCard?.cardId) return;
      isDeleted = true;
      publish();
    },
    textCopied(): void {
      isCopied = true;
    },
  };
}

export type CardPageStore = ReturnType<typeof createCardPageStore>;
