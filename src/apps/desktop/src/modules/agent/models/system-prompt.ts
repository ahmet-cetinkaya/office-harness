// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  characterCount,
  countText,
  limitProblem,
  type TextLimit,
} from "./text-limit";

/** What the office answers for the system prompt of one agent (0079 contract). */
export interface SystemPromptView {
  agent_id: string;
  /** The text in use, with each stored secret value replaced. */
  text: string;
  source: "default" | "custom";
  length: number;
  max_length: number;
  is_expert_mode: boolean;
  can_restore: boolean;
}

export const SYSTEM_PROMPT_MAX_CHARACTERS = 4000;
/** Past this count the field speaks its count to a screen reader (0079 UX). */
export const SYSTEM_PROMPT_NEAR_LIMIT = 3800;

/** The rules of a save, in the words of the office (0079/FR-006). */
export const SYSTEM_PROMPT_CONTROL_TEXT =
  "A system prompt holds line breaks and no other control character";
export const SYSTEM_PROMPT_TOO_LONG_TEXT =
  "A system prompt has at most 4,000 characters";
export const SYSTEM_PROMPT_BLANK_TEXT =
  "A system prompt must not be blank; restore the default instead";

export const RESTORE_OFF_REASON = "The text is already the default";

const SYSTEM_PROMPT_LIMIT: TextLimit = {
  maxCharacters: SYSTEM_PROMPT_MAX_CHARACTERS,
  controlText: SYSTEM_PROMPT_CONTROL_TEXT,
  tooLongText: SYSTEM_PROMPT_TOO_LONG_TEXT,
};

const SOURCE_TEXT: Record<SystemPromptView["source"], string> = {
  default: "Default",
  custom: "Custom",
};

/** The line before the text, for example "Source: Default, 3,926 of 4,000 characters". */
export function systemPromptSourceText(view: SystemPromptView): string {
  return `Source: ${SOURCE_TEXT[view.source]}, ${countText(view.length, view.max_length)}`;
}

export function systemPromptCountText(text: string): string {
  return countText(characterCount(text), SYSTEM_PROMPT_MAX_CHARACTERS);
}

/** What a screen reader hears about the count: nothing until the limit is near. */
export function systemPromptSpokenCount(text: string): string {
  return characterCount(text) > SYSTEM_PROMPT_NEAR_LIMIT
    ? systemPromptCountText(text)
    : "";
}

/** The rule that a text breaks, or null when the office keeps it. */
export function systemPromptProblem(text: string): string | null {
  const problem = limitProblem(text, SYSTEM_PROMPT_LIMIT);
  if (problem !== null) return problem;
  return text.trim() === "" ? SYSTEM_PROMPT_BLANK_TEXT : null;
}

/** Why "Restore default" is off, or null while it is on. */
export function restoreOffReason(view: SystemPromptView): string | null {
  return view.can_restore ? null : RESTORE_OFF_REASON;
}
