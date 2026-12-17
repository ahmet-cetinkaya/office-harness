<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { onMount, tick } from "svelte";
  import { openRepositoryLink } from "../../../core/api/tauri-core-client";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import { buildIssue } from "../models/issue-text";
  import { focusAfterReport } from "../models/focus-after-report";
  import type { ReportRequest } from "$shared/ui/report-request.svelte";
  import {
    COPIED_STATUS,
    PREPARE_FAILED_STATUS,
    NOT_COPIED_STATUS,
    NOT_OPENED_STATUS,
    OPENED_STATUS,
    PUBLIC_NOTICE,
    REPORT_TITLE,
  } from "../models/report-texts";
  import { readSystem } from "../services/system-info";

  interface Props {
    request: ReportRequest;
    onclose: () => void;
  }

  let { request, onclose }: Props = $props();

  let issue = $state<ReturnType<typeof buildIssue> | null>(null);
  let status = $state("");
  let closeButton = $state<HTMLButtonElement | null>(null);

  // The text is built when the window opens, from what the app reads then.
  onMount(() => {
    void readSystem()
      .then(({ values, redactions }) => {
        issue = buildIssue(request, values, redactions);
      })
      .catch(() => {
        status = PREPARE_FAILED_STATUS;
      });
  });

  async function copy(): Promise<void> {
    if (issue === null) return;
    try {
      await writeText(issue.text);
      status = COPIED_STATUS;
    } catch {
      status = NOT_COPIED_STATUS;
    }
  }

  async function openIssue(): Promise<void> {
    if (issue === null) return;
    try {
      await openRepositoryLink(issue.address);
      status = OPENED_STATUS;
    } catch {
      status = NOT_OPENED_STATUS;
    }
  }

  async function close(): Promise<void> {
    onclose();
    await tick();
    // After the dialog's own return of focus, which runs in a microtask.
    queueMicrotask(() => queueMicrotask(() => focusAfterReport()));
  }
</script>

<Dialog
  title={REPORT_TITLE}
  onclose={() => void close()}
  initialFocus={closeButton}
>
  <div class="flex flex-col gap-3">
    <p class="text-ui text-fg">{PUBLIC_NOTICE}</p>
    {#if issue !== null}
      <label class="flex flex-col gap-1 text-ui text-mut">
        Title
        <input
          readonly
          value={issue.title}
          class="rounded-md border border-line bg-card px-2 py-1 font-mono text-fg"
        />
      </label>
      <label class="flex flex-col gap-1 text-ui text-mut">
        Body
        <textarea
          readonly
          rows="14"
          value={issue.body}
          class="rounded-md border border-line bg-card px-2 py-1 font-mono text-fg"
        ></textarea>
      </label>
    {:else}
      <p class="text-ui text-mut">Preparing the text.</p>
    {/if}
    <p role="status" class="text-ui text-fg">{status}</p>
  </div>
  <DialogFooter>
    <Button
      variant="secondary"
      onclick={() => void copy()}
      disabled={issue === null}
    >
      Copy
    </Button>
    <Button onclick={() => void openIssue()} disabled={issue === null}>
      Open GitHub issue
    </Button>
    <Button
      variant="secondary"
      onclick={() => void close()}
      bind:element={closeButton}
    >
      Close
    </Button>
  </DialogFooter>
</Dialog>
