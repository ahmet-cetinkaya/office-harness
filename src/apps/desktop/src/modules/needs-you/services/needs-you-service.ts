// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  readItems,
  type NeedsYouItem,
  type ShownItemState,
} from "../models/needs-you";

/** The typed face of the `needs_you.*` requests (contract). */
export function createNeedsYouService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);

  return {
    list: async (): Promise<NeedsYouItem[]> =>
      readItems(await send("needs_you.list")),
    dismiss: async (agentId: string): Promise<NeedsYouItem[]> =>
      readItems(await send("needs_you.dismiss", { agent_id: agentId })),
    /**
     * Sends the answer with the item state the field showed. The server
     * answers the error `Refused` with the reason as its message, which the
     * caller reads.
     */
    answer: async (
      agentId: string,
      text: string,
      shown: ShownItemState,
    ): Promise<void> => {
      await send("needs_you.answer", {
        agent_id: agentId,
        text,
        report_id: shown.reportId,
        event_id: shown.eventId,
      });
    },
  };
}

export type NeedsYouService = ReturnType<typeof createNeedsYouService>;
