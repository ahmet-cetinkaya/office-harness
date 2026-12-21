// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ReferenceDraft } from "../../files";

/** One reference in the tray of an agent: lines of a file, with an optional note. */
export interface Reference extends ReferenceDraft {
  id: string;
  agentId: string;
  note: string;
}
