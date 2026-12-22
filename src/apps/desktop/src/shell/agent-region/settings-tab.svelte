<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    AdditionsEditor,
    DefinitionEditor,
    isActive,
    KeepAwakeSwitch,
    NO_PENDING_CHANGE,
    PendingChangeNotice,
    PersonaEditor,
    SystemPromptSection,
    type Agent,
    type PendingChange,
  } from "../../modules/agent";
  import type { PanelStore } from "../../modules/panel";

  interface Props {
    store: PanelStore;
    agent: Agent;
    /** True while the fields differ from the saved values. */
    isDirty: boolean;
    /** True for the CEO, the only agent with the keep-awake switch (0088). */
    hasKeepAwakeSwitch: boolean;
    /** The role in words, for example "team lead"; it picks the default system prompt. */
    role: string;
  }

  let {
    store,
    agent,
    isDirty = $bindable(),
    hasKeepAwakeSwitch,
    role,
  }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  const details = $derived(office.details);
  let isDefinitionDirty = $state(false);
  let isAdditionsDirty = $state(false);
  let isPersonaDirty = $state(false);
  let isSystemPromptDirty = $state(false);

  let pendingChange = $state<PendingChange>(NO_PENDING_CHANGE);

  async function loadPendingChange(agentId: string): Promise<void> {
    const read = await controller.readPendingChange(agentId);
    if (agentId === agent.id) pendingChange = read ?? NO_PENDING_CHANGE;
  }

  // The change applies when the agent stops, so a new status reads it again.
  $effect(() => {
    void agent.status;
    void loadPendingChange(agent.id);
  });

  async function cancelPendingChange() {
    const failure = await controller.cancelPendingChange(agent.id);
    await loadPendingChange(agent.id);
    return failure;
  }

  $effect(() => {
    isDirty =
      isDefinitionDirty ||
      isAdditionsDirty ||
      isPersonaDirty ||
      isSystemPromptDirty;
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
  <PendingChangeNotice change={pendingChange} oncancel={cancelPendingChange} />
</section>

{#if hasKeepAwakeSwitch}
  <KeepAwakeSwitch
    {agent}
    onsave={(on) => controller.setKeepAwake(agent.id, on)}
  />
{/if}
<PersonaEditor
  persona={agent.persona ?? null}
  isBusy={office.isBusy}
  onsave={(persona) => controller.savePersona(agent.id, persona)}
  bind:isDirty={isPersonaDirty}
/>
<SystemPromptSection
  agentName={agent.name}
  {role}
  prompt={details?.systemPrompt ?? null}
  onload={() => controller.loadSystemPrompt(agent.id)}
  onsave={(text) => controller.saveSystemPrompt(agent.id, text)}
  onrestore={() => controller.restoreSystemPrompt(agent.id)}
  onsetexpertmode={(isOn) => controller.setExpertMode(agent.id, isOn)}
  bind:isDirty={isSystemPromptDirty}
/>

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
