<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { pickFolder } from "../../../core/api";
  import type { Project } from "../../agent";
  import type { NewTeam } from "../services/hierarchy-service";
  import type { FailureText } from "../state/hierarchy-controller";
  import { HIERARCHY_REFUSAL_LEAD } from "../models/hierarchy";

  interface Props {
    projects: Project[];
    isBusy: boolean;
    /** The project a row's New team fills in (0040/FR-004). */
    initialProjectId?: string | null;
    onsubmit: (team: NewTeam) => Promise<FailureText>;
    onclose: () => void;
  }

  let {
    projects,
    isBusy,
    initialProjectId = null,
    onsubmit,
    onclose,
  }: Props = $props();

  const NO_PROJECT = "";
  let name = $state("");
  // svelte-ignore state_referenced_locally
  let projectId = $state(initialProjectId ?? NO_PROJECT);
  let leadName = $state("");
  let leadCommand = $state("");
  let leadWorkingFolder = $state("");
  let failure = $state<FailureText>(null);

  const projectOptions = $derived([
    { value: NO_PROJECT, label: "No project" },
    ...projects.map((project) => ({ value: project.id, label: project.name })),
  ]);

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const team: NewTeam = {
      name: name.trim(),
      lead: { name: leadName.trim(), command: leadCommand.trim() },
    };
    if (projectId !== NO_PROJECT) team.project_id = projectId;
    // Without a project the lead needs a folder of its own to start in.
    if (leadWorkingFolder.trim() !== "")
      team.lead.working_folder = leadWorkingFolder.trim();
    failure = await onsubmit(team);
    if (failure === null) onclose();
  }
</script>

<Dialog title="New team" {onclose}>
  <form class="flex flex-col gap-3" onsubmit={submit}>
    <TextField
      label="Team name"
      hint="Up to 64 characters, unique in the office."
      bind:value={name}
    />
    <SelectField
      label="Project"
      options={projectOptions}
      bind:value={projectId}
    />
    <TextField label="Team lead name" bind:value={leadName} />
    <TextField
      label="Team lead command"
      hint="The CLI program and its fixed arguments, for example claude."
      bind:value={leadCommand}
    />
    <FolderField
      label="Team lead working folder"
      hint="An absolute path. Leave it empty to use the project folder."
      {pickFolder}
      bind:value={leadWorkingFolder}
    />
    {#if failure !== null}
      <FailureMessage lead={HIERARCHY_REFUSAL_LEAD} message={failure} />
    {/if}
    <DialogFooter>
      <Button type="submit" disabled={isBusy}>Create team</Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </DialogFooter>
  </form>
</Dialog>
