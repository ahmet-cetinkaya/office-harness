<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import StatusPanel from "$shared/ui/status-panel.svelte";
  import type { ActionProgress } from "./connection-controller";
  import DataFolderFile from "./data-folder-file.svelte";

  interface Props {
    action: ActionProgress;
    onstart: () => void;
  }

  let { action, onstart }: Props = $props();
  const isStarting = $derived(action.phase === "running");
  let startButton = $state<HTMLButtonElement | null>(null);

  // The one action of the screen takes the focus (0085/FR-003). A disabled
  // button loses the focus while the server starts, so it takes it back when
  // the start ends.
  $effect(() => {
    if (!isStarting) startButton?.focus();
  });
</script>

<StatusPanel title="The office server is not running" icon="stopped">
  <p class="text-fg">
    Your agents live on the office server. Start it to open your office.
  </p>
  <p class="text-mut">
    The server keeps running after you close the app, so your agents keep
    working.
  </p>
  {#if action.phase === "failed"}
    <FailureMessage lead="The server did not start." message={action.message} />
  {/if}
  <div>
    <Button onclick={onstart} disabled={isStarting} bind:element={startButton}>
      {isStarting ? "Starting the server" : "Start server"}
    </Button>
  </div>
  {#if action.phase === "failed"}
    <DataFolderFile
      lead="The server log says why. By default it is here:"
      fileName="server.log"
    />
  {/if}
  {#if isStarting}
    <p role="status" class="text-sm text-mut">
      Starting the server. A first start can take up to a minute.
    </p>
  {/if}
</StatusPanel>
