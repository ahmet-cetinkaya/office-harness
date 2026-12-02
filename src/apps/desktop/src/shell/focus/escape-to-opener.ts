// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Svelte action for a menu, popup, or drawer: Escape inside it calls
 * `onclose`, then focus returns to the control that had focus when the
 * surface appeared (0033/FR-003).
 */
export function escapeToOpener(node: HTMLElement, onclose: () => void) {
  const opener = document.activeElement;

  function closeOnEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    onclose();
    // Later, so that the surface has left the page by the time focus moves.
    queueMicrotask(() => {
      if (opener instanceof HTMLElement) opener.focus();
    });
  }

  node.addEventListener("keydown", closeOnEscape);
  return { destroy: () => node.removeEventListener("keydown", closeOnEscape) };
}
