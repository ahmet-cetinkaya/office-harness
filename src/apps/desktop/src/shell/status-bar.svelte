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
  class="flex min-h-6 flex-wrap items-center gap-x-3.5 border-t border-hair bg-bg px-3 text-xs text-mut"
>
  <span>{machineName}</span>
  <span class="flex items-center gap-1.5">
    <span aria-hidden="true" class="h-[7px] w-[7px] rounded-full bg-ok"></span>
    {serverText}
  </span>
  {#if sweepText !== null}
    <span class="text-acc">{sweepText}</span>
  {/if}
  <span>{agentCount} {agentCount === 1 ? "agent" : "agents"}</span>
  <span class={needsYouCount > 0 ? "font-semibold text-acc" : undefined}
    >Needs you: {needsYouCount}</span
  >
  <span>Office hold: {isOfficeHeld ? "on" : "off"}</span>
  {#each hints as hint, index (hint.action)}
    <span class={index === 0 ? "ml-auto" : undefined}>
      <kbd
        class="rounded-[3px] border border-line px-1 font-mono text-xs text-mut"
        >{hint.keys}</kbd
      >
      {hint.action}
    </span>
  {/each}
</footer>
