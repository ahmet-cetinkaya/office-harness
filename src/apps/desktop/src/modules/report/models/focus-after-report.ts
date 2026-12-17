// SPDX-License-Identifier: AGPL-3.0-or-later

const HEADING = "h1";
const OPEN_DIALOG = "dialog[open]";
const FOCUSABLE =
  "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])";

/**
 * Puts focus where the Report window leaves it (0072/FR-004): the dialog's
 * own return to the Report button has already run. When that button no longer
 * shows, focus goes to the first control of a dialog that is still open, or
 * to the heading of the view that shows.
 */
export function focusAfterReport(page: Document = document): void {
  const active = page.activeElement;
  if (active !== null && active !== page.body) return;
  const dialog = page.querySelector<HTMLElement>(OPEN_DIALOG);
  const target =
    dialog?.querySelector<HTMLElement>(FOCUSABLE) ??
    page.querySelector<HTMLElement>(HEADING);
  target?.focus();
}
