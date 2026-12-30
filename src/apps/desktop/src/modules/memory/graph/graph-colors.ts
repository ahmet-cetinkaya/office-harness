// SPDX-License-Identifier: AGPL-3.0-or-later

import type { EntryKind } from "../models/memory-item";

export interface GraphColors {
  card: string;
  text: string;
  quiet: string;
  line: string;
  waiting: string;
  chosen: string;
  plate: string;
  plateLine: string;
  ground: string;
  spoke: string;
  link: string;
  kinds: Record<EntryKind, string>;
  font: string;
}

export const FORCED_COLORS = "(forced-colors: active)";

/** The colours of the system, for a person who sets their own. The shapes, the
 * rings, and the words then tell everything (0033). */
const systemColors = (font: string): GraphColors => ({
  card: "Canvas",
  text: "CanvasText",
  quiet: "CanvasText",
  line: "CanvasText",
  waiting: "LinkText",
  chosen: "Highlight",
  plate: "Canvas",
  plateLine: "CanvasText",
  ground: "Canvas",
  spoke: "GrayText",
  link: "CanvasText",
  kinds: {
    fact: "CanvasText",
    decision: "CanvasText",
    "how-to": "CanvasText",
    warning: "CanvasText",
  },
  font,
});

/** A canvas cannot use the tokens of the page, so it reads their values. */
export function readGraphColors(element: HTMLElement): GraphColors {
  const style = getComputedStyle(element);
  if (matchMedia(FORCED_COLORS).matches) return systemColors(style.fontFamily);
  const token = (name: string) => style.getPropertyValue(`--${name}`).trim();
  return {
    card: token("card"),
    text: token("fg"),
    quiet: token("mut"),
    line: token("line"),
    waiting: token("acc"),
    chosen: token("pri"),
    plate: token("plate"),
    plateLine: token("plate-line"),
    ground: token("graph-ground"),
    spoke: token("graph-spoke"),
    link: token("graph-link"),
    kinds: {
      fact: token("kind-fact"),
      decision: token("kind-decision"),
      "how-to": token("kind-how-to"),
      warning: token("kind-warning"),
    },
    font: style.fontFamily,
  };
}
