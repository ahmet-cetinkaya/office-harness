// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The fixed colors of the sky picture in the window panes (0092/D15). Like the
 * decoration of the design copy, the sky keeps its colors in both themes, so
 * the dark theme shows the same day sky as the light theme (0092/FR-011).
 */
export const SKY_COLORS = {
  day: { zenith: "#86bdea", horizon: "#d6ebf9" },
  dusk: { zenith: "#4b4d86", horizon: "#f2a66a" },
  night: { zenith: "#060c1e", horizon: "#1a2a4f" },
  cloud: "#ffffff",
  star: "#fff4d6",
} as const;
