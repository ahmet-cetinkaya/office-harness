// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError, type CoreClient } from "../../../core/api";

export interface TokenSnapshot {
  isRegenerating: boolean;
  /** The refusal text of the last attempt, or null. */
  failure: string | null;
  /** True after a regenerate that the server accepted. */
  isRegenerated: boolean;
}

export const INITIAL_TOKEN: TokenSnapshot = {
  isRegenerating: false,
  failure: null,
  isRegenerated: false,
};

const REQUEST_FAILED = "The request failed.";

/**
 * Regenerates the office token (0001/FR-010). The server closes this app's
 * connection too, and the view with it, so the result lives here and the
 * view shows it again after the core reconnects with the new token.
 */
export function createTokenController(client: CoreClient) {
  let snapshot = INITIAL_TOKEN;
  const listeners = new Set<(snapshot: TokenSnapshot) => void>();

  function publish(next: TokenSnapshot): void {
    snapshot = next;
    for (const listener of listeners) listener(snapshot);
  }

  return {
    get snapshot(): TokenSnapshot {
      return snapshot;
    },

    /** Calls back on each change, starting with the current snapshot. */
    subscribe(listener: (snapshot: TokenSnapshot) => void): () => void {
      listeners.add(listener);
      listener(snapshot);
      return () => listeners.delete(listener);
    },

    /** Forgets a shown success, so that the next visit starts plain. */
    dismissResult(): void {
      if (snapshot.isRegenerated)
        publish({ ...snapshot, isRegenerated: false });
    },

    /** Sends the request once; a request that is running is not sent twice. */
    regenerate: async (): Promise<void> => {
      if (snapshot.isRegenerating) return;
      publish({ isRegenerating: true, failure: null, isRegenerated: false });
      try {
        await client.sendRequest("token.regenerate", {});
        publish({ isRegenerating: false, failure: null, isRegenerated: true });
      } catch (rejection) {
        publish({
          isRegenerating: false,
          failure: toCoreRequestError(rejection).message || REQUEST_FAILED,
          isRegenerated: false,
        });
      }
    },
  };
}

export type TokenController = ReturnType<typeof createTokenController>;
