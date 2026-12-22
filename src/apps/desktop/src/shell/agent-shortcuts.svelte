<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { pressedAppShortcut } from "../core/shortcuts";
  import type { FailureText } from "../modules/hold";
  import { AgentSwitcherDialog, type PanelStore } from "../modules/panel";
  import type { AgentActions } from "./agent-actions";

  interface Props {
    store: PanelStore;
    actions: AgentActions;
  }

  let { store, actions }: Props = $props();

  const office = $derived(store.office.snapshot);
  let isSwitchingAgent = $state(false);
  let officeHoldFailure = $state<FailureText>(null);

  async function toggleOfficeHold(): Promise<void> {
    const failure = await store.hold.toggleOffice();
    // Undefined: the controller ignored the press, the request in flight
    // still owns the failure text.
    if (failure !== undefined) officeHoldFailure = failure;
  }

  /**
   * The one app-level key handler (D8). The terminal's custom key handler
   * lets exactly the table's combinations out of xterm, and every focus in
   * the app dispatches its keydowns here. A dialog that is not the switcher
   * holds the user's attention, so its keys stay its own; a held key
   * repeats, so only the first press of a burst acts.
   */
  function handleAppKeys(event: KeyboardEvent): void {
    if (event.repeat) return;
    if (isSwitchingAgent) return;
    if (document.querySelector("dialog[open]") !== null) return;
    const pressed = pressedAppShortcut(event);
    if (pressed === null) return;
    if (pressed.kind === "office_hold") {
      event.preventDefault();
      void toggleOfficeHold();
      return;
    }
    if (pressed.kind === "switcher") {
      isSwitchingAgent = true;
      return;
    }
    if (pressed.kind === "jump") {
      event.preventDefault();
      actions.openNextThatNeedsYou();
    }
  }

  $effect(() => {
    window.addEventListener("keydown", handleAppKeys);
    return () => window.removeEventListener("keydown", handleAppKeys);
  });

  async function chooseFromSwitcher(agentId: string): Promise<void> {
    isSwitchingAgent = false;
    // The switcher gives the focus back first, so that a question about
    // unsaved settings returns it there and not to the closed switcher.
    await tick();
    actions.open(agentId);
  }
</script>

{#if officeHoldFailure !== null}
  <FailureMessage lead="The hold did not change." message={officeHoldFailure} />
{/if}
{#if isSwitchingAgent}
  <AgentSwitcherDialog
    agents={office.agents}
    projects={office.projects}
    stoppingAgentIds={office.stoppingAgentIds}
    onchoose={chooseFromSwitcher}
    onclose={() => (isSwitchingAgent = false)}
  />
{/if}
