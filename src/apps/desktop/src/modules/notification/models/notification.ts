// SPDX-License-Identifier: AGPL-3.0-or-later

/** One notification of the list (contract `notification.list`, D4). */
export interface NotificationRow {
  id: string;
  /** Null for a row that no agent owns: the missed schedule runs (0025). */
  agent_id: string | null;
  /** The agent's name at creation, kept for the rows of a deleted agent. */
  agent_name: string;
  event: string;
  /** The limit's name for an `auto_hold`, the reason for a `resume_hold` or a `temp_ended`, the report kind for a `report`, the OS reason for a `leftover_kept`, who changed which fields for a `definition_changed` (never a command value); null otherwise. */
  detail?: string | null;
  created_at: number;
  /** Null while unread (FR-007). */
  read_at: number | null;
}

const EVENT_TEXT: Record<string, string> = {
  exited: "exited",
  failed: "failed",
  waiting_for_input: "waits for your input",
  permission_asked: "asks permission",
  bell: "rang the bell",
};

const EVENT_WAITING_FOR_INPUT = "waiting_for_input";
/** The details an exact session gives a waiting notification (0024 D10). */
const TURN_DETAIL_TEXT: Record<string, string> = {
  turn_stopped: "finished its turn",
  turn_failed: "its turn ended with an error",
};
const EVENT_AUTO_HOLD = "auto_hold";
const EVENT_RESUME_HOLD = "resume_hold";
const EVENT_REPORT = "report";
const EVENT_TEMP_ENDED = "temp_ended";
/** A kept-awake CEO waits for the person; the server's detail names the CEO again, so the row does not use it (0088, FR-002). */
const EVENT_KEEP_AWAKE_WAITING = "keep_awake_waiting";
const KEEP_AWAKE_WAITING_TEXT =
  "is kept awake but waits for you: a process of its last session may still run";
/** A schedule run's result, or the missed runs of schedules (0025). */
export const EVENT_SCHEDULE = "schedule";
/** An agent changed the definition of another agent (0037, FR-008). */
const EVENT_DEFINITION_CHANGED = "definition_changed";
/** An agent changed the office structure, or asks the person to confirm an action (0074, FR-005, FR-007). */
const EVENT_STRUCTURE_CHANGED = "structure_changed";
const EVENT_CONFIRMATION_REQUESTED = "confirmation_requested";
/** Waiting entries that could not be read at the server start (0063, FR-003). */
const EVENT_WAITING_ENTRIES_LOST = "waiting_entries_lost";
const WAITING_ENTRIES_LOST_TITLE = "Waiting entries lost at the start";
/** An agent's leftover process that the sweep could not end (0017, FR-006). */
export const EVENT_LEFTOVER_KEPT = "leftover_kept";
/**
 * Events the agent's terminal does not show, so they stay unread and ping
 * the OS even while that terminal is open and focused: the holds (0007,
 * 0013/PB-6), a report for the person (0015, MODIFIED 0003/FR-006), and a
 * leftover that could not be ended (0017).
 */
const EVENTS_NEVER_READ_ON_ARRIVAL: readonly string[] = [
  EVENT_AUTO_HOLD,
  EVENT_RESUME_HOLD,
  EVENT_REPORT,
  EVENT_LEFTOVER_KEPT,
];

/** Whether the focused-terminal exception must not mark this event read. */
export function isNeverReadOnArrival(event: string): boolean {
  return EVENTS_NEVER_READ_ON_ARRIVAL.includes(event);
}

/** How many refusals by one limit put an agent on hold (0007 D7). */
const AUTO_HOLD_REFUSALS = 3;

/**
 * An event as text; a kind this app does not know is shown as sent. An
 * automatic hold names the limit that it came from, when the row has one.
 */
export function eventText(event: string, detail: string | null = null): string {
  if (event === EVENT_AUTO_HOLD) {
    const base = `was put on hold after ${AUTO_HOLD_REFUSALS} refusals`;
    return detail === null ? base : `${base} by the limit "${detail}"`;
  }
  if (event === EVENT_RESUME_HOLD) {
    const base = "was put on hold";
    return detail === null ? base : `${base}: ${detail}`;
  }
  if (event === EVENT_LEFTOVER_KEPT) {
    const base = "has a leftover process that could not be ended";
    return detail === null ? base : `${base}: ${detail}`;
  }
  if (event === EVENT_REPORT) {
    return detail === null ? "sent a report" : `sent a report: ${detail}`;
  }
  if (event === EVENT_DEFINITION_CHANGED) {
    const base = "had its definition changed";
    return detail === null ? base : `${base}: ${detail}`;
  }
  if (event === EVENT_STRUCTURE_CHANGED) {
    const base = "changed the office structure";
    return detail === null ? base : `${base}: ${detail}`;
  }
  if (event === EVENT_CONFIRMATION_REQUESTED) {
    const base = "asks you to confirm an action";
    return detail === null ? base : `${base}: ${detail}`;
  }
  if (event === EVENT_KEEP_AWAKE_WAITING) return KEEP_AWAKE_WAITING_TEXT;
  if (event === EVENT_SCHEDULE || event === EVENT_WAITING_ENTRIES_LOST) {
    return detail ?? "";
  }
  if (event === EVENT_WAITING_FOR_INPUT && detail !== null) {
    return TURN_DETAIL_TEXT[detail] ?? EVENT_TEXT[event];
  }
  if (event === EVENT_TEMP_ENDED) {
    return detail === null ? "ended" : `ended: ${detail}`;
  }
  return EVENT_TEXT[event] ?? event.replaceAll("_", " ");
}

/** Whether opening the row opens the schedules view, not an agent (0025). */
export function opensSchedules(row: NotificationRow): boolean {
  return row.event === EVENT_SCHEDULE;
}

/** What a row of a deleted agent says instead of opening (edge case). */
export const DELETED_TEXT = "agent deleted";

/** The row's name as one sentence, in the row's reading order (D11). */
export function rowText(row: NotificationRow, agentExists: boolean): string {
  const parts = [osNotificationTitle(row), eventText(row.event, row.detail)];
  if (row.agent_id !== null && !agentExists) parts.push(DELETED_TEXT);
  return parts.filter((part) => part !== "").join(", ");
}

/** What the live region announces for one new notification. */
export function announcementText(row: NotificationRow): string {
  return `${row.agent_name} ${eventText(row.event, row.detail)}`.trim();
}

/** The title of the OS notification of one row; the lost entries have no agent name. */
export function osNotificationTitle(row: NotificationRow): string {
  return row.event === EVENT_WAITING_ENTRIES_LOST
    ? WAITING_ENTRIES_LOST_TITLE
    : row.agent_name;
}

/** True while the user has not opened the notification (FR-007). */
export function isUnread(row: NotificationRow): boolean {
  return row.read_at === null;
}

export function unreadCount(rows: NotificationRow[]): number {
  return rows.filter(isUnread).length;
}

/** The list order: unread first, then newest first (D4). */
export function sortRows(rows: NotificationRow[]): NotificationRow[] {
  return [...rows].sort((first, second) => {
    if (isUnread(first) !== isUnread(second)) return isUnread(first) ? -1 : 1;
    return second.created_at - first.created_at;
  });
}

/**
 * The one OS notification for the agents whose leftovers could not be ended
 * (0017, FR-006): it names each agent once, in the order the rows came.
 */
export function leftoverKeptBody(agentNames: string[]): string {
  const names = [...new Set(agentNames)].join(", ");
  return `Could not end a leftover process of: ${names}`;
}
