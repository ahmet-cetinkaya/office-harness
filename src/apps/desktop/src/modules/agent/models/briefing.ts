// SPDX-License-Identifier: AGPL-3.0-or-later

import { formatTimestamp } from "$shared/utils";
import { visibleText } from "./task-text";

export type BriefingStateWord =
  | "never_briefed"
  | "briefed"
  | "changed"
  | "no_briefing"
  | "could_not_be_given";

export type BriefingWay =
  "start_instructions" | "first_prompt" | "typed" | "none";

export type BriefingDelivery = "next_update" | "next_start";

/** The Briefing section of one agent, as `agent.briefing.get` answers (0068 D14). */
export interface BriefingView {
  state: BriefingStateWord;
  text: string;
  way: BriefingWay | null;
  /** Unix ms; null when no briefing was given. */
  given_at: number | null;
  reason: string | null;
  /** The words of the parts cut to keep the text within the limit. */
  cut_parts: string[];
  /** For `changed`: the briefing the office would give now. */
  current_text: string | null;
  delivery: BriefingDelivery | null;
  /** The last change note of the session, and its time in Unix ms. */
  note_text: string | null;
  noted_at: number | null;
}

export const BRIEFING_LOADING_TEXT = "Loading the briefing";
export const BRIEFING_UNREADABLE_LEAD = "The briefing could not be read.";
export const BRIEFING_BAD_ANSWER_TEXT =
  "The office answered in a form this app does not know.";
export const BRIEFING_NEXT_START_TEXT =
  "The agent gets this briefing at its next start";
export const BRIEFING_CHANGED_TEXT =
  "The briefing changed after the agent got it";
export const BRIEFING_NONE_TEXT = "This agent gets no briefing";
export const BRIEFING_COULD_NOT_BE_GIVEN_TEXT =
  "The briefing could not be given";
export const BRIEFING_SHORTENED_TEXT = "The briefing was shortened";

const STATES: readonly unknown[] = [
  "never_briefed",
  "briefed",
  "changed",
  "no_briefing",
  "could_not_be_given",
];
const WAYS: readonly unknown[] = [
  "start_instructions",
  "first_prompt",
  "typed",
  "none",
];
const DELIVERIES: readonly unknown[] = ["next_update", "next_start"];

const WAY_TEXT: Record<BriefingWay, string> = {
  start_instructions: "start instructions",
  first_prompt: "first prompt",
  typed: "typed",
  none: "none",
};

const DELIVERY_TEXT: Record<BriefingDelivery, string> = {
  next_update: "with the next briefing update",
  next_start: "at its next start",
};

function optionalText(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

/** The answer from the wire; a missing or badly shaped one is null. */
export function readBriefing(value: unknown): BriefingView | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (!STATES.includes(fields.state) || typeof fields.text !== "string") {
    return null;
  }
  return {
    state: fields.state as BriefingStateWord,
    text: fields.text,
    way: WAYS.includes(fields.way) ? (fields.way as BriefingWay) : null,
    given_at: typeof fields.given_at === "number" ? fields.given_at : null,
    reason: optionalText(fields.reason),
    cut_parts: Array.isArray(fields.cut_parts)
      ? fields.cut_parts.filter((part) => typeof part === "string")
      : [],
    current_text: optionalText(fields.current_text),
    delivery: DELIVERIES.includes(fields.delivery)
      ? (fields.delivery as BriefingDelivery)
      : null,
    note_text: optionalText(fields.note_text),
    noted_at: typeof fields.noted_at === "number" ? fields.noted_at : null,
  };
}

/** What the section shows for one briefing, as plain text lines. */
export interface BriefingSectionText {
  /** The words that say what state the briefing is in. */
  statement: string | null;
  /** The way and the time, read before the text; null when no briefing was given. */
  givenLine: string | null;
  /** Why the agent gets none, or why the build failed. */
  reasonLine: string | null;
  /** The note that the briefing was shortened, with its cut parts. */
  shortenedLine: string | null;
  /** The note for a briefing that differs from the given one, and when the agent gets the new one. */
  changedLine: string | null;
  /** The briefing in visible form; null when there is none to show. */
  text: string | null;
  /** The briefing the agent gets next, in visible form, for a changed one. */
  currentText: string | null;
  /** The last change note with its time, read before its text; null without one. */
  note: { line: string; text: string } | null;
}

function givenLine(view: BriefingView): string | null {
  if (view.way === null || view.given_at === null) return null;
  return `Given by ${WAY_TEXT[view.way]} on ${formatTimestamp(view.given_at)}`;
}

function noteOf(view: BriefingView): BriefingSectionText["note"] {
  const text = shownText(view.note_text);
  if (text === null || view.noted_at === null) return null;
  return {
    line: `Last change note on ${formatTimestamp(view.noted_at)}`,
    text,
  };
}

function shortenedLine(view: BriefingView): string | null {
  if (view.cut_parts.length === 0) return null;
  const parts = view.cut_parts.map((part) => part.replaceAll("_", " "));
  return `${BRIEFING_SHORTENED_TEXT}: ${parts.join(", ")}`;
}

function changedLine(view: BriefingView): string | null {
  if (view.state !== "changed") return null;
  const delivery =
    view.delivery === null
      ? ""
      : `. The agent gets the new one ${DELIVERY_TEXT[view.delivery]}`;
  return `${BRIEFING_CHANGED_TEXT}${delivery}`;
}

function statementOf(view: BriefingView): string | null {
  if (view.state === "never_briefed") return BRIEFING_NEXT_START_TEXT;
  if (view.state === "no_briefing") return BRIEFING_NONE_TEXT;
  if (view.state === "could_not_be_given") {
    return BRIEFING_COULD_NOT_BE_GIVEN_TEXT;
  }
  return null;
}

function shownText(text: string | null): string | null {
  return text === null || text === "" ? null : visibleText(text);
}

/** The lines of one section state (0068/FR-005, the spec's User experience). */
export function briefingSectionText(view: BriefingView): BriefingSectionText {
  return {
    statement: statementOf(view),
    givenLine: givenLine(view),
    reasonLine: view.reason === null ? null : `Reason: ${view.reason}`,
    shortenedLine: shortenedLine(view),
    changedLine: changedLine(view),
    text: shownText(view.text),
    currentText: view.state === "changed" ? shownText(view.current_text) : null,
    note: noteOf(view),
  };
}
