// SPDX-License-Identifier: AGPL-3.0-or-later

// The open card page: every text the person typed and did not yet keep, and
// the one rule for leaving the card (0104 design). It outlives the components,
// so a view change or a lost connection drops nothing.

import type { CardEdit } from "../models/board";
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
  boxId: string;
  text: string;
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
}

export interface CardPageSnapshot {
  cardId: string | null;
  title: TextDraft | null;
  description: TextDraft | null;
  comments: CommentDraft[];
  saveState: SaveState;
  question: LeaveQuestion | null;
}

type Field = "title" | "description";

const EDIT_KEYS = { title: "title", description: "note" } as const;

function failureOf(
  outcome: Extract<UpdateOutcome, { saved: false }>,
): SaveFailure {
  const reason = outcome.message;
  if (outcome.isConflict) return { kind: "conflict", reason };
  return { kind: outcome.problems.length > 0 ? "rule" : "not_stored", reason };
}

export function createCardPageStore(save: SaveCard) {
  let cardId: string | null = null;
  const drafts: Record<Field, TextDraft | null> = {
    title: null,
    description: null,
  };
  const saving: Record<Field, Promise<void> | null> = {
    title: null,
    description: null,
  };
  let comments: CommentDraft[] = [];
  // Versions that changes of this window made on the open card.
  const ownVersions = new Set<number>();
  let hasSaved = false;
  let isDeleted = false;
  let isCopied = false;
  let question: LeaveQuestion | null = null;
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
      cardId,
      title: drafts.title && { ...drafts.title },
      description: drafts.description && { ...drafts.description },
      comments: comments.map((item) => ({ ...item })),
      saveState: saveStateNow(),
      question,
    };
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

  function open(nextCardId: string | null): void {
    cardId = nextCardId;
    dropAll();
    ownVersions.clear();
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
    }
    publish();
  }

  async function send(field: Field): Promise<void> {
    const draft = drafts[field];
    if (draft === null || cardId === null) return;
    const sentCardId = cardId;
    const sentText = draft.text;
    draft.failure = null;
    const outcome = await save(sentCardId, () => draft.version, {
      [EDIT_KEYS[field]]: sentText,
    });
    // The person discarded the text or left the card while the save ran.
    if (cardId !== sentCardId || drafts[field] !== draft) return;
    if (!outcome.saved) {
      draft.failure = failureOf(outcome);
      return;
    }
    hasSaved = true;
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

  /** Saves by itself: never over an open choice after a change by another. */
  async function saveByItself(field: Field): Promise<void> {
    while (saving[field] !== null) await saving[field];
    if (drafts[field]?.failure?.kind === "conflict") return;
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
    };
  }

  /** Leaves the card: saves what can be saved, then goes, or asks (FR-010). */
  async function leave(next: () => void): Promise<void> {
    wayOut = next;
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

  function goOn(): void {
    const next = wayOut;
    wayOut = null;
    next?.();
  }

  function ownChangeKept(changedCardId: string, version: number): void {
    if (changedCardId !== cardId) return;
    ownVersions.add(version);
    for (const draft of [drafts.title, drafts.description]) {
      if (draft !== null) followOwnVersions(draft);
    }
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
    leave,
    typeTitle(seen: { version: number; title: string }, text: string): void {
      type("title", { version: seen.version, text: seen.title }, text);
    },
    /** `markdown` is null when the editor's document is as it was opened. */
    typeDescription(
      seen: { version: number; note: string },
      markdown: string | null,
    ): void {
      const start = drafts.description?.start ?? seen.note;
      type(
        "description",
        { version: seen.version, text: seen.note },
        markdown ?? start,
      );
    },
    typeComment(boxId: string, text: string | null): void {
      const others = comments.filter((item) => item.boxId !== boxId);
      comments = text === null ? others : [...others, { boxId, text }];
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
    keepWriting(): void {
      question = null;
      wayOut = null;
      publish();
    },
    discardAndGo(): void {
      dropAll();
      publish();
      goOn();
    },
    ownChangeKept,
    cardDeleted(deletedCardId: string): void {
      if (deletedCardId !== cardId) return;
      isDeleted = true;
      publish();
    },
    textCopied(): void {
      isCopied = true;
    },
  };
}

export type CardPageStore = ReturnType<typeof createCardPageStore>;
