// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  offReasonSentence,
  repeatWords,
  type OffReason,
  type Repeat,
  type WeekdayCode,
} from "../../schedule";

/** The weekly review of a scope, which is a schedule of the office. */
export interface WeeklyReview {
  schedule_id: string;
  agent_id: string;
  agent_name: string;
  repeat: Repeat;
  is_on: boolean;
  off_reason: OffReason | null;
}

/** What runs for a scope, and what its last daily check found out about it. */
export interface MemoryChecks {
  daily_check: boolean;
  last_check_at: number | null;
  /** False when the last check did not find the folder of the project. */
  sources_checked: boolean;
  is_near_cap: boolean;
  weekly_review: WeeklyReview | null;
}

/** A review that an agent does now. */
export interface OpenReview {
  review_id: string;
  agent_id: string;
  agent_name: string;
  started_at: number;
}

/** An agent that can review a memory. */
export interface ReviewAgent {
  agent_id: string;
  name: string;
  status: string;
}

/** Who does the weekly review, and when. */
export interface WeeklyReviewChoice {
  agent_id: string;
  repeat: Repeat;
}

/** The checks of a scope that nobody has set or run yet. */
export const INITIAL_CHECKS: MemoryChecks = {
  daily_check: true,
  last_check_at: null,
  sources_checked: true,
  is_near_cap: false,
  weekly_review: null,
};

export const SOURCES_NOT_CHECKED_TEXT =
  "The project folder was not found, so the source files were not checked.";
export const NEAR_CAP_TEXT =
  "The memory is nearly full: it can hold 200 active entries. Archive what is not needed any more.";

/** The weekly repeat of one day, as the office wants it. */
export function weeklyRepeat(day: string, time: string): Repeat {
  return { kind: "weekly", days: [day as WeekdayCode], time: time.trim() };
}

/** "Bo, every Monday at 09:00", with the reason while it is off. */
export function weeklyReviewText(review: WeeklyReview | null): string {
  if (review === null) return "Off.";
  const plan = `${review.agent_name}, ${repeatWords(review.repeat)}.`;
  if (review.is_on) return plan;
  const reason =
    review.off_reason === null
      ? "Switched off."
      : offReasonSentence(review.off_reason);
  return `${plan} ${reason}`;
}
