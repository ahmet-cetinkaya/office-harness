<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { keepFocusFrom } from "$shared/ui/lost-focus";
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

  // Each new Needs you list brings a new array, and nothing else does.
  let confirmations = $state.raw(
    untrack(() => store.needsYou.snapshot.confirmations),
  );
  $effect(() =>
    store.needsYou.subscribe((next) => (confirmations = next.confirmations)),
  );

  // The change starts to wait when the person accepts the agent's request in
  // any window; the server sends the list again after it kept the change. It
  // applies when the agent stops.
  $effect(() => {
    void agent.status;
    void confirmations;
    void loadPendingChange(agent.id);
  });

  let definition = $state<HTMLElement | null>(null);
  // "Cancel change" goes with the change that it cancels.
  $effect.pre(() => {
    void pendingChange;
    void keepFocusFrom(definition, () =>
      definition?.querySelector<HTMLElement>("#definition-heading"),
    );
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

<section bind:this={definition} class="flex flex-col gap-2">
  <DefinitionEditor
    {agent}
    additions={details?.additions}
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
