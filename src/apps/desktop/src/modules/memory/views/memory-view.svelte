<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The memory of the whole office: the graph or the list (0119 part B). -->
<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { COMPACT_FIELD_CLASS } from "$shared/ui/field-class";
  import SelectField from "$shared/ui/select-field.svelte";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import { ConfirmDialog } from "../../agent";
  import GraphEntryRow from "../components/graph-entry-row.svelte";
  import KindSign from "../components/kind-sign.svelte";
  import MemoryGraph from "../components/memory-graph.svelte";
  import { sceneOf, type MemoryPlace } from "../models/graph-scene";
  import {
    isLooking,
    isWaiting,
    toggled,
    type GraphEntry,
    type GraphMarkFilter,
  } from "../models/memory-graph";
  import { placeText } from "../models/memory-places";
  import { scopeKey } from "../models/memory-scope";
  import { entryCountText, KIND_OPTIONS } from "../models/memory-text";
  import type { MemoryController } from "../state/memory-controller";
  import {
    INITIAL_MEMORY_VIEW,
    type MemoryShape,
  } from "../state/memory-view-controller";
  import MemorySide from "./memory-side.svelte";
  import MemoryTab from "./memory-tab.svelte";

  interface Props {
    memory: MemoryController;
    places: MemoryPlace[];
    /** False until the projects and the teams are loaded once. */
    arePlacesKnown: boolean;
    /** The entry whose row beside the graph the person points at. */
    pointedKey: string | null;
    /** The window has room for the entry beside the graph (0119/FR-013). */
    hasSide: boolean;
    /** Brings what stands beside the graph into sight. */
    onshowside: () => void;
    /** The picture of the agent that wrote a new entry. */
    face: Snippet<[agentId: string]>;
  }

  let {
    memory,
    places,
    arePlacesKnown,
    pointedKey,
    hasSide,
    onshowside,
    face,
  }: Props = $props();

  const HEADING_ID = "memory-heading";
  const QUERY_MAX_LENGTH = 200;
  const NEWS_MS = 7000;
  const EVERY_MEMORY = "";
  const MARK_FILTERS: { value: GraphMarkFilter; label: string }[] = [
    { value: "waiting", label: "waiting" },
    { value: "needs_look", label: "needs a look" },
    { value: "pinned", label: "pinned" },
  ];
  const SHAPES: { value: MemoryShape; label: string }[] = [
    { value: "graph", label: "Graph" },
    { value: "list", label: "List" },
  ];

  const uid = $props.id();
  const searchId = `${uid}-search`;

  const view = $derived(memory.view);
  let snapshot = $state.raw(INITIAL_MEMORY_VIEW);
  onMount(() => {
    return memory.view.subscribe((next) => (snapshot = next));
  });
  // An archived or moved team changes the entries without an event of theirs.
  const placesKey = $derived(
    places
      .map(({ scope, project }) => `${scopeKey(scope)} ${project?.id}`)
      .join(),
  );
  $effect(() => {
    void placesKey;
    void untrack(() => memory.loadView());
  });
  $effect(() => {
    if (arePlacesKnown) view.keepChoiceAmong(places.map(({ scope }) => scope));
  });

  /** False when this computer cannot draw the graph. */
  let canDraw = $state(true);
  const shape = $derived(
    !canDraw ||
      (snapshot.chosenShape ?? (hasSide ? "graph" : "list")) === "list"
      ? "list"
      : "graph",
  );
  const look = $derived(snapshot.look);
  const isFiltered = $derived(isLooking(look) || look.scope !== null);
  const scene = $derived(sceneOf(places, snapshot.entries));
  const chosenKey = $derived(
    look.scope === null ? EVERY_MEMORY : scopeKey(look.scope),
  );
  const openKey = $derived(
    snapshot.open?.entryId ?? (chosenKey === EVERY_MEMORY ? null : chosenKey),
  );
  const memoryOptions = $derived([
    { value: EVERY_MEMORY, label: "All memories" },
    ...places.map((place) => ({
      value: scopeKey(place.scope),
      label: placeText(place),
    })),
  ]);
  const summary = $derived(
    `${entryCountText(scene.dots.length)} in ${places.length} ${places.length === 1 ? "memory" : "memories"}, ${scene.links.length} ${scene.links.length === 1 ? "link" : "links"}`,
  );
  const foundText = $derived(
    `${snapshot.matches.length} of ${entryCountText(snapshot.entries.length)} found`,
  );
  const placeNames = $derived(
    new Map(places.map((place) => [scopeKey(place.scope), placeText(place)])),
  );
  const nameOfPlace = (entry: GraphEntry) =>
    placeNames.get(scopeKey(entry.scope)) ?? null;

  const countOfKind = (kind: string) =>
    snapshot.entries.filter((entry) => entry.kind === kind).length;
  const countOfMark = (mark: GraphMarkFilter) =>
    snapshot.entries.filter((entry) =>
      mark === "waiting" ? isWaiting(entry) : entry.marks.includes(mark),
    ).length;

  function choose(key: string): void {
    const place = places.find(({ scope }) => scopeKey(scope) === key);
    view.choose(place?.scope ?? null);
  }
  function open(entryId: string): void {
    if (hasSide) onshowside();
    if (snapshot.open?.entryId === entryId) return;
    view.leaveForm(() => void view.openEntry(entryId));
  }
  /** Without room beside it, an entry stands in the place of the graph. */
  const isEntryInPlace = $derived(
    !hasSide && (snapshot.open !== null || snapshot.isAdding),
  );
  function showAs(next: MemoryShape): void {
    if (!isEntryInPlace) return view.showAs(next);
    view.leaveDetail(() => view.showAs(next));
  }
  let root: HTMLElement;
  async function backFrom(entryId: string | null): Promise<void> {
    await tick();
    const row =
      entryId === null
        ? null
        : root.querySelector<HTMLElement>(
            `[data-graph-entry="${CSS.escape(entryId)}"], [data-memory-item="${CSS.escape(entryId)}"]`,
          );
    (row ?? root.querySelector<HTMLElement>("[data-view-heading]"))?.focus();
  }
  function press(key: string): void {
    if (!placeNames.has(key)) return open(key);
    choose(key);
    if (hasSide) onshowside();
  }
  function add(): void {
    if (!snapshot.isAdding) view.leaveForm(view.startAdding);
    if (hasSide) onshowside();
  }

  let news = $state.raw<GraphEntry | null>(null);
  let announcement = $state<string | null>(null);
  let announcementCount = $state(0);
  const arrival = $derived(snapshot.arrival);
  $effect(() => {
    const { entryIds } = arrival;
    if (entryIds.length === 0) return;
    untrack(() => {
      news =
        snapshot.entries.find((entry) => entry.entry_id === entryIds.at(-1)) ??
        null;
      announcement = `${entryCountText(entryIds.length)} came in.`;
      announcementCount += 1;
    });
  });
  // Apart from the readings, which come at any time and mostly without news.
  $effect(() => {
    if (news === null) return;
    const timer = setTimeout(() => (news = null), NEWS_MS);
    return () => clearTimeout(timer);
  });
</script>

<section
  aria-labelledby={HEADING_ID}
  bind:this={root}
  class="flex h-full min-h-0 flex-col text-ui"
>
  <ViewHeader headingId={HEADING_ID} title="Memory">
    {#snippet context()}
      {#if snapshot.phase === "ready"}
        <p role="status" class="min-w-0 truncate text-mut">
          {isFiltered ? foundText : summary}
        </p>
      {/if}
    {/snippet}
    {#snippet actions()}
      <div role="group" aria-label="Show as" class="flex gap-1">
        {#each SHAPES as { value, label } (value)}
          <Button
            variant="secondary"
            size="compact"
            pressed={shape === value}
            onclick={() => showAs(value)}
          >
            {label}
          </Button>
        {/each}
      </div>
      <Button size="compact" disabled={places.length === 0} onclick={add}>
        Add entry
      </Button>
    {/snippet}
  </ViewHeader>
  {#if snapshot.phase === "loading"}
    <p role="status" class="p-3 text-mut">Loading memory</p>
  {:else if snapshot.phase === "failed"}
    <div class="flex flex-col items-start gap-3 p-3">
      <FailureMessage
        lead="The memory could not be loaded."
        message={snapshot.failure ?? ""}
      />
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void view.load()}
      >
        Try again
      </Button>
    </div>
  {:else}
    {#if isEntryInPlace}
      <div class="min-h-0 flex-1 overflow-y-auto">
        <MemorySide
          {memory}
          {places}
          onpoint={() => {}}
          onback={(entryId) => void backFrom(entryId)}
        />
      </div>
    {/if}
    {#if snapshot.failure !== null}
      <div class="flex flex-col items-start gap-2 p-3">
        <FailureMessage
          lead="The memory could not be loaded."
          message={snapshot.failure}
        />
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void view.load()}
        >
          Try again
        </Button>
      </div>
    {/if}
    {#if !canDraw}
      <p class="px-3 pt-2 text-mut">
        This computer cannot show the graph. The list holds the same entries.
      </p>
    {/if}
    <div
      class:hidden={isEntryInPlace}
      class="flex flex-wrap items-center gap-1.5 border-b border-hair px-3 py-2"
    >
      <label for={searchId} class="sr-only">Search memory</label>
      <input
        id={searchId}
        type="search"
        placeholder="Search memory"
        maxlength={QUERY_MAX_LENGTH}
        autocomplete="off"
        spellcheck="false"
        class="{COMPACT_FIELD_CLASS} max-w-56 min-w-28 flex-1"
        value={look.query}
        oninput={(event) =>
          void view.look({ query: event.currentTarget.value })}
      />
      <SelectField
        label="Memory"
        size="compact"
        bind:value={() => chosenKey, choose}
        options={memoryOptions}
      />
      {#each KIND_OPTIONS as { value, label } (value)}
        <Button
          variant="secondary"
          size="compact"
          pressed={look.kinds.has(value)}
          onclick={() => void view.look({ kinds: toggled(look.kinds, value) })}
        >
          <span class="flex items-center gap-1.5">
            <KindSign kind={value} />{label}
            <span class="font-normal text-mut">{countOfKind(value)}</span>
          </span>
        </Button>
      {/each}
      {#each MARK_FILTERS as { value, label } (value)}
        <Button
          variant="secondary"
          size="compact"
          pressed={look.marks.has(value)}
          onclick={() => void view.look({ marks: toggled(look.marks, value) })}
        >
          <span class="flex items-center gap-1.5">
            {#if value === "waiting"}<KindSign kind="fact" isWaiting />{/if}
            {label}
            <span class="font-normal text-mut">{countOfMark(value)}</span>
          </span>
        </Button>
      {/each}
      {#if isLooking(look)}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void view.clearLook()}
        >
          Clear
        </Button>
      {/if}
    </div>
    {#if snapshot.searchFailure !== null}
      <div class="flex flex-col items-start gap-2 p-3">
        <FailureMessage
          lead="The search failed."
          message={snapshot.searchFailure}
        />
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void view.searchAgain()}
        >
          Try again
        </Button>
      </div>
    {/if}
    {#if snapshot.entries.length === 0}
      <p class="p-3">
        The memory keeps what the agents learn. No agent added an entry yet, and
        you can add one.{places.length === 0
          ? " A memory belongs to a project or a team, and there is none yet."
          : ""}
      </p>
    {/if}
    <div
      class="relative min-h-0 flex-1 flex-col {isEntryInPlace
        ? 'hidden'
        : 'flex'}"
    >
      {#if shape === "graph"}
        <MemoryGraph
          {scene}
          matches={isFiltered ? snapshot.matches : null}
          {openKey}
          {pointedKey}
          arrivedKeys={arrival.entryIds}
          {summary}
          onpress={press}
          onunavailable={() => (canDraw = false)}
        />
      {:else if look.scope !== null}
        <div class="min-h-0 flex-1 overflow-y-auto">
          {#key chosenKey}
            <MemoryTab
              {memory}
              scope={look.scope}
              outerLook={look}
              onopenentry={open}
            />
          {/key}
        </div>
      {:else}
        <ul
          aria-label="Entries"
          class="flex min-h-0 flex-1 flex-col overflow-y-auto p-1"
        >
          {#each snapshot.matches as entry (entry.entry_id)}
            <GraphEntryRow
              {entry}
              place={nameOfPlace(entry)}
              isOpen={snapshot.open?.entryId === entry.entry_id}
              hasTime
              onopen={open}
            />
          {/each}
        </ul>
      {/if}
      {#if isLooking(look) && snapshot.matches.length === 0 && (shape === "graph" || look.scope === null)}
        <p
          class="absolute inset-x-0 bottom-3.5 flex items-center justify-center gap-2 text-mut"
        >
          No entry matches
          <Button
            variant="secondary"
            size="compact"
            onclick={() => void view.clearLook()}
          >
            Clear search and filters
          </Button>
        </p>
      {/if}
      {#if news !== null}
        {@const arrived = news}
        <div
          class="absolute top-2.5 left-1/2 flex max-w-[min(92%,30rem)] -translate-x-1/2 items-center gap-2 rounded-[9px] border border-line bg-card px-2.5 py-1.5 shadow-lg"
        >
          {#if arrived.author.kind === "agent" && arrived.author.id !== null}
            <span aria-hidden="true" class="h-6 w-6 shrink-0"
              >{@render face(arrived.author.id)}</span
            >
          {/if}
          <p class="min-w-0 [overflow-wrap:anywhere]">
            <b class="font-semibold">{arrived.author.name}</b> wrote “{arrived.title}”
            in {nameOfPlace(arrived) ?? "a memory"}{isWaiting(arrived)
              ? ". It waits for you"
              : ""}
          </p>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => {
              news = null;
              open(arrived.entry_id);
            }}
          >
            Open
          </Button>
        </div>
      {/if}
    </div>
  {/if}
</section>

{#if snapshot.isAskingToDiscard}
  <ConfirmDialog
    text={{
      title: "Discard changes?",
      body: snapshot.isAdding
        ? "The new entry is not saved."
        : `The entry “${snapshot.open?.entry?.title}” has changes that are not saved.`,
      confirmLabel: "Discard changes",
      isDestructive: true,
    }}
    onconfirm={view.discardAndLeave}
    oncancel={view.keepWriting}
  />
{/if}

<Announcer {announcement} count={announcementCount} />
