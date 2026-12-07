<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { StatusHint } from "./status-hints";

  interface Props {
    machineName: string;
    serverText: string;
    /** The sweep's text while it runs, or null. */
    sweepText: string | null;
    agentCount: number;
    needsYouCount: number;
    isOfficeHeld: boolean;
    /** The shortcuts that exist, with their current keys. */
    hints: StatusHint[];
  }

  let {
    machineName,
    serverText,
    sweepText,
    agentCount,
    needsYouCount,
    isOfficeHeld,
    hints,
  }: Props = $props();
</script>

<footer
  data-region="status"
  tabindex="-1"
  class="flex flex-wrap items-center gap-x-6 gap-y-1 border-t border-hair bg-s1 px-4 py-2 text-sm text-mut"
>
  <span>{machineName}</span>
  <span class="flex items-center gap-1.5">
    <span aria-hidden="true" class="h-2 w-2 rounded-full bg-ok"></span>
    {serverText}
  </span>
  {#if sweepText !== null}
    <span class="text-acc">{sweepText}</span>
  {/if}
  <span>{agentCount} {agentCount === 1 ? "agent" : "agents"}</span>
  <span class={needsYouCount > 0 ? "text-acc" : undefined}
    >Needs you: {needsYouCount}</span
  >
  <span>Office hold: {isOfficeHeld ? "on" : "off"}</span>
  {#each hints as hint, index (hint.action)}
    <span class={index === 0 ? "ml-auto" : undefined}>
      <kbd
        class="rounded border border-line px-1 font-mono text-xs font-medium text-fg"
        >{hint.keys}</kbd
      >
      {hint.action}
    </span>
  {/each}
</footer>
