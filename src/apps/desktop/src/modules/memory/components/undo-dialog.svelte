<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  Takes back what one agent wrote in this memory since a time. The list shows
  what the undo does before anything changes, and the undo does exactly what
  the list shows (0101/FR-004).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import {
    changeCountText,
    dateFieldText,
    sinceOf,
    undoCount,
    undoGroups,
    type MemoryWriter,
    type UndoPreview,
  } from "../models/memory-undo";
  import type { MemoryTabController } from "../state/memory-tab-controller";

  interface Props {
    tab: MemoryTabController;
    /** The undo is done; the text says what it did. */
    ondone: (text: string) => void;
    oncancel: () => void;
  }

  let { tab, ondone, oncancel }: Props = $props();

  let writers = $state.raw<MemoryWriter[] | null>(null);
  let agentId = $state("");
  let date = $state(dateFieldText(new Date()));
  let time = $state("00:00");
  let preview = $state.raw<UndoPreview | null>(null);
  let failure = $state<string | null>(null);
  let isChanged = $state(false);
  let isUndoing = $state(false);
  // Previews overlap while the person types; only the newest one shows.
  let newestRead = 0;

  const since = $derived(sinceOf(date, time));
  const count = $derived(preview === null ? 0 : undoCount(preview));
  const nameOf = (id: string) =>
    writers?.find((writer) => writer.agent_id === id)?.name ?? "";
  const statusText = $derived.by(() => {
    if (writers === null) return failure === null ? "Reading who wrote" : "";
    if (writers.length === 0) return "No agent wrote in this memory.";
    if (agentId === "") return "Pick an agent to see what the undo does.";
    if (since === null) return "Type a real date and time.";
    if (failure !== null) return "";
    if (preview === null) return "Reading what the undo does";
    return count === 0
      ? "There is nothing to undo since this time."
      : `This undoes ${changeCountText(count)}.`;
  });

  onMount(async () => {
    const answer = await tab.previewUndo(null);
    if (answer.kind === "failed") failure = answer.message;
    else writers = answer.preview.writers;
  });

  async function showPreview(id: string, moment: number): Promise<void> {
    const readId = ++newestRead;
    const answer = await tab.previewUndo({ agent_id: id, since: moment });
    if (readId !== newestRead) return;
    if (answer.kind === "failed") failure = answer.message;
    else preview = answer.preview;
  }

  $effect(() => {
    newestRead += 1;
    preview = null;
    failure = null;
    isChanged = false;
    if (agentId !== "" && since !== null) void showPreview(agentId, since);
  });

  async function undo(): Promise<void> {
    const planId = preview?.plan_id;
    if (planId == null || since === null) return;
    const done = `${changeCountText(count)} of ${nameOf(agentId)} ${count === 1 ? "was" : "were"} undone.`;
    isUndoing = true;
    const result = await tab.runUndo({ agent_id: agentId, since }, planId);
    isUndoing = false;
    if (result.kind === "done") ondone(done);
    else if (result.kind === "changed") {
      preview = result.preview;
      isChanged = true;
    } else failure = result.message;
  }
</script>

<Dialog title="Undo an agent" onclose={oncancel}>
  {#if writers !== null && writers.length > 0}
    <!-- A new pick while the undo runs would show its answer under another name. -->
    <fieldset class="flex flex-col gap-3" disabled={isUndoing}>
      <SelectField
        label="Agent"
        options={writers.map((writer) => ({
          value: writer.agent_id,
          label: `${writer.name} (${writer.kind})`,
        }))}
        bind:value={agentId}
      />
      <div class="grid grid-cols-[repeat(auto-fit,minmax(12rem,1fr))] gap-3">
        <TextField
          label="Since, date"
          hint="Year, month, day, like 2026-03-15."
          bind:value={date}
        />
        <TextField
          label="Since, time"
          hint="Hours and minutes, like 09:30."
          bind:value={time}
        />
      </div>
    </fieldset>
  {/if}
  <p role="status" class="text-ui text-mut">
    {isChanged
      ? "The memory changed meanwhile, so nothing was undone. This is the new list. "
      : ""}{statusText}
  </p>
  {#if preview !== null}
    {#each undoGroups(preview) as group (group.heading)}
      <section class="flex flex-col gap-1 text-ui">
        <h3 class="font-semibold text-fg">{group.heading}</h3>
        <ul class="list-disc pl-5">
          {#each group.titles as title, index (index)}
            <li class="[overflow-wrap:anywhere]">{title}</li>
          {/each}
        </ul>
      </section>
    {/each}
  {/if}
  {#if failure !== null}
    <FailureMessage lead="Nothing was undone." message={failure} />
  {/if}
  <DialogFooter>
    <Button disabled={count === 0 || isUndoing} onclick={() => void undo()}>
      {count === 0 ? "Undo" : `Undo ${changeCountText(count)}`}
    </Button>
    <Button variant="secondary" onclick={oncancel}>Cancel</Button>
  </DialogFooter>
</Dialog>
