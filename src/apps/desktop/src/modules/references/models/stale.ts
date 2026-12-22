// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Reference } from "./reference";

/** How often a shown tray list checks its references (0091/FR-009). */
export const STALE_CHECK_INTERVAL_MS = 5_000;

export const STALE_MARK_TEXT = "changed since taken";

/** What the file of a new-side reference is now, in the terms of the check. */
export type FileSnapshot =
  | { state: "gone" | "secret" | "too_large" | "binary" }
  | { state: "text"; lines: readonly string[] };

/** Where the places that old-side references count in stand now. */
export interface Anchors {
  /** The last commit; undefined while it is not known. */
  head?: string | null;
  /** The merge base of Against base; undefined while it is not known. */
  mergeBase?: string | null;
}

/** What one pass reads. Each read may reject; the check then takes the answer as not known. */
export interface StaleSources {
  readFile: (path: string) => Promise<FileSnapshot>;
  readHead: () => Promise<string | null>;
  readMergeBase: () => Promise<string | null>;
}

/** True when every line of `taken` is in `current`, in order. */
function isSubsequence(
  taken: readonly string[],
  current: readonly string[],
): boolean {
  let next = 0;
  for (const line of current) {
    if (line === taken[next]) next += 1;
  }
  return next === taken.length;
}

// A secret-looking file is read without a reveal, so its lines are not
// there to compare: only a change of its state shows.
function isNewSideStale(reference: Reference, file: FileSnapshot): boolean {
  if (file.state === "secret") return !reference.isSecret;
  if (file.state !== "text") return true;
  if (file.lines.length < reference.last) return true;
  const now = file.lines.slice(reference.first - 1, reference.last);
  return !isSubsequence(reference.text, now);
}

function isOldSideStale(reference: Reference, anchors: Anchors): boolean {
  if (reference.commit === null) return false;
  const anchor =
    reference.source === "against_base" ? anchors.mergeBase : anchors.head;
  return anchor !== undefined && anchor !== reference.commit;
}

/** Whether a reference changed, from what the pass read. */
export function isStale(
  reference: Reference,
  files: ReadonlyMap<string, FileSnapshot>,
  anchors: Anchors,
): boolean {
  if (reference.side === "old") return isOldSideStale(reference, anchors);
  const file = files.get(reference.path);
  return file !== undefined && isNewSideStale(reference, file);
}

// A read that failed leaves the answer unknown, and an unknown answer never
// marks: the next pass asks again.
async function settled<Answer>(
  read: () => Promise<Answer>,
): Promise<Answer | undefined> {
  try {
    return await read();
  } catch {
    return undefined;
  }
}

async function readFiles(
  references: readonly Reference[],
  sources: StaleSources,
): Promise<Map<string, FileSnapshot>> {
  const paths = new Set(
    references.filter(({ side }) => side === "new").map(({ path }) => path),
  );
  const files = new Map<string, FileSnapshot>();
  await Promise.all(
    [...paths].map(async (path) => {
      const file = await settled(() => sources.readFile(path));
      if (file !== undefined) files.set(path, file);
    }),
  );
  return files;
}

async function readAnchors(
  references: readonly Reference[],
  sources: StaleSources,
): Promise<Anchors> {
  const old = references.filter(({ side }) => side === "old");
  const needs = (source: Reference["source"]) =>
    old.some((reference) => reference.source === source);
  const [head, mergeBase] = await Promise.all([
    needs("since_last_commit") ? settled(sources.readHead) : undefined,
    needs("against_base") ? settled(sources.readMergeBase) : undefined,
  ]);
  return { head, mergeBase };
}

/** One pass: the ids of the references that changed, with one read per path. */
export async function staleIdsOf(
  references: readonly Reference[],
  sources: StaleSources,
): Promise<ReadonlySet<string>> {
  const [files, anchors] = await Promise.all([
    readFiles(references, sources),
    readAnchors(references, sources),
  ]);
  return new Set(
    references
      .filter((reference) => isStale(reference, files, anchors))
      .map(({ id }) => id),
  );
}

/** The question that Send asks while references changed: singular and plural. */
export function staleQuestion(count: number) {
  const body =
    count === 1
      ? "1 reference changed since you took it. Send anyway?"
      : `${count} references changed since you took them. Send anyway?`;
  return {
    title: "Send changed references?",
    body,
    confirmLabel: "Send anyway",
    isDestructive: false,
  };
}
