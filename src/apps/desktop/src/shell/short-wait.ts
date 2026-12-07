// SPDX-License-Identifier: AGPL-3.0-or-later

/** "waiting 5 s", "waiting 14 min", or "waiting 1 h 5 min", as the Needs you rows write them. */
const WAIT_PATTERN = /^waiting (?:(\d+) h )?(\d+) (s|min)$/;
const SPOKEN_UNIT = { s: "second", min: "minute" } as const;

/**
 * The wait time of a Needs you row in the few characters the short list has
 * room for: "5s", "14m", or "1h 5m". Text in another shape comes back as is.
 */
export function shortWait(wait: string): string {
  const match = WAIT_PATTERN.exec(wait);
  if (match === null) return wait;
  const [, hours, amount, unit] = match;
  const unitLetter = unit === "s" ? "s" : "m";
  return hours === undefined
    ? `${amount}${unitLetter}`
    : `${hours}h ${amount}${unitLetter}`;
}

function spokenAmount(amount: string, unit: string): string {
  return `${amount} ${unit}${amount === "1" ? "" : "s"}`;
}

/**
 * The wait time of a Needs you row with the units spelled out, as a speech
 * engine should read it: "waiting 5 seconds" or "waiting 1 hour 5 minutes".
 * Text in another shape comes back as is.
 */
export function spokenWait(wait: string): string {
  const match = WAIT_PATTERN.exec(wait);
  if (match === null) return wait;
  const [, hours, amount, unit] = match;
  const spoken = spokenAmount(amount, SPOKEN_UNIT[unit as "s" | "min"]);
  return hours === undefined
    ? `waiting ${spoken}`
    : `waiting ${spokenAmount(hours, "hour")} ${spoken}`;
}
