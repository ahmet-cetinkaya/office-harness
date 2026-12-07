// SPDX-License-Identifier: AGPL-3.0-or-later

/** Every glyph is drawn in a square of this many units. */
export const GLYPH_SIZE = 12;

const DOT_RADIUS = 1.2;
const DOT_ROW = 6;
const DOT_COLUMNS = [2, 6, 10];

function dot(centreX: number): string {
  const diameter = DOT_RADIUS * 2;
  return `M${centreX - DOT_RADIUS} ${DOT_ROW}a${DOT_RADIUS} ${DOT_RADIUS} 0 1 0 ${diameter} 0a${DOT_RADIUS} ${DOT_RADIUS} 0 1 0 ${-diameter} 0z`;
}

const RING =
  "M6 1.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zm0 1.5a3 3 0 1 1 0 6 3 3 0 0 1 0-6z";

/**
 * The shape that goes before a status word on a plate. It repeats the word and
 * never replaces it (0032/PB-2), so an unknown status gets the ring.
 */
const GLYPH_PATHS: Record<string, string> = {
  working: "M3 1.5l7 4.5-7 4.5z",
  waiting_for_input: DOT_COLUMNS.map(dot).join(""),
  failed:
    "M2.5 1.5L6 5l3.5-3.5 1 1L7 6l3.5 3.5-1 1L6 7l-3.5 3.5-1-1L5 6 1.5 2.5z",
  asleep: "M9.5 7.5A4.5 4.5 0 0 1 4.5 2.5a4.5 4.5 0 1 0 5 5z",
  stopped: "M2.5 2.5h7v7h-7z",
  starting: RING,
  exited: "M2 5h8v2H2z",
  interrupted: "M3 2h2.2v8H3zM6.8 2H9v8H6.8z",
};

/** The path of the glyph for a status of the server (0001/FR-014). */
export function statusGlyphPath(status: string): string {
  return GLYPH_PATHS[status] ?? RING;
}
