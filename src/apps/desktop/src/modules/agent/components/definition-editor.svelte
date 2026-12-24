<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { pickFolder, type FieldFailure } from "../../../core/api";
  import type { Additions, Agent, Project } from "../models/agent";
  import { choiceTextsOf } from "../models/model-field-texts";
  import {
    type DefinitionChanges,
    definitionChanges,
    draftOf,
    editableChanges,
    lockReason,
    mergeDraft,
    sameDraft,
    type DefinitionDraft,
    type DefinitionField,
  } from "../models/definition";
  import type {
    DefinitionOutcome,
    FailureText,
  } from "../state/office-controller";
  import CommandField from "./command-field.svelte";

  interface Props {
    agent: Agent;
    /** The saved office additions, or null until they are read. */
    additions?: Additions | null;
    projects: Project[];
    isBusy: boolean;
    onsave: (changes: DefinitionChanges) => Promise<DefinitionOutcome>;
    /** True while the fields differ from the saved values. */
    isDirty?: boolean;
  }

  let {
    agent,
    additions = null,
    projects,
    isBusy,
    onsave,
    isDirty = $bindable(false),
  }: Props = $props();

  const NO_PROJECT_VALUE = "";
  const NO_PROJECT_TEXT = "No project";
  const NO_WORKTREE_TEXT = "no";
  const NOT_SET_TEXT = "none";
  const PROJECT_FOLDER_TEXT = "the project folder";
  const CHANGED_ELSEWHERE_TEXT = "The definition changed in another window.";
  const SAVED_TEXT = "Definition saved.";
  const FIELD_ORDER: readonly DefinitionField[] = [
    "name",
    "command",
    "working_folder",
    "project_id",
  ];

  // The form opens on the agent's values; later changes of the agent come
  // through the effect below.
  // svelte-ignore state_referenced_locally
  let baseline = $state<DefinitionDraft>(draftOf(agent));
  // svelte-ignore state_referenced_locally
  let draft = $state<DefinitionDraft>(draftOf(agent));
  let problems = $state<FieldFailure[]>([]);
  let failure = $state<FailureText>(null);
  let isSaved = $state(false);
  let isSaving = $state(false);
  let hasChangedElsewhere = $state(false);
  let form = $state<HTMLFormElement>();
  let summary = $state<HTMLElement>();

  const changes = $derived(definitionChanges(agent, draft));
  const hasChanges = $derived(Object.keys(changes).length > 0);
  const canSave = $derived(
    !isBusy && Object.keys(editableChanges(agent, draft)).length > 0,
  );
  const projectOptions = $derived([
    { value: NO_PROJECT_VALUE, label: NO_PROJECT_TEXT },
    ...projects.map((project) => ({ value: project.id, label: project.name })),
  ]);

  $effect(() => {
    isDirty = hasChanges;
  });

  // A change of the agent from another window or an agent keeps the fields the
  // person edited and says so when it moved one of them (FR-009); every other
  // field takes the new value, so a save never sends back an old one.
  $effect(() => {
    const saved = draftOf(agent);
    untrack(() => {
      if (sameDraft(saved, baseline)) return;
      const merged = mergeDraft(draft, baseline, saved);
      baseline = saved;
      draft = merged.draft;
      if (merged.isContested) hasChangedElsewhere = true;
    });
  });

  function problemOf(field: DefinitionField): FieldFailure | undefined {
    return problems.find((problem) => problem.field === field);
  }

  function errorIdOf(field: DefinitionField): string | undefined {
    return problemOf(field) === undefined
      ? undefined
      : `definition-error-${field}`;
  }

  function projectNameOf(projectId: string | null): string {
    const project = projects.find((known) => known.id === projectId);
    return project?.name ?? NOT_SET_TEXT;
  }

  function savedValueText(field: DefinitionField): string {
    if (field === "command") return agent.command;
    if (field === "working_folder") {
      return agent.working_folder ?? PROJECT_FOLDER_TEXT;
    }
    return projectNameOf(agent.project_id);
  }

  function unsavedValueText(field: DefinitionField): string | null {
    if (field === "command" && "command" in changes) return draft.command;
    if (field === "working_folder" && "working_folder" in changes) {
      return draft.workingFolder === ""
        ? PROJECT_FOLDER_TEXT
        : draft.workingFolder;
    }
    if (field === "project_id" && "project_id" in changes) {
      return projectNameOf(changes.project_id ?? null);
    }
    return null;
  }

  function focusFirstProblem(): void {
    const first = FIELD_ORDER.find((field) => problemOf(field) !== undefined);
    const control = first
      ? form?.querySelector<HTMLElement>(
          `[data-field="${first}"] input, [data-field="${first}"] [role="combobox"]`,
        )
      : null;
    (control ?? summary)?.focus();
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!canSave) return;
    isSaved = false;
    failure = null;
    problems = [];
    isSaving = true;
    const outcome = await onsave(editableChanges(agent, draft));
    isSaving = false;
    if (outcome.saved) {
      isSaved = true;
      hasChangedElsewhere = false;
      return;
    }
    problems = outcome.problems;
    failure = outcome.message;
    // Wait for the messages to render before the focus moves to them.
    queueMicrotask(focusFirstProblem);
  }

  function discard(): void {
    draft = draftOf(agent);
    problems = [];
    failure = null;
    isSaved = false;
    hasChangedElsewhere = false;
  }

  function problemCountText(): string {
    return problems.length === 1
      ? "1 field was refused."
      : `${problems.length} fields were refused.`;
  }
</script>

{#snippet lockedField(field: DefinitionField, label: string, reason: string)}
  {@const unsaved = unsavedValueText(field)}
  <div data-field={field} class="flex flex-col gap-0.5">
    <p class="text-ui font-semibold text-fg">{label}</p>
    <p class="font-mono text-xs break-all text-fg">{savedValueText(field)}</p>
    {#if field === "command"}{@render lockedChoice()}{/if}
    <p class="text-xs text-mut">{reason}</p>
    {#if unsaved !== null}
      <p class="text-xs text-fg">
        <strong>Unsaved value, not sent:</strong>
        <span class="font-mono break-all">{unsaved}</span>
      </p>
    {/if}
    {@render fieldProblem(field)}
  </div>
{/snippet}

{#snippet lockedChoice()}
  {@const choice = choiceTextsOf(agent.command)}
  {#if choice !== null}
    <p class="mt-2 text-ui font-semibold text-fg">Model</p>
    <p class="font-mono text-xs break-all text-fg">{choice.model}</p>
    <p class="mt-2 text-ui font-semibold text-fg">Thinking level</p>
    <p class="font-mono text-xs break-all text-fg">{choice.level}</p>
  {/if}
{/snippet}

{#snippet fieldProblem(field: DefinitionField)}
  {@const problem = problemOf(field)}
  {#if problem !== undefined}
    <FailureMessage
      id={errorIdOf(field)}
      lead="Not saved."
      message={problem.message}
      isReportable={false}
      isAnnounced={false}
    />
  {/if}
{/snippet}

<h3
  id="definition-heading"
  tabindex="-1"
  class="text-[13px] font-semibold text-fg"
>
  Agent definition
</h3>
<form
  bind:this={form}
  aria-labelledby="definition-heading"
  class="flex flex-col gap-3"
  oninput={() => (isSaved = false)}
  onsubmit={save}
>
  {#if hasChangedElsewhere}
    <p
      role="status"
      class="rounded-md border border-hair bg-s1 p-3 text-ui text-fg"
    >
      <strong>{CHANGED_ELSEWHERE_TEXT}</strong>
      The saved values are above each field. Your unsaved values stay until you save
      or discard them.
    </p>
  {/if}
  {#if failure !== null}
    <div bind:this={summary} tabindex="-1">
      <FailureMessage
        lead="The definition was not saved."
        message={problems.length > 0
          ? `${problemCountText()} ${failure}`
          : failure}
      />
    </div>
  {/if}

  <div data-field="name">
    <TextField
      label="Name"
      hint="Unique among agents. It can change in any status."
      errorId={errorIdOf("name")}
      bind:value={draft.name}
    />
    {@render fieldProblem("name")}
  </div>

  {#if lockReason(agent, "command") !== null}
    {@render lockedField(
      "command",
      "Command",
      lockReason(agent, "command") ?? "",
    )}
  {:else}
    <div data-field="command" class="flex flex-col gap-3">
      <CommandField
        hint="The CLI that starts in the terminal. It applies from the next start."
        agentId={agent.id}
        flags={additions?.flags}
        environment={additions?.env}
        errorId={errorIdOf("command")}
        bind:value={draft.command}
      />
      {@render fieldProblem("command")}
    </div>
  {/if}

  {#if lockReason(agent, "working_folder") !== null}
    {@render lockedField(
      "working_folder",
      "Working folder",
      lockReason(agent, "working_folder") ?? "",
    )}
  {:else}
    <div data-field="working_folder">
      <FolderField
        label="Working folder"
        hint="Leave empty to use the folder of the project."
        errorId={errorIdOf("working_folder")}
        {pickFolder}
        bind:value={draft.workingFolder}
      />
      {@render fieldProblem("working_folder")}
    </div>
  {/if}

  {#if lockReason(agent, "project_id") !== null}
    {@render lockedField(
      "project_id",
      "Project",
      lockReason(agent, "project_id") ?? "",
    )}
  {:else}
    <div data-field="project_id">
      <SelectField
        label="Project"
        options={projectOptions}
        errorId={errorIdOf("project_id")}
        bind:value={draft.projectId}
      />
      {@render fieldProblem("project_id")}
    </div>
  {/if}

  <div class="flex flex-col gap-0.5">
    <p class="text-ui font-semibold text-fg">Own worktree</p>
    <p class="font-mono text-xs break-all text-fg">
      {agent.worktree ? agent.worktree.branch : NO_WORKTREE_TEXT}
    </p>
  </div>

  <div class="flex flex-wrap items-center gap-3">
    <Button size="compact" type="submit" disabled={!canSave}>
      {isSaving ? "Saving definition" : "Save definition"}
    </Button>
    {#if hasChanges}
      <Button size="compact" variant="secondary" onclick={discard}>
        Discard
      </Button>
    {/if}
    {#if isSaved && !canSave}
      <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
    {/if}
  </div>
</form>
