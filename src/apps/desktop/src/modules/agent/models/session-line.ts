// SPDX-License-Identifier: AGPL-3.0-or-later

import { formatTimestamp } from "$shared/utils";
import type { NameArrival, Session } from "./agent";
import { hasStarted, sessionResultText } from "./session-end";
import { visibleText } from "./task-text";

/** The CLI does not show the session name; the office keeps it (0052/FR-003). */
export const NAME_NOT_IN_CLI = "name not in the CLI";
/** When the CLI gets a name that it does not show yet (0109). */
export const NAME_ARRIVALS: Readonly<Record<NameArrival, string>> = {
  when_free: "the CLI gets this name when the agent is free",
  with_next_message: "the CLI gets this name with the next message",
  at_next_continue: "the CLI gets this name when the session continues",
};
/** The CLI cannot reopen the session (0052/FR-005). */
export const CANNOT_BE_REOPENED = "cannot be reopened";

/** The session that a rename names: the newest one that started (0102). */
export function currentSession(sessions: Session[]): Session | undefined {
  return sessions.find((session) => hasStarted(session.exit_result));
}

function endText(session: Session): string {
  if (session.ended_at === null) return "Running";
  const result = sessionResultText(session.exit_result);
  return `Ended ${formatTimestamp(session.ended_at)}, result ${result}`;
}

/** The session name, with the task id of a task session, or null for a session with no name. */
export function sessionLabel(session: Session): string | null {
  if (session.session_name === undefined) return null;
  const name = visibleText(session.session_name);
  return session.task_id === undefined
    ? name
    : `${name}, task ${visibleText(session.task_id)}`;
}

function missingNameText(arrival: NameArrival | undefined): string {
  return arrival === undefined ? NAME_NOT_IN_CLI : NAME_ARRIVALS[arrival];
}

/** The two states of a session that 0052/FR-009 shows, as text. */
export function sessionStates(session: Session): string[] {
  const states: string[] = [];
  if (session.name_in_cli === false) {
    states.push(missingNameText(session.name_arrival));
  }
  if (session.can_reopen === false) states.push(CANNOT_BE_REOPENED);
  return states;
}

/** Start, last use for a task session, and the end of the line's run. */
export function sessionTimesText(session: Session): string {
  const started = `Started ${formatTimestamp(session.started_at)}.`;
  const lastUse =
    session.last_used_at === undefined
      ? ""
      : ` Last used ${formatTimestamp(session.last_used_at)}.`;
  return `${started}${lastUse} ${endText(session)}.`;
}

/** What a screen reader reads for the line: the name, the times, and both states. */
export function sessionAccessibleName(session: Session): string {
  const parts = [
    sessionLabel(session),
    sessionTimesText(session),
    ...sessionStates(session),
  ];
  return parts.filter((part) => part !== null).join(" ");
}

const NO_REASON = "The CLI cannot continue this session.";

/** The words on a line whose session the CLI cannot continue, with its reason as text. */
export function cannotContinueText(session: Session): string {
  return `Cannot continue: ${session.reason ?? NO_REASON}`;
}

/** A line that cannot be reopened offers no continue action (0052 UX). */
export function offersContinue(session: Session): boolean {
  return session.can_continue && session.can_reopen !== false;
}
