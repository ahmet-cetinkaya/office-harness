// SPDX-License-Identifier: AGPL-3.0-or-later

import { SvelteMap, SvelteSet } from "svelte/reactivity";
import {
  changeOf,
  NO_FILTERS,
  projectGroups,
  type ViewEntry,
  type ViewFilters,
} from "../models/needs-you-view";

/** The entries that the filters let through, in the order of the list. */
export const shownEntries = (
  entries: readonly ViewEntry[],
  filters: ViewFilters,
): ViewEntry[] =>
  projectGroups(entries, filters).flatMap((group) => group.entries);

/**
 * What the person has on the Needs you screen of one window, kept until the
 * app closes: the filters, the item of the detail, and its open answer field.
 */
export function createNeedsYouScreen() {
  let filters = $state.raw<ViewFilters>(NO_FILTERS);
  // The item as the detail shows it. A replaced or ended item stays here, so
  // the person keeps what they were reading (0107/FR-011).
  let held = $state.raw<ViewEntry | null>(null);
  let notice = $state<string | null>(null);
  const answeringAgentIds = new SvelteSet<string>();
  let hasFocusRequest = false;
  // Every choice that was picked from, by agent, so a pick replaces a pick.
  const offeredChoices = new SvelteMap<string, ReadonlySet<string>>();

  return {
    get filters() {
      return filters;
    },
    set filters(next: ViewFilters) {
      filters = next;
    },
    get held() {
      return held;
    },
    /** The outcome of the last answer, decision, or dismiss. */
    get notice() {
      return notice;
    },
    show(entry: ViewEntry): void {
      held = entry;
      notice = null;
    },
    /** The view opens: an ended item goes, and with room the first one shows. */
    open(entries: readonly ViewEntry[], hasRoom: boolean): void {
      notice = null;
      if (held !== null && changeOf(held, entries) !== null) held = null;
      if (held === null && hasRoom) {
        held = shownEntries(entries, filters)[0] ?? null;
      }
    },
    /** Takes the live values of the shown item while it is the same one. */
    follow(entries: readonly ViewEntry[]): void {
      if (held === null || changeOf(held, entries) !== null) return;
      const live = entries.find((entry) => entry.key === held?.key);
      if (live !== undefined && live !== held) held = live;
    },
    /** After an action: says the outcome and shows the next item, if any. */
    moveOn(next: ViewEntry | null, outcome: string): void {
      held = next;
      notice = outcome;
      hasFocusRequest = next !== null;
    },
    /** True once after `moveOn`, for the detail of the next item. */
    takeFocusRequest(): boolean {
      const wanted = hasFocusRequest;
      hasFocusRequest = false;
      return wanted;
    },
    /** The choices of this and of earlier reports of the agent (FR-007). */
    noteChoices(
      agentId: string,
      choices: readonly string[],
    ): ReadonlySet<string> {
      const known = new SvelteSet([
        ...(offeredChoices.get(agentId) ?? []),
        ...choices,
      ]);
      offeredChoices.set(agentId, known);
      return known;
    },
    isAnswering: (agentId: string) => answeringAgentIds.has(agentId),
    openAnswer: (agentId: string) => void answeringAgentIds.add(agentId),
    closeAnswer: (agentId: string) => void answeringAgentIds.delete(agentId),
  };
}

export type NeedsYouScreen = ReturnType<typeof createNeedsYouScreen>;
