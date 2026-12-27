<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Starts one review of the memory by an agent (0101/FR-009). -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { MemoryTabController } from "../state/memory-tab-controller";
  import ReviewAgentField from "./review-agent-field.svelte";

  interface Props {
    tab: MemoryTabController;
    onstarted: () => void;
    oncancel: () => void;
  }

  let { tab, onstarted, oncancel }: Props = $props();

  let agentId = $state("");
  let failure = $state<string | null>(null);
  let isStarting = $state(false);

  async function start(): Promise<void> {
    isStarting = true;
    const result = await tab.startReview(agentId);
    isStarting = false;
    if (result.kind === "done") onstarted();
    else failure = result.message;
  }
</script>

<Dialog title="Review with an agent" onclose={oncancel}>
  <p class="text-ui text-fg">
    The agent looks through the entries and proposes changes. Each one waits for
    you, and nothing changes before you approve it. The review uses the plan of
    the agent.
  </p>
  <ReviewAgentField {tab} bind:agentId />
  {#if failure !== null}
    <FailureMessage lead="The review did not start." message={failure} />
  {/if}
  <DialogFooter>
    <Button
      disabled={agentId === "" || isStarting}
      onclick={() => void start()}
    >
      Start
    </Button>
    <Button variant="secondary" onclick={oncancel}>Cancel</Button>
  </DialogFooter>
</Dialog>
