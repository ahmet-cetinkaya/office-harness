// SPDX-License-Identifier: AGPL-3.0-or-later

import { openBodyLink, toCoreRequestError } from "../../../core/api";

/** What the page shows after it asked for an address to open. */
export type LinkOpenResult =
  | { readonly opened: true }
  | { readonly opened: false; readonly message: string };

/**
 * Opens the address of a rendered link outside the app (0090/FR-005). The
 * desktop core decides which addresses open, so the page never navigates and
 * shows the refusal text of the core when the address does not open.
 */
export function createLinkOpener(
  open: (address: string) => Promise<void> = openBodyLink,
) {
  return async function openLink(address: string): Promise<LinkOpenResult> {
    try {
      await open(address);
      return { opened: true };
    } catch (rejection) {
      return { opened: false, message: toCoreRequestError(rejection).message };
    }
  };
}
