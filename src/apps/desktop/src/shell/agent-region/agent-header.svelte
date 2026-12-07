<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { GLYPH_SIZE, statusGlyphPath } from "$shared/ui/status-glyph";
  import {
    confirmationText,
    ConfirmDialog,
    isActive,
    shownStatusText,
    type Agent,
  } from "../../modules/agent";
  import { AGENT_ON_HOLD_TEXT } from "../../modules/hold";
  import Character from "../assets/characters/character.svelte";

  interface Props {
    agent: Agent;
    /** True while the stop request of this agent is open. */
    isStopping: boolean;
    isBusy: boolean;
    isOnHold: boolean;
    /** The server's refusal of the last hold or release, or null. */
    holdFailure: string | null;
    /** One muted line under the name: program, project, and role. */
    subline: string;
    onhold: () => void;
    onrelease: () => void;
    onstop: () => void;
  }

  let {
    agent,
    isStopping,
    isBusy,
    isOnHold,
    holdFailure,
    subline,
    onhold,
    onrelease,
    onstop,
  }: Props = $props();

  // Smaller than the 44px default of the shared button: the header shares its
  // row with the name, and 2rem stays above the 24px minimum target.
  const COMPACT_BUTTON =
    "min-h-8 rounded-md border border-line bg-card px-3 text-xs font-medium text-fg hover:bg-s2 disabled:opacity-60";

  let isConfirmingStop = $state(false);
  const isRunning = $derived(isActive(agent.status));
  const stopText = $derived(
    confirmationText({ kind: agent.temp ? "end_temp" : "stop" }, agent.name),
  );

  function confirmStop(): void {
    isConfirmingStop = false;
    onstop();
  }
</script>

<!-- One row keeps the terminal below as tall as it can be; it wraps when the
     region is narrow. -->
<header class="flex flex-col gap-2">
  <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
    <span class="block w-10 shrink-0">
      <Character command={agent.command} status={agent.status} />
    </span>
    <div class="flex min-w-0 flex-1 flex-col">
      <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
        <h2
          id="agent-heading"
          tabindex="-1"
          class="min-w-0 font-mono text-base font-bold break-words text-fg"
        >
          {agent.name}
        </h2>
        <!-- A live region, so a screen reader hears "Stopping" at once. -->
        <p
          class="flex items-center gap-1.5 rounded-full border border-line bg-s1 px-2.5 py-0.5 text-xs text-fg"
        >
          <svg
            width={GLYPH_SIZE}
            height={GLYPH_SIZE}
            viewBox="0 0 {GLYPH_SIZE} {GLYPH_SIZE}"
            fill="currentColor"
            fill-rule="evenodd"
            aria-hidden="true"
          >
            <path d={statusGlyphPath(agent.status)} />
          </svg>
          <span role="status">{shownStatusText(agent, isStopping)}</span>
          {#if isOnHold}
            <span class="text-mut">{AGENT_ON_HOLD_TEXT}</span>
          {/if}
        </p>
      </div>
      <p class="min-w-0 truncate text-xs text-mut">{subline}</p>
    </div>
    <div class="flex flex-wrap gap-2">
      {#if isRunning}
        <button
          type="button"
          class={COMPACT_BUTTON}
          disabled={isBusy || isStopping}
          onclick={() => (isConfirmingStop = true)}
        >
          Stop agent
        </button>
      {/if}
      <button
        type="button"
        class={COMPACT_BUTTON}
        onclick={isOnHold ? onrelease : onhold}
      >
        {isOnHold ? "Release agent" : "Hold agent"}
      </button>
    </div>
  </div>
  {#if holdFailure !== null}
    <FailureMessage lead="The hold did not change." message={holdFailure} />
  {/if}
</header>

{#if isConfirmingStop}
  <ConfirmDialog
    text={stopText}
    onconfirm={confirmStop}
    oncancel={() => (isConfirmingStop = false)}
  />
{/if}
