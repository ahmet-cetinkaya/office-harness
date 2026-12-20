<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import StatusPanel from "$shared/ui/status-panel.svelte";
  import type { ActionProgress } from "./connection-controller";
  import DataFolderFile from "./data-folder-file.svelte";

  interface Props {
    serverVersion: string;
    appVersion: string;
    canRestart: boolean;
    action: ActionProgress;
    onrestart: () => void;
  }

  let { serverVersion, appVersion, canRestart, action, onrestart }: Props =
    $props();

  let isConfirming = $state(false);
  let cancelButton = $state<HTMLButtonElement | null>(null);
  let restartButton = $state<HTMLButtonElement | null>(null);
  const isRestarting = $derived(action.phase === "running");
  // The core reports a mismatch with equal versions only when the builds
  // differ (0048/FR-005): an older build of this version still runs.
  const isOtherBuild = $derived(serverVersion === appVersion);

  // Moving focus into the confirmation keeps a keyboard user on the choice.
  $effect(() => {
    if (isConfirming) cancelButton?.focus();
  });

  // The main action takes the focus when it shows, also after a Cancel
  // (0085/FR-003), and again when a restart ends, because the disabled button
  // lost it.
  $effect(() => {
    if (!isRestarting) restartButton?.focus();
  });

  function confirmRestart(): void {
    isConfirming = false;
    onrestart();
  }

  function cancelOnEscape(event: KeyboardEvent): void {
    if (event.key === "Escape") isConfirming = false;
  }
</script>

<StatusPanel
  title={isOtherBuild
    ? "The server is another build"
    : "The server has another version"}
  icon="warning"
>
  {#if isOtherBuild}
    <p class="text-mut">
      The app and the running server are both version {appVersion}, but the
      server was built from other code, often an older build that still runs.
      They cannot work together until the server restarts with the app's build.
    </p>
  {:else}
    <p class="text-mut">
      The app is version {appVersion} and the running server is version {serverVersion}.
      They cannot work together until the server runs the same version.
    </p>
  {/if}
  {#if action.phase === "failed"}
    <FailureMessage
      lead="The server did not restart."
      message={action.message}
    />
  {/if}
  {#if !canRestart}
    <p class="text-mut">
      This server speaks a protocol that the app does not know, so the app
      cannot ask it to restart. Stop the server program yourself, then reopen
      the app.
    </p>
  {:else if isConfirming}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
      role="group"
      aria-labelledby="restart-warning"
      class="flex flex-col gap-3 rounded-md border border-line p-4"
      onkeydown={cancelOnEscape}
    >
      <p id="restart-warning" class="text-fg">
        Restarting the server stops every running agent and ends its session.
        The server stops and then starts again. Press Escape to cancel.
      </p>
      <div class="flex flex-wrap gap-3">
        <Button onclick={confirmRestart}>Restart and stop agents</Button>
        <Button
          variant="secondary"
          onclick={() => (isConfirming = false)}
          bind:element={cancelButton}
        >
          Cancel
        </Button>
      </div>
    </div>
  {:else}
    <div>
      <Button
        onclick={() => (isConfirming = true)}
        disabled={isRestarting}
        bind:element={restartButton}
      >
        {isRestarting ? "Restarting the server" : "Restart server"}
      </Button>
    </div>
  {/if}
  {#if action.phase === "failed"}
    <DataFolderFile
      lead="The server log says why. By default it is here:"
      fileName="server.log"
    />
  {/if}
  {#if isRestarting}
    <p role="status" class="text-sm text-mut">
      Restarting the server. This takes a few seconds.
    </p>
  {/if}
</StatusPanel>
