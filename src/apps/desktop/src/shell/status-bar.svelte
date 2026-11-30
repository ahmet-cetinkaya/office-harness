<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    machineName: string;
    serverText: string;
    /** The sweep's text while it runs, or null. */
    sweepText: string | null;
    agentCount: number;
    needsYouCount: number;
    isOfficeHeld: boolean;
  }

  let {
    machineName,
    serverText,
    sweepText,
    agentCount,
    needsYouCount,
    isOfficeHeld,
  }: Props = $props();
</script>

<footer
  class="flex flex-wrap items-center gap-x-6 gap-y-1 border-t border-hair bg-s1 px-4 py-2 text-sm text-mut"
>
  <span>{machineName}</span>
  <span>{serverText}</span>
  {#if sweepText !== null}
    <span class="text-acc">{sweepText}</span>
  {/if}
  <span>{agentCount} {agentCount === 1 ? "agent" : "agents"}</span>
  <span>Needs you: {needsYouCount}</span>
  <span>Office hold: {isOfficeHeld ? "on" : "off"}</span>
</footer>
