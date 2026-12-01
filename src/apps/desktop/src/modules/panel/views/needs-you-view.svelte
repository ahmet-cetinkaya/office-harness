<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    INITIAL_NEEDS_YOU,
    NeedsYouSection,
    type NeedsYouSnapshot,
  } from "../../needs-you";
  import { isJumpUnbound, sharedFocusShortcut } from "../../../core/shortcuts";
  import { needsYouRowsOf } from "../models/panel";
  import type { PanelStore } from "../state/panel-store.svelte";

  interface Props {
    store: PanelStore;
  }

  let { store }: Props = $props();

  const office = $derived(store.office.snapshot);

  // The snapshot is a plain value, so the view subscribes and keeps the last
  // seen one in runes state. The tick moves its clock, and the effect's
  // cleanup stops it with the view.
  let snapshot = $state<NeedsYouSnapshot>(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (snapshot = next)));
  $effect(() => store.needsYou.startTicking());

  let isJumpOff = $state(false);
  $effect(() => {
    void sharedFocusShortcut(store.office.client).then(
      () => (isJumpOff = isJumpUnbound()),
    );
  });

  const rows = $derived(
    needsYouRowsOf(
      snapshot.items,
      snapshot.now,
      office.agents,
      office.projects,
    ),
  );
</script>

<NeedsYouSection
  {rows}
  count={rows.length}
  isJumpUnbound={isJumpOff}
  ondismiss={store.needsYou.dismiss}
/>
