<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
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
    onhold: () => void;
    onrelease: () => void;
    /** True when the caller asks its own stop question (the agent has
     * descendants), so Stop calls `onstop` without this confirmation. */
    asksStopElsewhere?: boolean;
    onstop: () => void;
    /** Opens the files of this agent in its workspace tab (0091/FR-001). */
    onopenfiles: () => void;
  }

  let {
    agent,
    isStopping,
    isBusy,
    isOnHold,
    holdFailure,
    onhold,
    onrelease,
    asksStopElsewhere = false,
    onstop,
    onopenfiles,
  }: Props = $props();

  const WAITING_STATUS = "waiting_for_input";

  let isConfirmingStop = $state(false);
  const isRunning = $derived(isActive(agent.status));
  const stopText = $derived(
    confirmationText({ kind: agent.temp ? "end_temp" : "stop" }, agent.name),
  );

  function pressStop(): void {
    if (asksStopElsewhere) onstop();
    else isConfirmingStop = true;
  }

  function confirmStop(): void {
    isConfirmingStop = false;
    onstop();
  }
</script>

<!-- One 40px row keeps the terminal below as tall as it can be; a name too
     long for it is cut with an ellipsis and the full name stays in the title
     (0031/FR-005 and its edge case). -->
<header class="flex flex-col border-b border-hair">
  <div class="flex min-h-10 items-center gap-2 px-3">
    <span class="block w-[18px] shrink-0">
      <Character command={agent.command} status={agent.status} />
    </span>
    <h2
      id="agent-heading"
      tabindex="-1"
      class="min-w-0 truncate font-mono text-xs font-bold text-fg"
      title={agent.name}
    >
      {agent.name}
    </h2>
    <!-- A live region, so a screen reader hears "Stopping" at once. -->
    <p
      class={[
        "flex shrink-0 items-center gap-1.5 rounded-full bg-s2 px-2 py-px text-xs",
        agent.status === WAITING_STATUS ? "text-acc" : "text-fg",
      ]}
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
    <div class="ml-auto flex shrink-0 gap-2">
      {#if isRunning}
        <Button
          size="compact"
          variant="secondary"
          disabled={isBusy || isStopping}
          onclick={pressStop}
        >
          Stop<span class="sr-only"> agent</span>
        </Button>
      {/if}
      <Button
        size="compact"
        variant="secondary"
        onclick={isOnHold ? onrelease : onhold}
      >
        {isOnHold ? "Release" : "Hold"}<span class="sr-only"> agent</span>
      </Button>
      <Button size="compact" variant="secondary" onclick={onopenfiles}>
        Files<span class="sr-only"> of this agent</span>
      </Button>
    </div>
  </div>
  {#if holdFailure !== null}
    <div class="px-3 pb-2">
      <FailureMessage lead="The hold did not change." message={holdFailure} />
    </div>
  {/if}
</header>

{#if isConfirmingStop}
  <ConfirmDialog
    text={stopText}
    onconfirm={confirmStop}
    oncancel={() => (isConfirmingStop = false)}
  />
{/if}
