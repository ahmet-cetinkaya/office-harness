<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { pickFolder } from "../../../core/api";
  import { agentName, madeProject, madeTeam } from "../models/made-things";
  import { emptySetup } from "../models/setup-state";
  import type {
    SetupController,
    SetupSnapshot,
  } from "../state/setup-controller";

  interface Props {
    controller: SetupController;
    snapshot: SetupSnapshot;
  }

  let { controller, snapshot }: Props = $props();

  const GROUP_CLASS =
    "flex flex-col gap-3 rounded-[10px] border border-hair p-4";
  const LEGEND_CLASS = "px-1 text-[13px] font-semibold text-fg";

  const setup = $derived(snapshot.state ?? emptySetup());
  const values = $derived(setup.values);
  const office = $derived(snapshot.office);
  const project = $derived(
    office === null ? null : madeProject(office, setup.made),
  );
  const team = $derived(office === null ? null : madeTeam(office, setup.made));
  const hasProject = $derived(
    project !== null || values.projectName.trim() !== "",
  );
  // A fixed text of the controller, never one of the office (0072/FR-005).
  const failureLead = $derived(snapshot.failure?.lead ?? "");
</script>

<p class="text-ui text-mut">
  Both are optional. You can add projects and teams later.
</p>
<fieldset class={GROUP_CLASS}>
  <legend class={LEGEND_CLASS}>Project</legend>
  {#if project !== null}
    <p class="text-ui text-fg [overflow-wrap:anywhere]">
      Project <strong>{project.name}</strong> is made.
    </p>
  {:else}
    <TextField
      label="Project name"
      bind:value={
        () => values.projectName,
        (projectName) => controller.changeValues({ projectName })
      }
    />
    <FolderField
      label="Project folder"
      hint="An absolute path to a folder that exists."
      {pickFolder}
      bind:value={
        () => values.projectFolder,
        (projectFolder) => controller.changeValues({ projectFolder })
      }
    />
  {/if}
</fieldset>
<fieldset class={GROUP_CLASS} disabled={!hasProject}>
  <legend class={LEGEND_CLASS}>Team</legend>
  {#if team !== null && office !== null}
    <p class="text-ui text-fg [overflow-wrap:anywhere]">
      Team <strong>{team.name}</strong> is made, led by
      <strong>{agentName(office, team.lead.id)}</strong>.
    </p>
  {:else}
    {#if !hasProject}
      <p class="text-ui text-mut">Enter a project first.</p>
    {/if}
    <TextField
      label="Team name"
      bind:value={
        () => values.teamName,
        (teamName) => controller.changeValues({ teamName })
      }
    />
    <TextField
      label="Team lead name"
      hint={`The lead runs ${values.command} in the project folder.`}
      bind:value={
        () => values.leadName,
        (leadName) => controller.changeValues({ leadName })
      }
    />
  {/if}
</fieldset>
{#if snapshot.failure !== null}
  <FailureMessage lead={failureLead} message={snapshot.failure.message} />
{/if}
