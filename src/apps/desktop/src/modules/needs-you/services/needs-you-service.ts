// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  readConfirmations,
  type ConfirmationDecision,
  type ConfirmationEntry,
} from "../models/confirmation";
import {
  readItems,
  type NeedsYouItem,
  type ShownItemState,
} from "../models/needs-you";

/** The answer of `needs_you.list`: the agents' items and the confirmation entries. */
export interface NeedsYouList {
  items: NeedsYouItem[];
  confirmations: ConfirmationEntry[];
}

/** The typed face of the `needs_you.*` requests (contract). */
export function createNeedsYouService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);

  return {
    list: async (): Promise<NeedsYouList> => {
      const answer = await send("needs_you.list");
      return {
        items: readItems(answer),
        confirmations: readConfirmations(answer),
      };
    },
    /** Accepts or declines one confirmation item; the answer holds its state. */
    confirm: async (
      itemId: string,
      accept: boolean,
    ): Promise<ConfirmationDecision> => {
      const answer = (await send("needs_you.confirm", {
        item_id: itemId,
        accept,
      })) as { state?: unknown; reason?: unknown } | null;
      return {
        state: typeof answer?.state === "string" ? answer.state : "",
        reason: typeof answer?.reason === "string" ? answer.reason : null,
      };
    },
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
