// SPDX-License-Identifier: AGPL-3.0-or-later

/** The project or the team that a memory belongs to. */
export interface MemoryScope {
  kind: "project" | "team";
  id: string;
}

/** What the person has not seen or decided yet in the memory of one scope. */
export interface MemoryNews {
  /** Entries that an agent added since the person last opened the tab. */
  new: number;
  /** Entries that an agent changed since then. */
  changed: number;
  /** Proposals that wait for the person. */
  waiting: number;
}

export const NO_MEMORY_NEWS: MemoryNews = { new: 0, changed: 0, waiting: 0 };

/** The key of a scope, which is also the key of its row in the tree. */
export function scopeKey(scope: MemoryScope): string {
  return `${scope.kind}:${scope.id}`;
}

/** "3 new, 1 changed, 0 waiting"; the changed part shows only when there is one. */
export function newsText(news: MemoryNews): string {
  return [
    `${news.new} new`,
    ...(news.changed > 0 ? [`${news.changed} changed`] : []),
    `${news.waiting} waiting`,
  ].join(", ");
}

/** The memory mark of a tree row, "memory: 3 new, 2 waiting", or null while
 * nothing is new, changed, or waiting (0101/FR-006). */
export function memoryMarkText(news: MemoryNews): string | null {
  const parts = [
    ...(news.new > 0 ? [`${news.new} new`] : []),
    ...(news.changed > 0 ? [`${news.changed} changed`] : []),
    ...(news.waiting > 0 ? [`${news.waiting} waiting`] : []),
  ];
  return parts.length === 0 ? null : `memory: ${parts.join(", ")}`;
}

/** The news of each scope that has some, by its key. */
export type NewsByScope = ReadonlyMap<string, MemoryNews>;

interface ScopeNewsRow extends MemoryNews {
  scope: MemoryScope;
}

/** Reads the answer of `memory.scopes`. */
export function readScopeNews(answer: unknown): NewsByScope {
  const rows = (answer as { scopes?: ScopeNewsRow[] } | null)?.scopes ?? [];
  return new Map(
    rows.map(({ scope, ...news }) => [scopeKey(scope), news] as const),
  );
}
