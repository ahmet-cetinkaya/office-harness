// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient, ServerEvent } from "../../../core/api";
import {
  PROTECTION_CHANGED_EVENT,
  PROTECTION_REQUEST,
  readProtection,
  type ProtectionView,
} from "../models/protection";
import {
  readSharedService,
  SHARED_SERVICE_REQUEST,
} from "../models/shared-service";

export const INITIAL_PROTECTION: ProtectionView = { kind: "loading" };

/**
 * The state of the private files for the Office token card (0080/FR-005):
 * read once when the card opens, again on Retry, and replaced by each
 * `protection.changed` event.
 */
export function createProtectionController(client: CoreClient) {
  let view = INITIAL_PROTECTION;
  const listeners = new Set<(view: ProtectionView) => void>();

  function publish(next: ProtectionView): void {
    view = next;
    for (const listener of listeners) listener(view);
  }

  function handleEvent(event: ServerEvent): void {
    if (event.type !== PROTECTION_CHANGED_EVENT) return;
    const protection = readProtection(event);
    if (protection !== null) publish({ kind: "read", protection });
  }

  return {
    get view(): ProtectionView {
      return view;
    },

    /** Calls back on each change, starting with the current view. */
    subscribe(listener: (view: ProtectionView) => void): () => void {
      listeners.add(listener);
      listener(view);
      return () => listeners.delete(listener);
    },

    /** Asks the server for the state; a failed or wrong answer shows Retry. */
    load: async (): Promise<void> => {
      publish({ kind: "loading" });
      try {
        const protection = readProtection(
          await client.sendRequest(PROTECTION_REQUEST, {}),
        );
        publish(
          protection === null
            ? { kind: "failed" }
            : { kind: "read", protection },
        );
      } catch {
        publish({ kind: "failed" });
      }
    },

    /** Asks whether a shared service runs; a look that fails counts as no. */
    isSharedServiceRunning: async (): Promise<boolean> => {
      try {
        return readSharedService(
          await client.sendRequest(SHARED_SERVICE_REQUEST, {}),
        );
      } catch {
        return false;
      }
    },

    /** Listens for the server's events. Call it once. */
    watch: async (): Promise<void> => {
      try {
        await client.watchEvents(handleEvent);
      } catch {
        // Without events the card shows the state read when it opened.
      }
    },
  };
}

export type ProtectionController = ReturnType<
  typeof createProtectionController
>;
