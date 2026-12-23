<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  Another folder for a project (0097/FR-001). It names each agent that starts
  in the folder and says before the save what the change does to it.
-->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import { pickFolder } from "../../../core/api";
  import type { Project } from "../../agent";
  import { folderAgentsText, type FolderAgent } from "../models/folder-agents";

  interface Props {
    project: Project;
    folderAgents: readonly FolderAgent[];
    isBusy: boolean;
    /** Saves the folder; the answer is the reason of a refusal, or null. */
    onsubmit: (
      folder: string,
      expectedFolder: string,
    ) => Promise<string | null>;
    /** Called after a save, with whether the folder is another one now. */
    onsaved: (isChanged: boolean) => void;
    onclose: () => void;
  }

  let { project, folderAgents, isBusy, onsubmit, onsaved, onclose }: Props =
    $props();

  const uid = $props.id();
  const failureId = `${uid}-failure`;
  // The field and the save start from the folder that the person sees now;
  // a change in another window must not pass unseen.
  // svelte-ignore state_referenced_locally
  let folder = $state(project.folder);
  // svelte-ignore state_referenced_locally
  let expectedFolder = project.folder;
  let failure = $state<string | null>(null);

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const wanted = folder.trim();
    const isChanged = wanted !== expectedFolder;
    // Gone first, so a screen reader reads the same reason again.
    failure = null;
    failure = await onsubmit(wanted, expectedFolder);
    if (failure === null) {
      onsaved(isChanged);
      return;
    }
    // The refusal names a newer folder, so the next save starts from it.
    expectedFolder = project.folder;
  }
</script>

<Dialog title={`Change folder of ${project.name}`} {onclose}>
  <form class="flex flex-col gap-3" onsubmit={submit}>
    <FolderField
      label="Folder"
      hint="An absolute path to a folder that exists."
      errorId={failure === null ? undefined : failureId}
      {pickFolder}
      bind:value={folder}
    />
    {#if failure !== null}
      <FailureMessage
        id={failureId}
        lead="The folder was not changed."
        message={failure}
        isReportable={false}
      />
    {/if}
    <p class="text-ui">{folderAgentsText(folderAgents.length)}</p>
    {#if folderAgents.length > 0}
      <!-- Focusable, so the keyboard can scroll the list on WebKitGTK. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <ul
        aria-label="Agents that start in this folder"
        tabindex="0"
        class="flex max-h-48 flex-col gap-1 overflow-y-auto rounded-md border border-line p-2 text-ui"
      >
        {#each folderAgents as agent (agent.id)}
          <li>
            <span class="font-medium">{agent.name}</span>, {agent.status}
            {#if agent.note !== null}
              <span class="block text-mut">{agent.note}</span>
            {/if}
          </li>
        {/each}
      </ul>
      <p class="text-ui text-mut">
        Their next start is a new session: a session from the old folder cannot
        be continued.
      </p>
    {/if}
    <p class="text-ui text-mut">
      Agents with their own folder or worktree do not change. No file is moved.
    </p>
    <DialogFooter>
      <Button type="submit" disabled={isBusy}>Save folder</Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </DialogFooter>
  </form>
</Dialog>
