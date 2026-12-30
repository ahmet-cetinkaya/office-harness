// SPDX-License-Identifier: AGPL-3.0-or-later

import type { EntryLink, LinkedEntry } from "./memory-entry";

/** A part of a text: plain words, or the words of a link. */
export type TextPart =
  | { kind: "plain"; text: string }
  | { kind: "link"; text: string; target: LinkedEntry }
  | { kind: "dead"; text: string };

const OPEN = "[[";
const CLOSE = "]]";

/**
 * Finds each link of the answer in the text by its exact words. The office
 * decides what a link is, so brackets without a row stay plain (0119 contract).
 */
export function partsOf(text: string, links: readonly EntryLink[]): TextPart[] {
  const parts: TextPart[] = [];
  let plainStart = 0;
  let start = text.indexOf(OPEN);
  while (start >= 0) {
    const link = links.find(({ written }) =>
      text.startsWith(OPEN + written + CLOSE, start),
    );
    if (link === undefined) {
      start = text.indexOf(OPEN, start + 1);
      continue;
    }
    if (start > plainStart)
      parts.push({ kind: "plain", text: text.slice(plainStart, start) });
    parts.push(partOf(link));
    plainStart = start + OPEN.length + link.written.length + CLOSE.length;
    start = text.indexOf(OPEN, plainStart);
  }
  if (plainStart < text.length)
    parts.push({ kind: "plain", text: text.slice(plainStart) });
  return parts;
}

function partOf({ written, is_self, target }: EntryLink): TextPart {
  if (target !== null && !is_self)
    return { kind: "link", text: written, target };
  return { kind: is_self ? "plain" : "dead", text: written };
}

/** Each entry that the links lead to once, in the order of the text. */
export function targetsOf(links: readonly EntryLink[]): LinkedEntry[] {
  const targets = links.flatMap(({ is_self, target }) =>
    is_self || target === null ? [] : [target],
  );
  return [
    ...new Map(targets.map((target) => [target.entry_id, target])).values(),
  ];
}
