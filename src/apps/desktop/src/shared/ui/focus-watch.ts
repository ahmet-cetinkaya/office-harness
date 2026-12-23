// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Watches whether focus goes to a control outside `home`, for a field that
 * takes the focus only once it is ready: a person who moved on meanwhile must
 * not lose their next key to it. The answer ends the watch and is true when
 * focus moved.
 */
export function watchFocusLeaving(
  home: () => HTMLElement | null,
): () => boolean {
  let hasMoved = false;
  const note = (event: FocusEvent): void => {
    if (event.target instanceof Node && home()?.contains(event.target)) return;
    hasMoved = true;
  };
  document.addEventListener("focusin", note);
  return () => {
    document.removeEventListener("focusin", note);
    return hasMoved;
  };
}
