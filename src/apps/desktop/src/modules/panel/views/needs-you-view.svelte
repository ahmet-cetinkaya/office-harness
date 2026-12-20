<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Agent } from "../../agent";
  import {
    INITIAL_NEEDS_YOU,
    NeedsYouSection,
    type NeedsYouSnapshot,
  } from "../../needs-you";
  import {
    bindingOf,
    lostKeysText,
    shortcutState,
  } from "../../../core/shortcuts";
  import { needsYouConfirmationRowsOf, needsYouRowsOf } from "../models/panel";
  import type { PanelStore } from "../state/panel-store.svelte";

  interface Props {
    store: PanelStore;
    /** Opens the item's agent in the agent region; the control is its origin. */
    onopen: (agentId: string, control: HTMLElement) => void;
    character: Snippet<[Agent]>;
    shortWait: (wait: string) => string;
    /** The names of the teams, for the teams an item also ends or restores. */
    teamNames: ReadonlyMap<string, string>;
  }

  let { store, onopen, character, shortWait, teamNames }: Props = $props();

  const office = $derived(store.office.snapshot);

  // The snapshot is a plain value, so the view subscribes and keeps the last
  // seen one in runes state. The tick moves its clock, and the effect's
  // cleanup stops it with the view.
  let snapshot = $state<NeedsYouSnapshot>(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (snapshot = next)));
  $effect(() => store.needsYou.startTicking());

  const jumpOffText = $derived.by(() => {
    const jump = bindingOf("jump", $shortcutState.bindings);
    return jump === undefined ? null : lostKeysText(jump);
  });

  const rows = $derived(
    needsYouRowsOf(
      snapshot.items,
      snapshot.now,
      office.agents,
      office.projects,
    ),
  );

  const confirmations = $derived(
    needsYouConfirmationRowsOf(
      snapshot.confirmations,
      snapshot.now,
      office.agents,
      office.archivedAgents,
      teamNames,
    ),
  );

  const isOffered = (agentId: string) =>
    rows.find((row) => row.agentId === agentId)?.answer.isOffered ?? false;
</script>

<NeedsYouSection
  {rows}
  {confirmations}
  count={rows.length + confirmations.length}
  {jumpOffText}
  agents={office.agents}
  {onopen}
  {character}
  {shortWait}
  ondismiss={store.needsYou.dismiss}
  onanswer={(agentId, text, shown) =>
    store.needsYou.answer(agentId, text, shown, isOffered)}
  draftOf={store.needsYou.draftOf}
  ondraft={store.needsYou.setDraft}
  onconfirm={store.needsYou.confirm}
/>
