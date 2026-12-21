<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SwitchField from "$shared/ui/switch-field.svelte";
  import { agentKeepAwakeText, type Agent } from "../models/agent";
  import type { FailureText } from "../state/office-controller";
  import { createCountdownClock } from "../state/countdown-clock.svelte";

  interface Props {
    agent: Agent;
    /** Saves the choice; the answer is the failure text, or null when it was saved. */
    onsave: (on: boolean) => Promise<FailureText>;
  }

  let { agent, onsave }: Props = $props();

  const HELP_ID = "keep-awake-help";
  const ERROR_ID = "keep-awake-error";
  const HELP_TEXT =
    "The office starts this CEO when the server starts and when its CLI ends by itself. Your Stop and every hold still win.";
  const OFF_TEXT = "Off";
  const ON_TEXT = "On";

  const savedChoice = $derived(agent.keep_awake === true);
  // A change from the office, or a refused save, shows as the saved choice.
  let isOn = $derived(savedChoice);
  let failure = $state<FailureText>(null);
  const countdown = createCountdownClock(
    () => agent.keep_awake_state?.state === "retry_wait",
  );
  const stateText = $derived(
    isOn ? (agentKeepAwakeText(agent, countdown.now) ?? ON_TEXT) : OFF_TEXT,
  );

  async function choose(on: boolean): Promise<void> {
    isOn = on;
    failure = await onsave(on);
    if (failure !== null) isOn = savedChoice;
  }
</script>

<section class="flex flex-col gap-1">
  <SwitchField
    label="Keep this CEO awake"
    describedby={failure === null ? HELP_ID : `${HELP_ID} ${ERROR_ID}`}
    bind:checked={() => isOn, (on) => void choose(on)}
  />
  <p class="text-ui text-fg">{stateText}</p>
  <p id={HELP_ID} class="text-ui text-mut">{HELP_TEXT}</p>
  {#if failure !== null}
    <FailureMessage
      id={ERROR_ID}
      lead="The keep-awake switch was not saved."
      message={failure}
    />
  {/if}
</section>
