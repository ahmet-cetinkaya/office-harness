// SPDX-License-Identifier: AGPL-3.0-or-later

const STATUS_TONES: Record<string, string> = {
  working: "text-ok",
  waiting_for_input: "text-acc",
  failed: "text-bad",
  interrupted: "text-bad",
};
const MUTED_TONE = "text-mut";

/**
 * The text colour class of a status glyph. The Agents table and the Team tree
 * share it, so the same status looks the same in both; the status word beside
 * the glyph carries the meaning, never the colour alone.
 */
export function statusToneClass(status: string): string {
  return STATUS_TONES[status] ?? MUTED_TONE;
}
