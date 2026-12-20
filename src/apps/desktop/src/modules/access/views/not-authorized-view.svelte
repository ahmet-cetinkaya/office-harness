<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { DataFolderFile } from "../../../core/connection";
  import Button from "$shared/ui/button.svelte";
  import StatusPanel from "$shared/ui/status-panel.svelte";

  interface Props {
    onretry: () => void;
  }

  let { onretry }: Props = $props();
  let retryButton = $state<HTMLButtonElement | null>(null);

  // The one action of the screen takes the focus (0085/FR-003).
  $effect(() => {
    retryButton?.focus();
  });
</script>

<StatusPanel title="The server did not accept this app" icon="locked">
  <p class="text-fg">
    The server rejected the office token that this app read, so it shares no
    agents with it. A new token fixes this.
  </p>
  <ol class="list-decimal space-y-2 pl-6 text-fg">
    <li>
      In the office data folder, the one that holds the file server.json, delete
      the file named token. It is in the folder named private. A data folder
      from before the private folder keeps it next to server.json.
    </li>
    <li>
      Stop the office server program. This screen then changes to the not
      running screen.
    </li>
    <li>
      Choose Start server there. The server writes a new token, and the app
      reads it.
    </li>
  </ol>
  <DataFolderFile lead="By default the token file is here:" fileName="token" />
  <p class="text-mut">
    If you changed the token file another way, choose Check again.
  </p>
  <div>
    <Button onclick={onretry} bind:element={retryButton}>Check again</Button>
  </div>
</StatusPanel>
