<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { holdsText } from "../models/office-preview";
  import {
    countsText,
    linkText,
    listText,
    scheduleOffText,
    type ImportResult,
  } from "../models/office-result";

  interface Props {
    /** The result of a completed import, or null when the file was refused. */
    result: ImportResult | null;
    /** Why the file was refused, when `result` is null. */
    reason: string;
    onclose: () => void;
  }

  let { result, reason, onclose }: Props = $props();

  let summary = $state<HTMLElement | null>(null);
  const links = $derived(
    result === null
      ? []
      : [
          ...result.links_not_carried.cards,
          ...result.links_not_carried.task_sessions,
          ...result.links_not_carried.schedules,
        ],
  );
</script>

<Dialog
  title={result === null ? "Import refused" : "Office imported"}
  {onclose}
  initialFocus={summary}
>
  {#if result === null}
    <FailureMessage
      lead="The file was not imported."
      message={reason}
      isAnnounced={false}
    />
  {:else}
    <p bind:this={summary} tabindex="-1" class="text-fg">
      The office came in: {countsText(result.counts)}. No secret and no grant
      came, and the texts hold {result.placeholders_nameless} nameless secret
      {result.placeholders_nameless === 1 ? "placeholder" : "placeholders"}.
    </p>
    <!-- Focusable, so the keyboard can scroll the list on WebKitGTK. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <ul
      aria-label="What is left to do"
      tabindex="0"
      class="flex max-h-[50dvh] flex-col gap-4 overflow-y-auto text-ui text-fg"
    >
      <li class="flex flex-col gap-1">
        <h3 class="font-semibold">Left to do</h3>
        <ul class="list-disc pl-5">
          {#each result.left_to_do as step (step)}
            <li>{step}</li>
          {/each}
        </ul>
      </li>
      {#if result.pinned_memory_titles.length > 0}
        <li class="flex flex-col gap-1">
          <h3 class="font-semibold">Pinned memory entries</h3>
          <p>Agents get these titles in their briefing.</p>
          <ul class="list-disc pl-5">
            {#each result.pinned_memory_titles as title, index (index)}
              <li class="break-all">{title}</li>
            {/each}
          </ul>
        </li>
      {/if}
      {#if result.environment_variables_without_value.length > 0}
        <li class="flex flex-col gap-1">
          <h3 class="font-semibold">Environment variables without a value</h3>
          <ul class="list-disc pl-5">
            {#each result.environment_variables_without_value as entry, index (index)}
              <li class="break-all">{entry.agent}: {entry.names.join(", ")}</li>
            {/each}
          </ul>
        </li>
      {/if}
      {#if result.schedules_off.length > 0}
        <li class="flex flex-col gap-1">
          <h3 class="font-semibold">Schedules that came in off</h3>
          <ul class="list-disc pl-5">
            {#each result.schedules_off as schedule, index (index)}
              <li class="break-all">
                {schedule.name}: {scheduleOffText(schedule.reason)}
              </li>
            {/each}
          </ul>
        </li>
      {/if}
      {#if links.length > 0}
        <li class="flex flex-col gap-1">
          <h3 class="font-semibold">Links that did not come</h3>
          <ul class="list-disc pl-5">
            {#each links as link, index (index)}
              <li class="break-all">{linkText(link)}</li>
            {/each}
          </ul>
        </li>
      {/if}
      {#if result.card_data_not_carried.length > 0}
        <li class="flex flex-col gap-1">
          <h3 class="font-semibold">Card data that did not come</h3>
          <p>{listText(result.card_data_not_carried)} did not come.</p>
        </li>
      {/if}
      {#if result.agents_held.length > 0}
        <li class="flex flex-col gap-1">
          <h3 class="font-semibold">Agents that came in held</h3>
          <ul class="list-disc pl-5">
            {#each result.agents_held as held, index (index)}
              <li class="break-all">{held.agent}: {holdsText(held.holds)}</li>
            {/each}
          </ul>
        </li>
      {/if}
    </ul>
  {/if}
  <DialogFooter>
    <Button onclick={onclose}>Close</Button>
  </DialogFooter>
</Dialog>
