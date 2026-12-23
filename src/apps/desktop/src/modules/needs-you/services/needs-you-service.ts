// SPDX-License-Identifier: AGPL-3.0-or-later

import { CoreRequestError, type CoreClient } from "../../../core/api";
import {
  readConfirmations,
  type ConfirmationDecision,
  type ConfirmationEntry,
} from "../models/confirmation";
import { readDocumentPart } from "../models/item-document";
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

const UNREADABLE_DOCUMENT = "refused";
const UNREADABLE_DOCUMENT_TEXT = "the document cannot be shown";
/** How often a read starts again because the content changed under it. */
const MAX_DOCUMENT_RESTARTS = 3;

const unreadable = () =>
  new CoreRequestError(UNREADABLE_DOCUMENT, UNREADABLE_DOCUMENT_TEXT);

/** The typed face of the `needs_you.*` requests (contract). */
export function createNeedsYouService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);

  // Null when the content changed between two parts.
  async function readOneContent(documentId: string): Promise<string | null> {
    const decoder = new TextDecoder();
    let text = "";
    let offset = 0;
    let fingerprint: string | null = null;
    for (;;) {
      const part = readDocumentPart(
        await send("needs_you.document.read", {
          document_id: documentId,
          offset,
        }),
      );
      if (part === null) throw unreadable();
      if (fingerprint !== null && part.fingerprint !== fingerprint) return null;
      fingerprint = part.fingerprint;
      const bytes = Uint8Array.from(atob(part.data), (byte) =>
        byte.charCodeAt(0),
      );
      text += decoder.decode(bytes, { stream: !part.end });
      offset += bytes.length;
      if (part.end) return text;
      if (bytes.length === 0) throw unreadable();
    }
  }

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
    /** `eventId` is the latest event that the person saw. */
    dismiss: async (
      agentId: string,
      eventId?: string,
    ): Promise<NeedsYouItem[]> =>
      readItems(
        await send("needs_you.dismiss", {
          agent_id: agentId,
          ...(eventId ? { event_id: eventId } : {}),
        }),
      ),
    /**
     * The whole text of a kept document, read in parts from offset 0. A part
     * of another content starts the read again (0107 protocol).
     */
    readDocument: async (documentId: string): Promise<string> => {
      for (let restart = 0; restart <= MAX_DOCUMENT_RESTARTS; restart += 1) {
        const text = await readOneContent(documentId);
        if (text !== null) return text;
      }
      throw unreadable();
    },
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
