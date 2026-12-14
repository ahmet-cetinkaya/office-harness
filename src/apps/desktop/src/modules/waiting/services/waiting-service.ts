// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  readEditAnswer,
  readWaitingList,
  readWithdrawAnswer,
  type EditAnswer,
  type WaitingList,
  type WithdrawAnswer,
} from "../models/waiting-entry";

/** The typed face of the `directive.waiting.*` requests (contract section 2). */
export function createWaitingService(client: CoreClient) {
  const send = (kind: string, fields: Record<string, unknown>) =>
    client.sendRequest(kind, fields);

  return {
    list: async (agentId: string): Promise<WaitingList> =>
      readWaitingList(
        await send("directive.waiting.list", { agent_id: agentId }),
      ),
    withdraw: async (
      agentId: string,
      entryId: string,
      version: number,
    ): Promise<WithdrawAnswer> =>
      readWithdrawAnswer(
        await send("directive.waiting.withdraw", {
          agent_id: agentId,
          entry_id: entryId,
          version,
        }),
      ),
    edit: async (
      agentId: string,
      entryId: string,
      version: number,
      text: string,
    ): Promise<EditAnswer> =>
      readEditAnswer(
        await send("directive.waiting.edit", {
          agent_id: agentId,
          entry_id: entryId,
          version,
          text,
        }),
      ),
  };
}

export type WaitingService = ReturnType<typeof createWaitingService>;
