// SPDX-License-Identifier: AGPL-3.0-or-later

const DEFAULT_PORT = "4173";

/** Set for a run beside another one, so that each run tests its own build. */
export const OWN_PORT = process.env.E2E_PORT || undefined;
export const PREVIEW_PORT = OWN_PORT ?? DEFAULT_PORT;
export const PREVIEW_URL = `http://localhost:${PREVIEW_PORT}`;
