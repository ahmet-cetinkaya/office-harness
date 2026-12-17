// SPDX-License-Identifier: AGPL-3.0-or-later

const MIDDLE_BUTTON = 1;

/**
 * Stops the middle button from pasting the primary selection or starting an
 * autoscroll on a tab; the system does both on press, before the click.
 */
export function suppressMiddlePress(event: MouseEvent): void {
  if (event.button === MIDDLE_BUTTON) event.preventDefault();
}

/** Runs `close` for a middle click, the same close as the tab's close control. */
export function closeOnMiddleClick(event: MouseEvent, close: () => void): void {
  if (event.button !== MIDDLE_BUTTON) return;
  event.preventDefault();
  close();
}
