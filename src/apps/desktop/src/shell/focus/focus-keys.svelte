<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { CoreClient } from "../../core/api";
  import { currentBindings, loadShortcuts } from "../../core/shortcuts";
  import type { WindowStore } from "../window-store.svelte";
  import { focusKeyAction } from "./focus-keys";
  import { focusNextRegion, isInTerminal } from "./focus-targets";
  import { returnToMiddleRegion } from "./return-to-middle";

  interface Props {
    client: CoreClient;
    windowStore: WindowStore;
  }

  let { client, windowStore }: Props = $props();

  $effect(() => {
    void loadShortcuts(client);
  });

  // A dialog holds the user's attention, so its keys stay its own.
  function handleKeys(event: KeyboardEvent): void {
    if (document.querySelector("dialog[open]") !== null) return;
    const action = focusKeyAction(event, {
      isInTerminal: isInTerminal(document.activeElement),
      bindings: currentBindings(),
    });
    if (action === null) return;
    event.preventDefault();
    if (action.kind === "region") {
      focusNextRegion(action.direction);
      return;
    }
    void returnToMiddleRegion(windowStore);
  }
</script>

<svelte:window onkeydown={handleKeys} />
