<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SelectField from "$shared/ui/select-field.svelte";
  import {
    baseOptions,
    SHARED_PACKAGES_NOTE,
    UNSHARED_PACKAGES_NOTE,
    type RepositoryInfo,
    type WorktreeInfo,
    type WorktreeQuery,
    type WorktreeSelection,
  } from "../models/worktree";

  interface Props {
    /** The chosen folder; the project's folder is used when it is empty. */
    folder: string;
    projectId?: string | null;
    name: string;
    /** Changes after a refused create, so the branch name is read again. */
    refreshKey?: number;
    /** True turns the box on when it becomes true; the person can turn it off. */
    startsOn?: boolean;
    lookup: (query: WorktreeQuery) => Promise<WorktreeInfo>;
    /** The create fields, or null while the box is off or hidden. */
    selection: WorktreeSelection | null;
  }

  let {
    folder,
    projectId = null,
    name,
    refreshKey = 0,
    startsOn = false,
    lookup,
    selection = $bindable(null),
  }: Props = $props();

  const LOOKUP_DELAY_MS = 300;
  const hintId = $props.id();
  let info = $state<RepositoryInfo | null>(null);
  /** True when the server said the folder is outside a git repository. */
  let isOutsideRepository = $state(false);
  let isOwn = $state(false);
  let base = $state("");

  function readQuery(): WorktreeQuery | null {
    const trimmed = folder.trim();
    if (trimmed === "" && projectId === null) return null;
    const query: WorktreeQuery = { name: name.trim() };
    if (trimmed !== "") query.folder = trimmed;
    else if (projectId !== null) query.project_id = projectId;
    return query;
  }

  function show(answer: WorktreeInfo): void {
    info = answer.in_repository ? answer : null;
    isOutsideRepository = !answer.in_repository;
    if (info === null) return;
    const isKnown = baseOptions(info).some((option) => option.value === base);
    if (!isKnown) base = info.base;
  }

  // The form shows the choice only when the answer says so; a folder the
  // server cannot read leaves it hidden and the create reports the reason.
  $effect(() => {
    void refreshKey;
    const query = readQuery();
    if (query === null) {
      info = null;
      isOutsideRepository = false;
      return;
    }
    let isStale = false;
    const timer = setTimeout(() => {
      lookup(query).then(
        (answer) => !isStale && show(answer),
        () => {
          if (isStale) return;
          info = null;
          isOutsideRepository = false;
        },
      );
    }, LOOKUP_DELAY_MS);
    return () => {
      isStale = true;
      clearTimeout(timer);
    };
  });

  $effect(() => {
    if (startsOn) isOwn = true;
  });

  $effect(() => {
    selection =
      info !== null && isOwn
        ? { own_worktree: true, base, branch_name: info.branch_name }
        : null;
  });
</script>

{#if info !== null}
  <div class="flex flex-col gap-3">
    <div class="flex flex-col gap-1">
      <label class="flex items-center gap-2 text-sm font-medium text-fg">
        <input type="checkbox" aria-describedby={hintId} bind:checked={isOwn} />
        Git worktree isolation
      </label>
      <p id={hintId} class="text-xs text-mut">
        Works on its own worktree of the project.
      </p>
    </div>
    <SelectField label="Base" options={baseOptions(info)} bind:value={base} />
    <p class="text-sm text-fg">
      Branch to create: <strong class="break-all">{info.branch_name}</strong>
    </p>
    <p class="text-sm text-mut">
      Untracked files such as local environment files are not copied.
      {info.shares_dependencies ? SHARED_PACKAGES_NOTE : UNSHARED_PACKAGES_NOTE}
    </p>
  </div>
{:else if isOutsideRepository}
  <p class="text-xs text-mut">
    Git worktree isolation needs a git repository: the working folder, or the
    project folder when the working folder is empty.
  </p>
{/if}
