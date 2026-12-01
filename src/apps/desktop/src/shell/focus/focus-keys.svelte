<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { CoreClient } from "../../core/api";
  import { sharedFocusShortcut, type Shortcut } from "../../core/shortcuts";
  import type { WindowStore } from "../window-store.svelte";
  import { focusKeyAction } from "./focus-keys";
  import { focusNextRegion, focusOrigin, isInTerminal } from "./focus-targets";

  interface Props {
    client: CoreClient;
    windowStore: WindowStore;
  }

  let { client, windowStore }: Props = $props();

  let focusShortcut = $state<Shortcut | null>(null);
  $effect(() => {
    void sharedFocusShortcut(client).then(
      (focus) => (focusShortcut = focus.shortcut),
    );
  });

  // A dialog holds the user's attention, so its keys stay its own.
  function handleKeys(event: KeyboardEvent): void {
    if (document.querySelector("dialog[open]") !== null) return;
    const action = focusKeyAction(event, {
      isInTerminal: isInTerminal(document.activeElement),
      focusShortcut,
    });
    if (action === null) return;
    event.preventDefault();
    if (action.kind === "region") {
      focusNextRegion(action.direction);
      return;
    }
    const { origin, selectedAgentId } = windowStore.state;
    focusOrigin(origin, selectedAgentId);
  }
</script>

<svelte:window onkeydown={handleKeys} />
