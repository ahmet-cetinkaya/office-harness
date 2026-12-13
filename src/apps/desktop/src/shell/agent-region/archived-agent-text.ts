// SPDX-License-Identifier: AGPL-3.0-or-later

import { formatTimestamp } from "$shared/utils";
import { actorText } from "../../modules/audit";

/** The actor that the person's own actions record. */
const PERSON_ACTOR = "user";
const PERSON_TEXT = "the person";

/** The last place of an archived CEO, which had no team and no parent. */
export const CEO_PLACE_TEXT = "CEO";
export const ARCHIVED_TERMINAL_NOTE =
  "Archived. The last stored output shows. The terminal takes no input.";
export const ARCHIVED_SESSIONS_NOTE =
  "Sessions of an archived agent cannot be continued. Restore the agent first.";

/** Who archived the agent, as the header and the Archive section say it. */
export function archiveActorText(actor: string): string {
  return actor === PERSON_ACTOR ? PERSON_TEXT : actorText(actor);
}

/** The line under the name in the header of an archived agent (0044 design). */
export function archivedNoteText(at: number, by: string): string {
  return `Archived ${formatTimestamp(at)} by ${archiveActorText(by)}. Everything is kept. Restore to use it again.`;
}

/** The Set row of the Archive section: how many agents the archive took with it. */
export function archiveSetText(agentCount: number): string {
  return agentCount === 1
    ? "this agent alone"
    : `${agentCount} agents archived together`;
}
