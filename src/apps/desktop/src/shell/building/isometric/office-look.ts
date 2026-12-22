// SPDX-License-Identifier: AGPL-3.0-or-later

import type { OfficeLight } from "../../../modules/office-light";

/*
 * The look of the Office scene by the local time (0092): day from 07:00,
 * dusk from 18:00, night from 19:00, dawn from 06:00. Dusk and dawn change
 * the look in 60 one-minute steps; the lamps switch at 18:30 and 06:30.
 */

export type Phase = "dawn" | "day" | "dusk" | "night";

export interface PhaseAt {
  phase: Phase;
  /** The minute of the hour, 0 to 59. */
  minute: number;
}

export interface OfficeLook {
  /** Counts toward night: 0 is the day look, 60 the night look. */
  step: number;
  areLampsLit: boolean;
}

export const DAY_STEP = 0;
export const NIGHT_STEP = 60;
const DAWN_HOUR = 6;
const DAY_HOUR = 7;
const DUSK_HOUR = 18;
/** The lamps switch on at half past 18 and off at half past 06. */
const LAMP_SWITCH_MINUTE = 30;
const MINUTES_PER_HOUR = 60;

export const DAY_LOOK: OfficeLook = { step: DAY_STEP, areLampsLit: false };
export const NIGHT_LOOK: OfficeLook = { step: NIGHT_STEP, areLampsLit: true };

/** The phase of a local time, and its minute. */
export function phaseAt(time: Date): PhaseAt {
  const hour = time.getHours();
  const minute = time.getMinutes();
  if (hour === DAWN_HOUR) return { phase: "dawn", minute };
  if (hour === DUSK_HOUR) return { phase: "dusk", minute };
  const isDay = hour >= DAY_HOUR && hour < DUSK_HOUR;
  return { phase: isDay ? "day" : "night", minute };
}

function clockLookOf(time: Date): OfficeLook {
  const { phase, minute } = phaseAt(time);
  if (phase === "day") return DAY_LOOK;
  if (phase === "night") return NIGHT_LOOK;
  if (phase === "dusk") {
    return { step: minute + 1, areLampsLit: minute >= LAMP_SWITCH_MINUTE };
  }
  return {
    step: MINUTES_PER_HOUR - 1 - minute,
    areLampsLit: minute < LAMP_SWITCH_MINUTE,
  };
}

export interface LookInput {
  time: Date;
  officeLight: OfficeLight;
  /** The window runs in forced colors (high contrast), which keep the day look. */
  isForcedColors: boolean;
}

/** The look for a local time, the Office light choice, and forced colors (0092/FR-001). */
export function officeLookOf({
  time,
  officeLight,
  isForcedColors,
}: LookInput): OfficeLook {
  if (isForcedColors || officeLight === "day") return DAY_LOOK;
  if (officeLight === "night") return NIGHT_LOOK;
  return clockLookOf(time);
}

/** The name of a look: `day`, `night`, or `step-<n>` between them. */
export function lookNameOf(look: OfficeLook): string {
  if (look.step === DAY_STEP) return "day";
  if (look.step === NIGHT_STEP) return "night";
  return `step-${look.step}`;
}

export function lampStateOf(look: OfficeLook): "lit" | "unlit" {
  return look.areLampsLit ? "lit" : "unlit";
}

/** The one value that tells whether two looks draw differently. */
export function lookKeyOf(look: OfficeLook): string {
  return `${lookNameOf(look)}/${lampStateOf(look)}`;
}
