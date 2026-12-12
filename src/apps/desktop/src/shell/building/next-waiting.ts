// SPDX-License-Identifier: AGPL-3.0-or-later

/** Why Next waiting found no desk: no item at all, or only items whose desks the project choice or the search hides. */
export type NoWaitingReason = "nobody" | "hidden";

/** Where Next waiting moves keyboard focus, or why it stays (0051/FR-003). */
export type NextWaiting =
  { kind: "desk"; agentId: string } | { kind: "none"; reason: NoWaitingReason };

const NO_WAITING_TEXT: Record<NoWaitingReason, string> = {
  nobody: "No agent needs you.",
  hidden: "No agent in the current project choice or search needs you.",
};

/**
 * The desk that Next waiting moves to. `order` holds the agent ids of the
 * Needs you items in their order (0008/FR-003), `shownDeskIds` the desks that
 * show, and `fromDeskId` the desk that has, or last had, keyboard focus. The
 * desk after `fromDeskId` in that order is next, after the last comes the
 * first, and a start from a desk without an item, or from none, takes the
 * first.
 */
export function nextWaiting(
  order: readonly string[],
  shownDeskIds: readonly string[],
  fromDeskId: string | null,
): NextWaiting {
  const shown = new Set(shownDeskIds);
  const waiting = order.filter((agentId) => shown.has(agentId));
  if (waiting.length === 0) {
    return { kind: "none", reason: order.length === 0 ? "nobody" : "hidden" };
  }
  const from = fromDeskId === null ? -1 : waiting.indexOf(fromDeskId);
  return { kind: "desk", agentId: waiting[(from + 1) % waiting.length] };
}

/** The text that says why Next waiting moved nowhere. */
export function noWaitingText(reason: NoWaitingReason): string {
  return NO_WAITING_TEXT[reason];
}

type KeyPress = Pick<KeyboardEvent, "key" | "ctrlKey" | "altKey" | "metaKey">;

/**
 * True for the key N on a desk, in either case, without Ctrl, Alt, or Cmd,
 * so that the app shortcuts and the text keys of the system stay free.
 */
export function isNextWaitingKey(event: KeyPress): boolean {
  return (
    (event.key === "n" || event.key === "N") &&
    !event.ctrlKey &&
    !event.altKey &&
    !event.metaKey
  );
}
