<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    confirmationText,
    ConfirmDialog,
    isActive,
    shownStatusText,
    type Agent,
  } from "../../modules/agent";
  import { AGENT_ON_HOLD_TEXT } from "../../modules/hold";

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
    onstop: () => void;
  }

  let {
    agent,
    isStopping,
    isBusy,
    isOnHold,
    holdFailure,
    onhold,
    onrelease,
    onstop,
  }: Props = $props();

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

<header class="flex flex-col gap-2">
  <h2
    id="agent-heading"
    tabindex="-1"
    class="text-xl font-semibold break-words text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
  >
    {agent.name}
  </h2>
  <p class="flex flex-wrap gap-x-2 text-sm text-fg">
    <!-- A live region, so a screen reader hears "Stopping" at once. -->
    <span role="status">{shownStatusText(agent, isStopping)}</span>
    {#if isOnHold}
      <span class="text-mut">{AGENT_ON_HOLD_TEXT}</span>
    {/if}
  </p>
  <div class="flex flex-wrap gap-3">
    {#if isRunning}
      <Button
        disabled={isBusy || isStopping}
        onclick={() => (isConfirmingStop = true)}
      >
        Stop agent
      </Button>
    {/if}
    <Button variant="secondary" onclick={isOnHold ? onrelease : onhold}>
      {isOnHold ? "Release agent" : "Hold agent"}
    </Button>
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
