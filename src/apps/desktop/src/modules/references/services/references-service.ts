// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import type { Reference } from "../models/reference";
import {
  readSendAnswer,
  sendRequestFields,
  type SendAnswer,
} from "../models/send";

/** The typed face of `agent.references.send` (contract section 1). */
export function createReferencesService(client: CoreClient) {
  return {
    send: async (
      agentId: string,
      message: string | null,
      references: readonly Reference[],
    ): Promise<SendAnswer> =>
      readSendAnswer(
        await client.sendRequest(
          "agent.references.send",
          sendRequestFields(agentId, message, references),
        ),
      ),
  };
}
