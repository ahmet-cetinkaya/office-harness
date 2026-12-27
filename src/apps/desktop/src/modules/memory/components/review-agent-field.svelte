<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Picks an agent that can review the memory (0101/FR-009). -->
<script lang="ts">
  import { onMount } from "svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import type { ReviewAgent } from "../models/memory-checks";
  import type { MemoryTabController } from "../state/memory-tab-controller";

  interface Props {
    tab: MemoryTabController;
    /** The id of the picked agent, or empty. */
    agentId: string;
    /** The name of an agent that was picked before, shown when it cannot
     * review now. */
    earlierName?: string;
    errorId?: string;
  }

  let {
    tab,
    agentId = $bindable(),
    earlierName = "",
    errorId,
  }: Props = $props();

  let agents = $state.raw<ReviewAgent[] | null>(null);
  let failure = $state<string | null>(null);

  onMount(async () => {
    const answer = await tab.reviewAgents();
    if (answer.kind === "failed") failure = answer.message;
    else agents = answer.agents;
  });
</script>

{#if earlierName !== "" && !agents?.length}
  <p class="text-ui">Agent: {earlierName}</p>
{/if}
{#if failure !== null}
  <FailureMessage lead="The agents could not be read." message={failure} />
{:else if agents === null}
  <p role="status" class="text-ui text-mut">Reading the agents</p>
{:else if agents.length === 0}
  <p role="status" class="text-ui">
    No running or asleep agent can read this memory.
  </p>
{:else}
  <SelectField
    label="Agent"
    options={agents.map((agent) => ({
      value: agent.agent_id,
      label: `${agent.name} (${agent.status})`,
    }))}
    unlistedText={earlierName}
    {errorId}
    bind:value={agentId}
  />
{/if}
