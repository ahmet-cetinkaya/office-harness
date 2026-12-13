<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    AdditionsEditor,
    DefinitionEditor,
    isActive,
    type Agent,
  } from "../../modules/agent";
  import { CompactionRuleFields } from "../../modules/compaction";
  import type { PanelStore } from "../../modules/panel";

  interface Props {
    store: PanelStore;
    agent: Agent;
    /** True while the fields differ from the saved values. */
    isDirty: boolean;
  }

  let { store, agent, isDirty = $bindable() }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  const details = $derived(office.details);
  let isDefinitionDirty = $state(false);
  let isAdditionsDirty = $state(false);
  let isCompactionRuleDirty = $state(false);

  $effect(() => {
    isDirty = isDefinitionDirty || isAdditionsDirty || isCompactionRuleDirty;
  });
</script>

<section class="flex flex-col gap-2">
  <DefinitionEditor
    {agent}
    projects={office.projects}
    isBusy={office.isBusy}
    onsave={(changes) => controller.saveDefinition(agent.id, changes)}
    bind:isDirty={isDefinitionDirty}
  />
</section>

<section class="flex flex-col gap-2">
  <CompactionRuleFields
    client={store.client}
    agentId={agent.id}
    bind:isDirty={isCompactionRuleDirty}
  />
</section>

{#if details === null || details.phase === "loading"}
  <p role="status" class="text-ui text-mut">Loading the agent's settings.</p>
{:else if details.phase === "failed"}
  <FailureMessage
    lead="The settings did not load."
    message={details.failure ?? ""}
  />
  <div>
    <Button
      size="compact"
      variant="secondary"
      onclick={controller.retryDetails}
    >
      Try again
    </Button>
  </div>
{:else if details.additions !== null}
  <AdditionsEditor
    additions={details.additions}
    isRunning={isActive(agent.status)}
    isBusy={office.isBusy}
    onsave={(additions) => controller.saveAdditions(agent.id, additions)}
    bind:isDirty={isAdditionsDirty}
  />
{/if}
