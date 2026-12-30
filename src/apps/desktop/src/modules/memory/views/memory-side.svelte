<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- What stands beside the graph: the open entry, the chosen memory, or what
  waits, is new, and needs a look (0119/FR-007). -->
<script lang="ts">
  import { tick } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import GraphEntryRow from "../components/graph-entry-row.svelte";
  import MemoryEntryPage from "../components/memory-entry-page.svelte";
  import MemoryForm from "../components/memory-form.svelte";
  import type { MemoryPlace } from "../models/graph-scene";
  import {
    isLooking,
    isWaiting,
    type GraphEntry,
  } from "../models/memory-graph";
  import { placeText } from "../models/memory-places";
  import { scopeKey, type MemoryScope } from "../models/memory-scope";
  import type { MemoryController } from "../state/memory-controller";
  import { INITIAL_MEMORY_VIEW } from "../state/memory-view-controller";

  interface Props {
    memory: MemoryController;
    places: MemoryPlace[];
    /** The person points at the row of an entry, or leaves it (null). */
    onpoint: (entryId: string | null) => void;
    /** Goes back to the graph or the list from an entry, or from the form
     * (null); null while it stands beside them. */
    onback: ((entryId: string | null) => void) | null;
  }

  let { memory, places, onpoint, onback }: Props = $props();

  const LATEST_COUNT = 5;
  const NEEDS_LOOK_COUNT = 5;
  const MOST_ROWS = 60;
  const EMPTY_CONTENT = { title: "", text: "", kind: "fact", source: null };

  let snapshot = $state.raw(INITIAL_MEMORY_VIEW);
  $effect(() => memory.view.subscribe((next) => (snapshot = next)));
  const view = $derived(memory.view);

  const look = $derived(snapshot.look);
  const waiting = $derived(snapshot.entries.filter(isWaiting));
  const newest = $derived(
    snapshot.entries
      .filter((entry) => !isWaiting(entry))
      .sort((first, second) => second.changed_at - first.changed_at)
      .slice(0, LATEST_COUNT),
  );
  const needsLook = $derived(
    snapshot.entries.filter((entry) => entry.marks.includes("needs_look")),
  );
  const placeNames = $derived(
    new Map(places.map((place) => [scopeKey(place.scope), placeText(place)])),
  );
  const nameOfPlace = (scope: MemoryScope) =>
    placeNames.get(scopeKey(scope)) ?? null;
  const titleOf = (entryId: string) =>
    snapshot.entries.find((entry) => entry.entry_id === entryId)?.title ?? null;
  const openPlace = $derived.by(() => {
    const opened = snapshot.entries.find(
      (entry) => entry.entry_id === snapshot.open?.entryId,
    );
    return opened === undefined
      ? "Entry"
      : (nameOfPlace(opened.scope) ?? "Entry");
  });

  const addTarget = $derived(
    places.find((place) => scopeKey(place.scope) === snapshot.addedTo) ??
      places.find(
        (place) =>
          look.scope !== null && scopeKey(place.scope) === scopeKey(look.scope),
      ) ??
      places[0],
  );

  let announcement = $state<string | null>(null);
  let announcementCount = $state(0);
  function showResult(text: string): void {
    view.showResult(text);
    announcement = text;
    announcementCount += 1;
  }

  let entryPage = $state<ReturnType<typeof MemoryEntryPage>>();
  // The heading of an entry takes the focus when the entry opens (0119 UX).
  const openedId = $derived(
    snapshot.open?.phase === "ready" ? snapshot.open.entryId : null,
  );
  $effect(() => {
    if (openedId !== null) void tick().then(() => entryPage?.focusHeading());
  });

  function open(entryId: string): void {
    // The row goes, and with it the event that says that the pointer left it.
    onpoint(null);
    void view.openEntry(entryId);
  }
  function close(): void {
    const entryId = snapshot.open?.entryId ?? null;
    view.leaveForm(() => {
      view.closeEntry();
      onback?.(entryId);
    });
  }
</script>

{#snippet rows(entries: GraphEntry[])}
  <ul class="-mx-2 flex flex-col">
    {#each entries.slice(0, MOST_ROWS) as entry (entry.entry_id)}
      <GraphEntryRow
        {entry}
        place={nameOfPlace(entry.scope)}
        isOpen={false}
        onopen={open}
        {onpoint}
      />
    {/each}
  </ul>
  {#if entries.length > MOST_ROWS}
    <p class="text-mut">
      and {entries.length - MOST_ROWS} more in the list
    </p>
  {/if}
{/snippet}

{#snippet group(heading: string, entries: GraphEntry[], emptyText: string)}
  <section
    class="flex flex-col gap-1 border-hair not-first:border-t not-first:pt-3"
  >
    <h2 class="font-semibold text-fg">{heading}</h2>
    {#if entries.length === 0}
      <p class="text-mut">{emptyText}</p>
    {:else}
      {@render rows(entries)}
    {/if}
  </section>
{/snippet}

{#snippet top(text: string, close: () => void, label: string)}
  <div class="flex items-center gap-2">
    <p class="min-w-0 flex-1 [overflow-wrap:anywhere] text-mut">{text}</p>
    <Button variant="secondary" size="compact" onclick={close}>{label}</Button>
  </div>
{/snippet}

<div class="flex flex-col gap-3 p-3 text-ui text-fg">
  {#if snapshot.isAdding && addTarget !== undefined}
    <SelectField
      label="Memory"
      value={scopeKey(addTarget.scope)}
      options={places.map((place) => ({
        value: scopeKey(place.scope),
        label: placeText(place),
      }))}
      onchange={view.addTo}
    />
    <MemoryForm
      heading="Add an entry"
      initial={{ ...EMPTY_CONTENT, kind: "fact" }}
      current={null}
      saveLabel="Add entry"
      save={(content) => view.add(addTarget.scope, content)}
      typed={view.typedText()?.content}
      ontyped={(content) =>
        view.keepTyped(content === null ? null : { content, edit: null })}
      onsaved={() => {
        view.endAdding("The entry was added.");
        showResult("The entry was added.");
        onback?.(null);
      }}
      oncancel={() => {
        view.endAdding(null);
        onback?.(null);
      }}
    />
  {:else if snapshot.open !== null}
    {@render top(openPlace, close, onback === null ? "Close" : "Back")}
    {#if snapshot.resultText !== null}
      <p class="text-mut">{snapshot.resultText}</p>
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
          onclick={() => void view.reloadEntry()}
        >
          Try again
        </Button>
      </div>
    {:else if snapshot.open.phase === "loading"}
      <p role="status" class="text-mut">Loading the entry</p>
    {:else if snapshot.open.entry !== null}
      {#key snapshot.open.entryId}
        <MemoryEntryPage
          bind:this={entryPage}
          entry={snapshot.open.entry}
          isGone={snapshot.open.phase === "gone"}
          tab={view}
          {titleOf}
          onresult={showResult}
          ondeleted={() => {
            showResult("The entry was deleted.");
            close();
          }}
          onopenentry={open}
          {nameOfPlace}
          typed={view.typedText()}
          ontyped={view.keepTyped}
        />
      {/key}
    {/if}
  {:else}
    {#if snapshot.resultText !== null}
      <p class="text-mut">{snapshot.resultText}</p>
    {/if}
    {#if look.scope !== null}
      {@render top(
        nameOfPlace(look.scope) ?? "Memory",
        () => void view.look({ scope: null }),
        "All memories",
      )}
      {#if snapshot.chosenShape !== "list"}
        <div>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => view.showAs("list")}
          >
            Show its list, checks, and actions
          </Button>
        </div>
      {/if}
    {/if}
    {#if isLooking(look) || look.scope !== null}
      {@render group(
        `Found ${snapshot.matches.length}`,
        snapshot.matches,
        "No entry matches",
      )}
    {:else}
      {@render group(
        `Waiting for you ${waiting.length}`,
        waiting,
        "Nothing waits.",
      )}
      {@render group("Latest", newest, "No entries yet.")}
      {#if needsLook.length > 0}
        {@render group(
          `Needs a look ${needsLook.length}`,
          needsLook.slice(0, NEEDS_LOOK_COUNT),
          "",
        )}
      {/if}
    {/if}
  {/if}
</div>

<Announcer {announcement} count={announcementCount} />
