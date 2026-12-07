<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import AgentSchedulesSection from "../components/agent-schedules-section.svelte";
  import LimitsSection from "../components/limits-section.svelte";
  import OfficeHoldBar from "../components/office-hold-bar.svelte";
  import {
    INITIAL_HOLD,
    type FailureText,
    type HoldController,
    type HoldSnapshot,
  } from "../state/hold-controller";

  interface Props {
    controller: HoldController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "safety-heading";

  let snapshot = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => controller.subscribe((next) => (snapshot = next)));
  let failure = $state<FailureText>(null);

  async function toggleOfficeHold(): Promise<void> {
    const refusal = await controller.toggleOffice();
    // Undefined: the controller ignored the press, the request in flight
    // still owns the failure text.
    if (refusal !== undefined) failure = refusal;
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <h2
    id={HEADING_ID}
    tabindex="-1"
    class="flex min-h-10 items-center text-ui font-bold text-fg"
  >
    Safety
  </h2>
  <OfficeHoldBar
    {controller}
    isOfficeHeld={snapshot.state.office !== null}
    {failure}
    isPending={snapshot.isOfficeRequestPending}
    ontoggle={() => void toggleOfficeHold()}
  />
  <AgentSchedulesSection {controller} />
  <LimitsSection {controller} />
</section>
