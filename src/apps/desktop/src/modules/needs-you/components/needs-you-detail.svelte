<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The detail of the Needs you view, in the place of the agent region
  (0107/FR-006, FR-009 to FR-011). -->
<script lang="ts">
  import { tick } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import Button from "$shared/ui/button.svelte";
  import { keepFocusFrom } from "$shared/ui/lost-focus";
  import { EMPTY_TEXT } from "../models/needs-you";
  import {
    CHANGE_TEXT,
    changeOf,
    newerRequestOf,
    nextEntry,
    type ViewEntry,
  } from "../models/needs-you-view";
  import type { NeedsYouController } from "../state/needs-you-controller";
  import {
    shownEntries,
    type NeedsYouScreen,
  } from "../state/needs-you-screen.svelte";
  import NeedsYouItemDetail from "./needs-you-item-detail.svelte";

  interface Props {
    entries: ViewEntry[];
    screen: NeedsYouScreen;
    controller: NeedsYouController;
    /** Opens the item's agent and keeps a report item (0107 D4). */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Goes back to the list; null while the list shows beside the detail. */
    onback: (() => void) | null;
    /** No item is left to show after an action (FR-010). */
    onlast: () => void;
    onannounce: (text: string) => void;
  }

  let {
    entries,
    screen,
    controller,
    onopen,
    onback,
    onlast,
    onannounce,
  }: Props = $props();

  const CHOOSE_TEXT = "Choose an item";

  const held = $derived(screen.held);
  // A newer report is another detail: its buttons wait again (FR-010).
  const detailKeyOf = (entry: ViewEntry): string =>
    entry.type === "item" ? `${entry.key} ${entry.row.reportId}` : entry.key;
  const detailKey = $derived(held === null ? null : detailKeyOf(held));
  // An item leaves the list while its own action runs, which is no news.
  const actingKeys = new SvelteSet<string>();
  const change = $derived(
    held === null || actingKeys.has(detailKeyOf(held))
      ? null
      : changeOf(held, entries),
  );
  let root = $state<HTMLElement | null>(null);

  let saidChange: string | null = null;
  $effect(() => {
    const news = change === null ? null : `${held?.key} ${change}`;
    if (news !== null && news !== saidChange) {
      onannounce(CHANGE_TEXT[change as "changed" | "gone"]);
    }
    saidChange = news;
  });

  /**
   * Runs an answer, decision, or dismiss of the shown item. When the office
   * takes it, the outcome shows with the next item of the list (FR-010). A
   * person who went elsewhere meanwhile stays there and only hears it.
   */
  async function act<Result>(
    run: () => Promise<Result>,
    outcomeOf: (result: Result) => string | null,
  ): Promise<Result> {
    const acted = held as ViewEntry;
    const actedKey = detailKeyOf(acted);
    const shownBefore = shownEntries(entries, screen.filters);
    actingKeys.add(actedKey);
    const result = await run();
    const outcome = outcomeOf(result);
    if (outcome !== null) {
      if (isStillShown(actedKey)) moveOn(acted, shownBefore, outcome);
      onannounce(outcome);
    }
    actingKeys.delete(actedKey);
    return result;
  }

  // The detail leaves the page while an agent shows in its place.
  const isStillShown = (key: string): boolean =>
    root !== null && screen.held !== null && detailKeyOf(screen.held) === key;

  function moveOn(
    acted: ViewEntry,
    shownBefore: ViewEntry[],
    outcome: string,
  ): void {
    const shownNow = shownEntries(entries, screen.filters);
    const next = nextEntry(shownBefore, acted.key, shownNow);
    screen.moveOn(next, outcome);
    if (next === null) onlast();
  }

  const headingOfDetail = () =>
    root?.querySelector<HTMLElement>("[data-detail-heading]");

  // A field or a button can go by itself with the focus in it.
  $effect.pre(() => {
    void entries;
    void held;
    void keepFocusFrom(root, headingOfDetail);
  });

  async function showCurrent(): Promise<void> {
    if (held === null) return;
    const current =
      held.type === "confirmation"
        ? newerRequestOf(held, entries)
        : entries.find((entry) => entry.key === held.key);
    if (current == null) return;
    screen.show(current);
    await tick();
    headingOfDetail()?.focus();
  }

  // Escape in the answer field closes only the field, which takes the event.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    if (onback === null) return;
    event.preventDefault();
    onback();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={root}
  class="flex flex-col gap-3 p-4 text-ui text-fg"
  {onkeydown}
>
  {#if onback !== null}
    <div>
      <Button variant="secondary" size="compact" onclick={onback}
        >Back to the list</Button
      >
    </div>
  {/if}
  {#if screen.notice !== null}
    <p data-outcome>{screen.notice}</p>
  {/if}
  {#if change !== null}
    <div class="flex flex-wrap items-center gap-2 rounded-md bg-s2 px-3 py-2">
      <p class="font-medium">{CHANGE_TEXT[change]}</p>
      {#if change === "changed"}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void showCurrent()}>Show the current item</Button
        >
      {:else if onback !== null}
        <Button variant="secondary" size="compact" onclick={onback}
          >Show the list</Button
        >
      {/if}
    </div>
  {/if}
  {#if held !== null}
    {#key detailKey}
      <NeedsYouItemDetail
        entry={held}
        isCurrent={change === null}
        {screen}
        {controller}
        {onopen}
        {act}
      />
    {/key}
  {:else}
    <p class="text-mut">{entries.length === 0 ? EMPTY_TEXT : CHOOSE_TEXT}</p>
  {/if}
</div>
