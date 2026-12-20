<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import AgentDefinitionsSection from "./agent-definitions-section.svelte";
  import AgentStructureSection from "./agent-structure-section.svelte";
  import AgentSchedulesSection from "./agent-schedules-section.svelte";
  import LimitsSection from "./limits-section.svelte";
  import OfficeHoldBar from "./office-hold-bar.svelte";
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

<!-- The Safety group of Settings, which names it (0049). -->
<OfficeHoldBar
  {controller}
  isOfficeHeld={snapshot.state.office !== null}
  {failure}
  isPending={snapshot.isOfficeRequestPending}
  ontoggle={() => void toggleOfficeHold()}
/>
<AgentSchedulesSection {controller} />
<AgentDefinitionsSection {controller} />
<AgentStructureSection {controller} />
<LimitsSection {controller} />
