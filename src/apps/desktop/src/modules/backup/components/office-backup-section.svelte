<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import {
    INITIAL_BACKUP,
    type BackupFlow,
    type OfficeBackupController,
  } from "../state/office-backup-controller";
  import ExportNoticeDialog from "./export-notice-dialog.svelte";
  import ImportPreviewDialog from "./import-preview-dialog.svelte";
  import ImportResultDialog from "./import-result-dialog.svelte";

  interface Props {
    controller: OfficeBackupController;
    /** Speaks a text through the window's one live region. */
    onannounce: (text: string) => void;
  }

  let { controller, onannounce }: Props = $props();

  const HEADING_ID = "office-backup-heading";
  const SUMMARY =
    "Save the whole office to a file, or bring a file into an empty office. Secrets never go into the file.";

  let snapshot = $state(INITIAL_BACKUP);
  let exportButton = $state<HTMLButtonElement | null>(null);
  let importButton = $state<HTMLButtonElement | null>(null);
  // Not reactive: only the change of serial speaks, so each state is said once.
  let lastSerial = 0;
  let lastFlow: BackupFlow | null = null;
  let wasDialogOpen = false;

  onMount(() => {
    // A text said before this section mounted is not said again on a return
    // to Settings.
    lastSerial = controller.snapshot.announcement?.serial ?? 0;
    return controller.subscribe(show);
  });

  function show(next: typeof snapshot): void {
    snapshot = next;
    const { announcement } = next;
    if (announcement !== null && announcement.serial !== lastSerial) {
      lastSerial = announcement.serial;
      onannounce(announcement.text);
    }
    if (next.flow !== null) lastFlow = next.flow;
    const isDialogOpen = next.dialog !== null;
    if (wasDialogOpen && !isDialogOpen) void returnFocus();
    wasDialogOpen = isDialogOpen;
  }

  // One dialog can follow another (the preview, then the result), so the
  // dialog's own return of focus can land on a control that is gone. Focus
  // goes back to the button that opened the flow.
  async function returnFocus(): Promise<void> {
    await tick();
    queueMicrotask(() =>
      (lastFlow === "import" ? importButton : exportButton)?.focus(),
    );
  }
</script>

<SettingsCard title="Office backup" headingId={HEADING_ID} summary={SUMMARY}>
  {#snippet details()}
    <p>
      The export file holds the agents, teams, projects, schedules, templates,
      board, memory entries, and settings. It leaves out every secret and every
      environment value. Anyone who can read the file can read its commands,
      prompts, and notes, so keep it private.
    </p>
    <p>
      An import goes only into an empty office. You see what the file holds
      before anything is written. No agent starts and every schedule comes in
      off.
    </p>
  {/snippet}
  <div class="flex flex-wrap gap-2">
    <!-- Not disabled while busy: a disabled button drops the focus, which
    the dialog gives back to it. The controller ignores a second click. -->
    <Button
      bind:element={exportButton}
      onclick={() => void controller.exportOffice()}
    >
      Export office
    </Button>
    <Button
      bind:element={importButton}
      variant="secondary"
      onclick={() => void controller.importOffice()}
    >
      Import office
    </Button>
  </div>
  {#if snapshot.exportStatus !== null}
    <p class="text-ui break-all text-fg">{snapshot.exportStatus}</p>
  {/if}
</SettingsCard>

{#if snapshot.dialog?.kind === "export_notice"}
  <ExportNoticeDialog
    prepared={snapshot.dialog.prepared}
    isBusy={snapshot.isBusy}
    onconfirm={() => void controller.saveExport()}
    oncancel={() => void controller.cancelExport()}
  />
{:else if snapshot.dialog?.kind === "import_preview"}
  <ImportPreviewDialog
    preview={snapshot.dialog.preview}
    failure={snapshot.failure}
    isBusy={snapshot.isBusy}
    onconfirm={() => void controller.confirmImport()}
    oncancel={() => void controller.cancelImport()}
  />
{:else if snapshot.dialog?.kind === "import_result"}
  <ImportResultDialog
    result={snapshot.dialog.result}
    reason=""
    onclose={controller.closeImport}
  />
{:else if snapshot.dialog?.kind === "import_refused"}
  <ImportResultDialog
    result={null}
    reason={snapshot.dialog.reason}
    onclose={controller.closeImport}
  />
{/if}
