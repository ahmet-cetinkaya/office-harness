// SPDX-License-Identifier: AGPL-3.0-or-later

/** One page of an answer that is too large for one message. */
export interface MemoryPage {
  /** The value for `after` of the next page; null on the last one. */
  next: string | null;
  /** Another value than on the first page means that the memory changed. */
  revision: number | string;
}

/** How often a reading starts again because the memory changed under it. */
export const MAX_RESTARTS = 5;

/** The memory changed at each try, so no reading holds together. */
export class MemoryKeepsChangingError extends Error {
  constructor() {
    super("the memory changes at the moment");
  }
}

async function readOnce<Page extends MemoryPage>(
  readPage: (after: string | null) => Promise<Page>,
): Promise<Page[] | null> {
  const first = await readPage(null);
  const pages = [first];
  for (let { next } = first; next !== null;) {
    const page = await readPage(next);
    if (page.revision !== first.revision) return null;
    pages.push(page);
    next = page.next;
  }
  return pages;
}

/** Every page of one state of the memory, in order (0101 contract, Pages). */
export async function readPages<Page extends MemoryPage>(
  readPage: (after: string | null) => Promise<Page>,
): Promise<Page[]> {
  for (let restart = 0; restart <= MAX_RESTARTS; restart += 1) {
    const pages = await readOnce(readPage);
    if (pages !== null) return pages;
  }
  throw new MemoryKeepsChangingError();
}
