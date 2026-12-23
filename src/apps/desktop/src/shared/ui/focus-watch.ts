// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * Watches whether focus goes to a control outside `home`, for a field that
 * takes the focus only once it is ready: a person who moved on meanwhile must
 * not lose their next key to it. The answer ends the watch and is true when
 * the last move of the focus went outside `home`; a person who came back
 * counts as one who stayed.
 */
export function watchFocusLeaving(
  home: () => HTMLElement | null,
): () => boolean {
  let hasMoved = false;
  const note = (event: FocusEvent): void => {
    const isHome =
      event.target instanceof Node && home()?.contains(event.target) === true;
    hasMoved = !isHome;
  };
  document.addEventListener("focusin", note);
  return () => {
    document.removeEventListener("focusin", note);
    return hasMoved;
  };
}
