// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, type Page } from "@playwright/test";

const MIN_TEXT_PX = 12;

/** The problems of the window as it shows now: scroll, clipping, small text. */
export async function scanWindow(page: Page): Promise<string[]> {
  return page.evaluate((minimumText) => {
    const problems: string[] = [];
    const root = document.documentElement;
    if (root.scrollWidth > root.clientWidth) {
      problems.push(
        `sideways scroll ${root.scrollWidth} > ${root.clientWidth}`,
      );
    }
    // The open view tabs and the board columns scroll sideways, so their text
    // past the edge is reachable.
    const SCROLL_STRIPS = "ul[aria-label='Open views'], [data-board-columns]";
    const isScrollable = (value: string) =>
      value === "auto" || value === "scroll";
    const isCut = (value: string) => value === "hidden" || value === "clip";
    const clippedBy = (node: Element, box: DOMRect): string | null => {
      for (
        let parent: Element | null = node;
        parent !== null;
        parent = parent.parentElement
      ) {
        const style = getComputedStyle(parent);
        const parentBox = parent.getBoundingClientRect();
        const isCutRight =
          isCut(style.overflowX) && box.right > parentBox.right + 1;
        const isCutBottom =
          isCut(style.overflowY) && box.bottom > parentBox.bottom + 1;
        if (isCutRight || isCutBottom) return parent.tagName.toLowerCase();
        if (isScrollable(style.overflowX) || isScrollable(style.overflowY)) {
          return null;
        }
      }
      return null;
    };
    const walker = document.createTreeWalker(
      document.body,
      NodeFilter.SHOW_TEXT,
    );
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const text = node.textContent?.trim() ?? "";
      const element = node.parentElement;
      if (text === "" || element === null) continue;
      if (!element.checkVisibility({ visibilityProperty: true })) continue;
      if (element.closest(".xterm") !== null) continue;
      // Screen-reader-only text is cut on purpose and never seen.
      if (element.closest(".sr-only") !== null) continue;
      const own = element.getBoundingClientRect();
      if (own.width <= 1 && own.height <= 1) continue;
      const style = getComputedStyle(element);
      const where = `${element.tagName.toLowerCase()} "${text.slice(0, 30)}"`;
      if (parseFloat(style.fontSize) < minimumText) {
        problems.push(`${style.fontSize} text: ${where}`);
      }
      const range = document.createRange();
      range.selectNodeContents(node);
      const box = range.getBoundingClientRect();
      const isInScrollStrip = element.closest(SCROLL_STRIPS) !== null;
      if (
        box.width > 0 &&
        box.right > window.innerWidth + 1 &&
        !isInScrollStrip
      ) {
        problems.push(`text past the window edge: ${where}`);
      }
      const cutBy = clippedBy(element, box);
      const isEllipsis = style.textOverflow === "ellipsis";
      if (cutBy !== null && !isEllipsis) {
        problems.push(`text cut by ${cutBy}: ${where}`);
      }
    }
    return problems;
  }, MIN_TEXT_PX);
}

export async function expectCleanWindow(page: Page): Promise<void> {
  expect(await scanWindow(page)).toEqual([]);
}
