<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { pickFolder } from "../../../core/api";
  import {
    WorktreeField,
    type NewAgent,
    type WorktreeInfo,
    type WorktreeQuery,
    type WorktreeSelection,
  } from "../../agent";
  import type { FailureText } from "../state/hierarchy-controller";
  import { HIERARCHY_REFUSAL_LEAD } from "../models/hierarchy";

  interface Props {
    /** The row the dialog is about, as the title shows it. */
    subject: string;
    isBusy: boolean;
    onsubmit: (agent: NewAgent) => Promise<FailureText>;
    onworktreeinfo: (query: WorktreeQuery) => Promise<WorktreeInfo>;
    onclose: () => void;
  }

  let { subject, isBusy, onsubmit, onworktreeinfo, onclose }: Props = $props();

  let name = $state("");
  let command = $state("");
  let workingFolder = $state("");
  let failure = $state<FailureText>(null);
  let worktree = $state<WorktreeSelection | null>(null);
  // A refused create can name a branch that was taken meanwhile, so the
  // choice reads the free name again.
  let refusals = $state(0);

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const agent: NewAgent = { name: name.trim(), command: command.trim() };
    if (workingFolder.trim() !== "")
      agent.working_folder = workingFolder.trim();
    failure = await onsubmit({ ...agent, ...worktree });
    if (failure === null) onclose();
    else refusals += 1;
  }
</script>

<Dialog title={subject} {onclose}>
  <form class="flex flex-col gap-3" onsubmit={submit}>
    <TextField label="Name" bind:value={name} />
    <TextField
      label="Command"
      hint="The CLI program and its fixed arguments, for example claude."
      bind:value={command}
    />
    <FolderField
      label="Working folder"
      hint="An absolute path. Leave it empty to use the team's project folder."
      {pickFolder}
      bind:value={workingFolder}
    />
    <WorktreeField
      folder={workingFolder}
      {name}
      refreshKey={refusals}
      lookup={onworktreeinfo}
      bind:selection={worktree}
    />
    {#if failure !== null}
      <FailureMessage lead={HIERARCHY_REFUSAL_LEAD} message={failure} />
    {/if}
    <DialogFooter>
      <Button type="submit" disabled={isBusy}>Create agent</Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </DialogFooter>
  </form>
</Dialog>
