<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { VIEW_BODY_CLASS } from "$shared/ui/view-body-class";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import { ConfirmDialog } from "../../agent";
  import ExportNoticeDialog from "../components/export-notice-dialog.svelte";
  import ImportPreviewDialog from "../components/import-preview-dialog.svelte";
  import TemplateEditorDialog from "../components/template-editor-dialog.svelte";
  import type { Template } from "../models/template";
  import type { FormStart } from "../models/template-form";
  import { kindText, templateSummaryText } from "../models/template-text";
  import {
    INITIAL_TEMPLATES,
    type FailureText,
    type TemplateController,
  } from "../state/template-controller";

  interface Props {
    controller: TemplateController;
  }

  let { controller }: Props = $props();

  // The controller's snapshot is a plain value, so the view subscribes and
  // keeps the last seen one in runes state; the effect's cleanup stops the
  // subscription when the view unmounts.
  let snapshot = $state(INITIAL_TEMPLATES);
  $effect(() => controller.subscribe((next) => (snapshot = next)));

  const HEADING_ID = "templates-heading";

  /** The editor is closed (undefined), new (null), or on a template. */
  let editorStart = $state<FormStart | undefined>(undefined);
  let templateToDelete = $state<Template | null>(null);
  let deleteFailure = $state<FailureText>(null);
  let isExportNoticeOpen = $state(false);

  function openEditor(template: Template | null): void {
    editorStart = template === null ? null : { template };
  }

  async function deleteTemplate(): Promise<void> {
    if (templateToDelete === null) return;
    const { id } = templateToDelete;
    templateToDelete = null;
    deleteFailure = await controller.delete(id);
  }

  function exportTemplates(): void {
    isExportNoticeOpen = false;
    void controller.exportTemplates();
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  <ViewHeader headingId={HEADING_ID} title="Templates" />
  <div class={VIEW_BODY_CLASS}>
    <p class="text-ui text-mut">
      A template is a copy of an agent or team definition. Editing or deleting
      one changes no agent that was created from it.
    </p>

    <div class="flex flex-wrap gap-2">
      <Button size="compact" onclick={() => openEditor(null)}
        >New template</Button
      >
      <Button
        variant="secondary"
        size="compact"
        disabled={snapshot.isBusy}
        onclick={() => void controller.beginImport()}
      >
        Import templates
      </Button>
      <Button
        variant="secondary"
        size="compact"
        disabled={snapshot.isBusy || snapshot.templates.length === 0}
        onclick={() => (isExportNoticeOpen = true)}
      >
        Export templates
      </Button>
    </div>

    {#if snapshot.exportResult !== null}
      <p role="status" class="text-ui text-fg">
        {snapshot.exportResult}
      </p>
    {/if}
    {#if snapshot.exportFailure !== null}
      <FailureMessage
        lead="The templates were not exported."
        message={snapshot.exportFailure}
      />
    {/if}
    {#if snapshot.importFailure !== null && snapshot.importPreview === null}
      <FailureMessage
        lead="The file was not imported."
        message={snapshot.importFailure}
      />
    {/if}
    {#if deleteFailure !== null}
      <FailureMessage
        lead="The template was not deleted."
        message={deleteFailure}
      />
    {/if}

    {#if snapshot.phase === "loading"}
      <p role="status" class="text-ui text-mut">Loading the templates.</p>
    {:else if snapshot.phase === "failed"}
      <FailureMessage
        lead="The templates did not load."
        message={snapshot.failure ?? ""}
      />
      <div>
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void controller.load()}
        >
          Try again
        </Button>
      </div>
    {:else if snapshot.templates.length === 0}
      <p class="text-ui text-mut">
        No template exists yet. Choose New template to build one, or Import
        templates to read a file.
      </p>
    {:else}
      <ul class="flex flex-col gap-1">
        {#each snapshot.templates as template (template.id)}
          <li
            class="flex min-h-7 flex-wrap items-center justify-between gap-2 rounded-md border border-hair px-2 py-0.5"
          >
            <div class="flex min-w-0 flex-wrap items-baseline gap-x-2">
              <h3 class="text-ui font-semibold break-words text-fg">
                {template.name}
              </h3>
              <p class="text-xs break-words text-mut">
                {kindText(template.kind)}: {templateSummaryText(template)}
              </p>
            </div>
            <div class="flex flex-wrap gap-1">
              <Button
                variant="secondary"
                size="compact"
                onclick={() => openEditor(template)}
              >
                Edit {template.name}
              </Button>
              <Button
                variant="secondary"
                size="compact"
                onclick={() => (templateToDelete = template)}
              >
                Delete {template.name}
              </Button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</section>

{#if editorStart !== undefined}
  <TemplateEditorDialog
    start={editorStart}
    isBusy={snapshot.isBusy}
    onsave={controller.save}
    onclose={() => (editorStart = undefined)}
  />
{/if}
{#if templateToDelete !== null}
  <ConfirmDialog
    text={{
      title: `Delete template ${templateToDelete.name}?`,
      body: "Agents and teams that were created from it stay as they are.",
      confirmLabel: "Delete template",
      isDestructive: true,
    }}
    onconfirm={() => void deleteTemplate()}
    oncancel={() => (templateToDelete = null)}
  />
{/if}
{#if isExportNoticeOpen}
  <ExportNoticeDialog
    onconfirm={exportTemplates}
    oncancel={() => (isExportNoticeOpen = false)}
  />
{/if}
{#if snapshot.importPreview !== null}
  <ImportPreviewDialog
    entries={snapshot.importPreview.entries}
    failure={snapshot.importFailure}
    isBusy={snapshot.isBusy}
    onconfirm={() => void controller.confirmImport()}
    oncancel={controller.cancelImport}
  />
{/if}
