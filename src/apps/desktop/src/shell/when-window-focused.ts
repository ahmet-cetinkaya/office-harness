// SPDX-License-Identifier: AGPL-3.0-or-later

/** Runs `then` once the window has the focus, or at once when it has it. */
export function whenWindowFocused(then: () => void): void {
  if (document.hasFocus()) then();
  else window.addEventListener("focus", then, { once: true });
}
