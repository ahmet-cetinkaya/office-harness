// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Origin, SelectedPlace } from "../window-state";
import {
  regionAfter,
  REGIONS,
  type Direction,
  type Region,
} from "./region-order";
import { firstShown } from "./return-target";

const REGION_ATTRIBUTE = "data-region";
const MIDDLE_REGION = `[${REGION_ATTRIBUTE}="middle"]`;
const OWN_HEADING = "[data-view-heading]";
const VIEW_HEADING = "h1[tabindex='-1']";
/** The control of a region that takes focus first, when it is not the first
 * one by Tab, such as the title of the card page. */
const REGION_FOCUS = "[data-region-focus]";
const TABBABLE =
  "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])";
const TERMINAL = ".xterm";

function isShown(element: HTMLElement): boolean {
  return element.checkVisibility();
}

function regionRoot(region: Region): HTMLElement | null {
  return document.querySelector<HTMLElement>(
    `[${REGION_ATTRIBUTE}="${region}"]`,
  );
}

function firstTabbable(root: HTMLElement): HTMLElement | null {
  return firstShown([...root.querySelectorAll<HTMLElement>(TABBABLE)], isShown);
}

/** The heading that names the shown middle view, or null. */
export function middleHeading(): HTMLElement | null {
  const middle = document.querySelector<HTMLElement>(MIDDLE_REGION);
  return (
    middle?.querySelector<HTMLElement>(OWN_HEADING) ??
    middle?.querySelector<HTMLElement>(VIEW_HEADING) ??
    null
  );
}

export function isInTerminal(element: Element | null): boolean {
  return element?.closest(TERMINAL) != null;
}

function currentRegion(): Region | null {
  const name = document.activeElement
    ?.closest(`[${REGION_ATTRIBUTE}]`)
    ?.getAttribute(REGION_ATTRIBUTE);
  return REGIONS.find((region) => region === name) ?? null;
}

/** Moves focus into the next or previous region that shows. */
export function focusNextRegion(direction: Direction): void {
  const canTakeFocus = (region: Region) => {
    const root = regionRoot(region);
    return root !== null && isShown(root);
  };
  const region = regionAfter(currentRegion(), direction, canTakeFocus);
  if (region === null) return;
  const root = regionRoot(region) as HTMLElement;
  const preferred = root.querySelector<HTMLElement>(REGION_FOCUS);
  (preferred ?? firstTabbable(root) ?? root).focus();
}

/**
 * Moves focus to the origin of the opened agent, else to the agent's desk or
 * row in the middle view, else to the heading of the middle view (0033/FR-002).
 */
export function focusOrigin(
  origin: Origin | null,
  selectedAgentId: string | null,
  selectedPlace: SelectedPlace | null = null,
): void {
  const selector =
    selectedPlace !== null
      ? `[data-row-key="${CSS.escape(`${selectedPlace.kind}:${selectedPlace.id}`)}"]`
      : selectedAgentId === null
        ? null
        : `[data-agent-id="${CSS.escape(selectedAgentId)}"]`;
  const place =
    selector === null
      ? null
      : document.querySelector<HTMLElement>(`${MIDDLE_REGION} ${selector}`);
  firstShown(
    [origin?.element?.deref(), place, middleHeading()],
    isShown,
  )?.focus();
}
