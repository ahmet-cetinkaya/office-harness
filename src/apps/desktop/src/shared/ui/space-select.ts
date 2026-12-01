// SPDX-License-Identifier: AGPL-3.0-or-later

const SPACE = " ";

/**
 * The key handlers of a button whose Space selects and whose Enter and click
 * open (0031/FR-004). A button clicks on Space by itself, so both the press
 * and the release are taken.
 */
export function spaceSelect(onselect: () => void) {
  return {
    onkeydown(event: KeyboardEvent): void {
      if (event.key !== SPACE) return;
      event.preventDefault();
      if (!event.repeat) onselect();
    },
    onkeyup(event: KeyboardEvent): void {
      if (event.key === SPACE) event.preventDefault();
    },
  };
}
