// SPDX-License-Identifier: AGPL-3.0-or-later

/** How the forces of the graph feel; 1 is what the app comes with. */
export interface GraphStrengths {
  /** How strongly the points push each other away. */
  push: number;
  /** How strongly a line pulls. */
  pull: number;
  /** How long a line is at rest. */
  distance: number;
}

export type StrengthName = keyof GraphStrengths;

export const DEFAULT_STRENGTHS: GraphStrengths = {
  push: 1,
  pull: 1,
  distance: 1,
};

/** Ends at which the graph still rests and holds together (0119/SC-012). */
export const STRENGTH_RANGES: Record<
  StrengthName,
  { label: string; least: number; most: number }
> = {
  push: { label: "Push", least: 0.2, most: 3 },
  pull: { label: "Pull", least: 0.3, most: 3 },
  distance: { label: "Distance", least: 0.6, most: 1.8 },
};
export const STRENGTH_STEP = 0.1;
export const STRENGTH_NAMES = Object.keys(STRENGTH_RANGES) as StrengthName[];

/** Reads kept values; each one that cannot be read is the one of the app. */
export function readStrengths(kept: string | null): GraphStrengths {
  let values: Partial<Record<StrengthName, unknown>> | null = null;
  try {
    values = JSON.parse(kept ?? "null");
  } catch {
    // Something else stands in the storage, so all three are the app's.
  }
  const strengths = { ...DEFAULT_STRENGTHS };
  for (const name of STRENGTH_NAMES) {
    const value = values?.[name];
    const { least, most } = STRENGTH_RANGES[name];
    if (typeof value === "number" && value >= least && value <= most)
      strengths[name] = value;
  }
  return strengths;
}
