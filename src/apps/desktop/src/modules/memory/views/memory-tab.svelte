<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { formatTimestamp } from "$shared/utils";
  import MemoryChecks from "../components/memory-checks.svelte";
  import MemoryEntryPage from "../components/memory-entry-page.svelte";
  import MemoryForm from "../components/memory-form.svelte";
  import MemoryMoreMenu from "../components/memory-more-menu.svelte";
  import MemoryRow from "../components/memory-row.svelte";
  import type { EntryContent } from "../models/memory-entry";
  import type { MemoryItem } from "../models/memory-item";
  import {
    isLooking as isLookingFor,
    passesLook,
    type GraphLook,
  } from "../models/memory-graph";
  import type { MemoryScope } from "../models/memory-scope";
  import {
    hiddenMatches,
    itemsFor,
    type MemoryFilter,
  } from "../models/memory-search";
  import { entryCountText } from "../models/memory-text";
  import type { MemoryController } from "../state/memory-controller";
  import { INITIAL_MEMORY_TAB } from "../state/memory-tab-controller";

  interface Props {
    memory: MemoryController;
    /** The scope of the page; another scope gets another tab. */
    scope: MemoryScope;
    /** Opens an entry somewhere else than in the tab. */
    onopenentry?: (entryId: string) => void;
    /** What the person looks for in the bar of the Memory view, which then
     * stands in the place of the own search and filters. */
    outerLook?: GraphLook;
    /** Opens the Memory view with this memory chosen (0101/FR-001). */
    onopenview?: () => void;
  }

  let { memory, scope, onopenentry, outerLook, onopenview }: Props = $props();

  /** The most archived, and the most rejected, entries that a memory keeps. */
  const PUT_AWAY_CAP = 200;
  const QUERY_MAX_LENGTH = 200;
  const EMPTY_CONTENT: EntryContent = {
    title: "",
    text: "",
    kind: "fact",
    source: null,
  };

  const uid = $props.id();
  const searchId = `${uid}-search`;

  const tab = untrack(() => memory.openTab(scope));
  let snapshot = $state.raw(INITIAL_MEMORY_TAB);
  let root: HTMLElement;
  onMount(() => {
    const stop = tab.subscribe((next) => (snapshot = next));
    void tab.load();
    // The tab stays while another part of the window hides it, and what nobody
    // saw does not count as seen (0119/FR-007).
    const observer = new IntersectionObserver((changes) =>
      tab.setOnScreen(changes.at(-1)!.isIntersecting),
    );
    observer.observe(root);
    return () => {
      observer.disconnect();
      stop();
      tab.close();
    };
  });

  let query = $state("");
  let filter = $state<MemoryFilter>("all");
  let showsPutAway = $state(false);
  let isAdding = $state(false);

  const look = $derived({
    query: outerLook?.query ?? query,
    filter,
    showsPutAway,
  });
  const candidates = $derived(
    outerLook === undefined
      ? snapshot.items
      : snapshot.items.filter((item) => passesLook(item, outerLook)),
  );
  const items = $derived(itemsFor(candidates, look));
  const hiddenCount = $derived(hiddenMatches(candidates, look));
  const isLooking = $derived(
    outerLook === undefined
      ? query.trim() !== "" || filter !== "all"
      : isLookingFor(outerLook),
  );
  const filters = $derived<{ value: MemoryFilter; label: string }[]>([
    {
      value: "all",
      label: `All ${snapshot.counts.active + snapshot.counts.waiting}`,
    },
    { value: "waiting", label: `Waiting ${snapshot.counts.waiting}` },
    {
      value: "needs_look",
      label: `Needs a look ${snapshot.counts.needs_look}`,
    },
  ]);
  const checkText = $derived(
    snapshot.checks.last_check_at === null
      ? "No check ran yet."
      : `Last check ${formatTimestamp(snapshot.checks.last_check_at)}.`,
  );
  const noMatchText = $derived.by(() => {
    if (outerLook !== undefined && isLooking) return "No entry matches.";
    if (query.trim() !== "") return "No entry matches.";
    if (filter === "waiting") return "No proposal waits.";
    if (filter === "needs_look") return `Nothing needs a look. ${checkText}`;
    return "No entries yet. Agents add what they learn, and you can add an entry.";
  });

  const titleOf = (entryId: string): string | null =>
    snapshot.items.find(
      (item) => item.item_kind === "entry" && item.entry_id === entryId,
    )?.title ?? null;

  let announcement = $state<string | null>(null);
  let announcementCount = $state(0);
  function announce(text: string): void {
    announcement = text;
    announcementCount += 1;
  }
  /** What the last change did, shown and spoken. */
  let resultText = $state<string | null>(null);
  let exportFailure = $state<string | null>(null);
  function showResult(text: string): void {
    resultText = text;
    exportFailure = null;
    announce(text);
  }

  const arrival = $derived(snapshot.arrival);
  $effect(() => {
    const { count } = arrival;
    if (count > 0) {
      untrack(() => announce(`${entryCountText(count)} came in.`));
    }
  });

  let listElement = $state<HTMLElement | null>(null);
  let addButton = $state<HTMLButtonElement | null>(null);
  let entryPage = $state<ReturnType<typeof MemoryEntryPage>>();
  /** The place in the list that the open entry was opened from. */
  let openedFrom = { itemId: "", index: 0 };

  async function open(item: MemoryItem): Promise<void> {
    if (onopenentry !== undefined) return onopenentry(item.entry_id);
    openedFrom = { itemId: item.item_id, index: items.indexOf(item) };
    resultText = null;
    await tab.openEntry(item.entry_id);
    await tick();
    entryPage?.focusHeading();
  }

  /** Focus goes to the row again, or to the one in its place (0101 UX). */
  async function backToList(): Promise<void> {
    tab.closeEntry();
    await tick();
    const rows = [
      ...(listElement?.querySelectorAll<HTMLElement>("[data-memory-item]") ??
        []),
    ];
    const row =
      rows.find((shown) => shown.dataset.memoryItem === openedFrom.itemId) ??
      rows[Math.min(openedFrom.index, rows.length - 1)];
    (row ?? addButton)?.focus();
  }

  async function backAfterDelete(): Promise<void> {
    showResult("The entry was deleted.");
    // The list still holds the entry until its event comes.
    await tab.load();
    await backToList();
  }

  async function endAdding(result: string | null): Promise<void> {
    isAdding = false;
    if (result !== null) showResult(result);
    await tick();
    addButton?.focus();
  }

  async function clearLook(): Promise<void> {
    query = "";
    filter = "all";
    await tick();
    document.getElementById(searchId)?.focus();
  }
</script>

<div bind:this={root} class="flex flex-col gap-3 p-3 text-ui">
  {#if snapshot.phase === "loading"}
    <p role="status" class="text-mut">Loading memory</p>
  {:else if snapshot.phase === "failed"}
    <FailureMessage
      lead="The memory could not be loaded."
      message={snapshot.failure ?? ""}
    />
    <div>
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void tab.load()}
      >
        Try again
      </Button>
    </div>
  {:else if snapshot.open !== null}
    <div>
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void backToList()}
      >
        Back to the list
      </Button>
    </div>
    {#if resultText !== null}
      <p class="text-mut">{resultText}</p>
    {/if}
    {#if snapshot.open.phase === "gone"}
      <p role="status">This entry was deleted.</p>
    {/if}
    {#if snapshot.open.phase === "failed"}
      <FailureMessage
        lead="The entry could not be loaded."
        message={snapshot.open.failure ?? ""}
      />
      <div>
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void tab.reloadEntry()}
        >
          Try again
        </Button>
      </div>
    {:else if snapshot.open.phase === "loading"}
      <p role="status" class="text-mut">Loading the entry</p>
    {:else if snapshot.open.entry !== null}
      <MemoryEntryPage
        bind:this={entryPage}
        entry={snapshot.open.entry}
        isGone={snapshot.open.phase === "gone"}
        {tab}
        {titleOf}
        onresult={showResult}
        ondeleted={() => void backAfterDelete()}
      />
    {/if}
  {:else if isAdding}
    <MemoryForm
      heading="Add an entry"
      initial={EMPTY_CONTENT}
      current={null}
      saveLabel="Add entry"
      save={tab.add}
      onsaved={() => void endAdding("The entry was added.")}
      oncancel={() => void endAdding(null)}
    />
  {:else}
    {#if snapshot.failure !== null}
      <FailureMessage
        lead="The memory could not be read again."
        message={snapshot.failure}
      />
    {/if}
    <div class="flex flex-wrap items-center gap-2">
      {#if outerLook === undefined}
        <label for={searchId} class="sr-only">Search memory</label>
        <input
          id={searchId}
          type="search"
          placeholder="Search memory"
          maxlength={QUERY_MAX_LENGTH}
          autocomplete="off"
          spellcheck="false"
          class="{FIELD_CLASS} min-w-0 flex-1"
          bind:value={query}
        />
        <Button
          bind:element={addButton}
          size="compact"
          onclick={() => {
            resultText = null;
            isAdding = true;
          }}
        >
          Add entry
        </Button>
      {/if}
      <MemoryMoreMenu
        {tab}
        {scope}
        onresult={showResult}
        onfailure={(text) => {
          resultText = null;
          exportFailure = text;
        }}
      />
    </div>
    <div class="flex flex-wrap items-center gap-2">
      {#if outerLook === undefined}
        <div role="group" aria-label="Filter" class="flex flex-wrap gap-1">
          {#each filters as choice (choice.value)}
            <Button
              variant="secondary"
              size="compact"
              pressed={filter === choice.value}
              onclick={() => (filter = choice.value)}
            >
              {choice.label}
            </Button>
          {/each}
        </div>
      {/if}
      <label class="flex min-h-6 items-center gap-1.5">
        <input type="checkbox" bind:checked={showsPutAway} />
        Show archived ({snapshot.counts.archived} of {PUT_AWAY_CAP}) and
        rejected ({snapshot.counts.rejected} of {PUT_AWAY_CAP})
      </label>
      {#if onopenview !== undefined}
        <Button variant="secondary" size="compact" onclick={onopenview}>
          Show in the Memory view
        </Button>
      {/if}
    </div>
    {#if resultText !== null}
      <p class="[overflow-wrap:anywhere] text-mut">{resultText}</p>
    {/if}
    {#if exportFailure !== null}
      <FailureMessage
        lead="The memory was not exported."
        message={exportFailure}
      />
    {/if}
    <p role="status" class={isLooking ? "text-mut" : "sr-only"}>
      {isLooking ? `${entryCountText(items.length)} found` : ""}
    </p>
    {#if items.length === 0}
      <p>{noMatchText}</p>
      {#if hiddenCount > 0}
        <p class="text-mut">
          {hiddenCount === 1
            ? "1 entry that is archived or rejected matches."
            : `${hiddenCount} entries that are archived or rejected match.`}
        </p>
      {/if}
      {#if isLooking && outerLook === undefined}
        <div>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => void clearLook()}
          >
            Clear search and filter
          </Button>
        </div>
      {/if}
    {:else}
      <ul
        bind:this={listElement}
        aria-label="Entries"
        class="-mx-2 flex flex-col"
      >
        {#each items as item (item.item_id)}
          <MemoryRow {item} {titleOf} onopen={(opened) => void open(opened)} />
        {/each}
      </ul>
    {/if}
    <MemoryChecks
      {tab}
      checks={snapshot.checks}
      review={snapshot.review}
      lastCheckText="{checkText} Needs a look: {snapshot.counts.needs_look}."
      onresult={showResult}
    />
  {/if}
</div>

<Announcer {announcement} count={announcementCount} />
