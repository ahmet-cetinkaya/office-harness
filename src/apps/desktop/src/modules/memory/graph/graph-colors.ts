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

/** A canvas cannot use the tokens of the page, so it reads their values. */
export function readGraphColors(element: HTMLElement): GraphColors {
  const style = getComputedStyle(element);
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
