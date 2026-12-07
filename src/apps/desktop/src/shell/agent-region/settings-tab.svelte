<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { AdditionsEditor, isActive, type Agent } from "../../modules/agent";
  import { projectNameOf, type PanelStore } from "../../modules/panel";

  interface Props {
    store: PanelStore;
    agent: Agent;
    /** True while the fields differ from the saved values. */
    isDirty: boolean;
  }

  const NO_PROJECT_TEXT = "none";
  const NO_WORKTREE_TEXT = "no";
  const PROJECT_FOLDER_TEXT = "the project folder";

  let { store, agent, isDirty = $bindable() }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  const details = $derived(office.details);
  const definition = $derived([
    { label: "Name", text: agent.name },
    { label: "Command", text: agent.command },
    {
      label: "Working folder",
      text: agent.working_folder ?? PROJECT_FOLDER_TEXT,
    },
    {
      label: "Project",
      text: projectNameOf(agent, office.projects) ?? NO_PROJECT_TEXT,
    },
    {
      label: "Own worktree",
      text: agent.worktree ? agent.worktree.branch : NO_WORKTREE_TEXT,
    },
  ]);
</script>

<section aria-labelledby="definition-heading" class="flex flex-col gap-2">
  <h3 id="definition-heading" class="text-[13px] font-semibold text-fg">
    Agent definition
  </h3>
  <dl class="text-ui text-fg">
    {#each definition as item (item.label)}
      <div class="flex flex-col gap-0.5 border-b border-hair py-1.5">
        <dt class="font-semibold">{item.label}</dt>
        <dd class="font-mono text-xs break-all">{item.text}</dd>
      </div>
    {/each}
  </dl>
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
    bind:isDirty
  />
{/if}
