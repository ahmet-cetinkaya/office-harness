<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { tick } from "svelte";
  import { pickFolder } from "../../../core/api";
  import {
    OBJECTIVE_HINT,
    objectiveProblem,
    type NewAgent,
    type NewProject,
    type Project,
  } from "../models/agent";
  import {
    agentFormPlaceText,
    type AgentFormPlace,
  } from "../models/agent-form-place";
  import { DEFAULT_PRESET } from "../models/command-preset";
  import { hasPersona, personaProblem } from "../models/persona";
  import type {
    WorktreeInfo,
    WorktreeQuery,
    WorktreeSelection,
  } from "../models/worktree";
  import type { FailureText } from "../state/office-controller";
  import CommandField from "./command-field.svelte";
  import PersonaField from "./persona-field.svelte";
  import ProjectCombobox from "./project-combobox.svelte";
  import ProjectFormDialog from "./project-form-dialog.svelte";
  import WorktreeField from "./worktree-field.svelte";

  interface Props {
    projects: Project[];
    isBusy: boolean;
    /** The project the form starts with, or null for "No project". */
    initialProjectId?: string | null;
    /** Where the agent goes; left out for an agent without a role. A place
     * is fixed text and leaves out the temp choice (0098/FR-002). */
    place?: AgentFormPlace | null;
    onsubmit: (agent: NewAgent) => Promise<FailureText>;
    oncreateproject: (project: NewProject) => Promise<FailureText>;
    onworktreeinfo: (query: WorktreeQuery) => Promise<WorktreeInfo>;
    onclose: () => void;
  }

  let {
    projects,
    isBusy,
    initialProjectId = null,
    place = null,
    onsubmit,
    oncreateproject,
    onworktreeinfo,
    onclose,
  }: Props = $props();

  const NO_PROJECT = "";
  const NO_PROJECT_NAME = "No project";
  const ERROR_ID = "agent-form-error";
  const PLACE_ID = "agent-form-place";
  let name = $state("");
  let command = $state(DEFAULT_PRESET.program ?? "");
  let workingFolder = $state("");
  // The dialog mounts for one open, so the preselected project is only the
  // first value.
  // svelte-ignore state_referenced_locally
  let projectId = $state(initialProjectId ?? NO_PROJECT);
  let failure = $state<FailureText>(null);
  let isTemp = $state(false);
  let objective = $state("");
  let persona = $state("");
  /** Set when the persona is refused here, so its field points at the text. */
  let hasPersonaProblem = $state(false);
  /** Set when the objective is refused here, so its field points at the text. */
  let hasObjectiveProblem = $state(false);
  let worktree = $state<WorktreeSelection | null>(null);
  // A refused create can name a branch that was taken meanwhile, so the
  // choice reads the free name again.
  let refusals = $state(0);
  let isAddingProject = $state(false);

  const team = $derived(place === null || place.kind === "ceo" ? null : place);
  const teamProjectName = $derived(
    projects.find((project) => project.id === team?.projectId)?.name ??
      NO_PROJECT_NAME,
  );
  /** The project whose folder the agent starts in, or null for none. */
  const ownProjectId = $derived(
    team === null ? projectId || null : team.projectId,
  );

  function readAgent(): NewAgent {
    const agent: NewAgent = { name: name.trim(), command: command.trim() };
    if (workingFolder.trim() !== "")
      agent.working_folder = workingFolder.trim();
    // The office gives an agent of a team the project of its team.
    if (team === null && projectId !== NO_PROJECT) agent.project_id = projectId;
    if (isTemp) {
      agent.temp = true;
      agent.objective = objective.trim();
    }
    if (hasPersona(persona)) agent.persona = persona;
    return { ...agent, ...worktree };
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const objectiveFailure = isTemp ? objectiveProblem(objective) : null;
    const personaFailure = personaProblem(persona);
    hasObjectiveProblem = objectiveFailure !== null;
    hasPersonaProblem = objectiveFailure === null && personaFailure !== null;
    const problem = objectiveFailure ?? personaFailure;
    if (problem !== null) {
      failure = problem;
      return;
    }
    failure = await onsubmit(readAgent());
    if (failure === null) onclose();
    else refusals += 1;
  }

  // The project this form made is the new one with the typed name: project
  // names are unique, and another window can add a project meanwhile
  // (0047/FR-009).
  async function createProject(project: NewProject): Promise<FailureText> {
    const knownIds = new Set(projects.map((known) => known.id));
    const projectFailure = await oncreateproject(project);
    if (projectFailure !== null) return projectFailure;
    await tick();
    const created = projects.find(
      (known) => !knownIds.has(known.id) && known.name === project.name,
    );
    if (created !== undefined) projectId = created.id;
    return null;
  }
</script>

<Dialog title="New agent" {onclose}>
  <form
    class="flex flex-col gap-3"
    aria-label={place === null ? undefined : "New agent"}
    aria-describedby={place === null ? undefined : PLACE_ID}
    onsubmit={submit}
  >
    {#if place !== null}
      <dl
        id={PLACE_ID}
        class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-ui"
      >
        <dt class="text-mut">Place</dt>
        <dd class="[overflow-wrap:anywhere]">{agentFormPlaceText(place)}</dd>
        {#if team !== null}
          <dt class="text-mut">Project</dt>
          <dd class="[overflow-wrap:anywhere]">{teamProjectName}</dd>
        {/if}
      </dl>
    {/if}
    <TextField label="Name" bind:value={name} />
    <CommandField bind:value={command} />
    <FolderField
      label="Working folder"
      hint="An absolute path. Leave it empty to use the project folder."
      {pickFolder}
      bind:value={workingFolder}
    />
    {#if team === null}
      <ProjectCombobox
        {projects}
        bind:value={projectId}
        onaddproject={() => (isAddingProject = true)}
      />
    {/if}
    <WorktreeField
      startsOn={isTemp}
      folder={workingFolder}
      projectId={ownProjectId}
      {name}
      refreshKey={refusals}
      lookup={onworktreeinfo}
      bind:selection={worktree}
    />
    {#if place === null}
      <label class="flex items-center gap-2 text-ui font-medium text-fg">
        <input type="checkbox" bind:checked={isTemp} />
        Temporary agent (one job)
      </label>
    {/if}
    {#if isTemp}
      <TextField
        label="Objective"
        hint={OBJECTIVE_HINT}
        isMultiline
        errorId={hasObjectiveProblem ? ERROR_ID : undefined}
        bind:value={objective}
      />
    {/if}
    <PersonaField
      bind:value={persona}
      errorId={hasPersonaProblem ? ERROR_ID : undefined}
    />
    {#if failure !== null}
      <FailureMessage
        id={ERROR_ID}
        lead="The agent was not created."
        isReportable={!hasObjectiveProblem && !hasPersonaProblem}
        message={failure}
      />
    {/if}
    <DialogFooter>
      <Button type="submit" disabled={isBusy}>Create agent</Button>
      <Button variant="secondary" onclick={onclose}>Cancel</Button>
    </DialogFooter>
  </form>
</Dialog>

{#if isAddingProject}
  <ProjectFormDialog
    {isBusy}
    onsubmit={createProject}
    onclose={() => (isAddingProject = false)}
  />
{/if}
