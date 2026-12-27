<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { MemoryScope } from "../models/memory-scope";
  import type { MemoryController } from "../state/memory-controller";
  import { INITIAL_MEMORY_LIST } from "../state/memory-list-controller";

  interface Props {
    memory: MemoryController;
    /** The scope of the page; another scope gets another tab. */
    scope: MemoryScope;
  }

  let { memory, scope }: Props = $props();

  const EMPTY_TEXT = "No entries yet. Agents add what they learn.";

  const list = untrack(() => memory.openList(scope));
  let snapshot = $state.raw(INITIAL_MEMORY_LIST);
  onMount(() => {
    const stop = list.subscribe((next) => (snapshot = next));
    void list.load();
    return () => {
      stop();
      list.close();
    };
  });
</script>

<div class="flex flex-col gap-3 p-3 text-ui">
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
        onclick={() => void list.load()}
      >
        Try again
      </Button>
    </div>
  {:else if snapshot.items.length === 0}
    <p class="text-mut">{EMPTY_TEXT}</p>
  {:else}
    <ul class="flex flex-col gap-1">
      {#each snapshot.items as item (item.item_id)}
        <li>{item.title}</li>
      {/each}
    </ul>
  {/if}
</div>
