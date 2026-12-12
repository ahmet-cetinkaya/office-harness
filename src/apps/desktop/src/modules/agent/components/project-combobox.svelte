<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import * as Command from "$shared/ui/command";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import * as Popover from "$shared/ui/popover";
  import { tick } from "svelte";
  import type { Project } from "../models/agent";

  interface Props {
    projects: Project[];
    /** The chosen project id, or the empty text for "No project". */
    value: string;
    /** Opens the new project form (0047/FR-008). */
    onaddproject: () => void;
  }

  let { projects, value = $bindable(), onaddproject }: Props = $props();

  const NO_PROJECT = "";
  const NO_PROJECT_LABEL = "No project";
  const CHECK_ICON_PATH = "M4 10.5l4 4 8-9";
  const CHEVRON_ICON_PATH = "M6 8l4 4 4-4";
  // Item values are ids in their own spaces, so a project named like an
  // action, or two projects with one name, stay distinct options.
  const ADD_PROJECT_ITEM = "add-project";
  const itemValue = (projectId: string): string => `project:${projectId}`;
  const id = $props.id();
  let isOpen = $state(false);
  let trigger = $state<HTMLButtonElement | null>(null);
  let search = $state("");

  // A plain "contains" match, not the list's own loose letter match, so the
  // list keeps exactly the names that hold the typed text (0047/FR-007).
  const searchText = $derived(search.trim().toLowerCase());
  const shownProjects = $derived(
    projects.filter((project) =>
      project.name.toLowerCase().includes(searchText),
    ),
  );

  const chosenLabel = $derived(
    projects.find((project) => project.id === value)?.name ?? NO_PROJECT_LABEL,
  );

  // Escape and a click outside close the list too; each opening starts with
  // an empty search.
  $effect(() => {
    if (!isOpen) search = "";
  });

  async function choose(projectId: string): Promise<void> {
    value = projectId;
    isOpen = false;
    await tick();
    trigger?.focus();
  }

  async function addProject(): Promise<void> {
    isOpen = false;
    // The new project form opens after the list has closed, so its close
    // gives the focus back to this field.
    await tick();
    trigger?.focus();
    onaddproject();
  }
</script>

{#snippet icon(path: string, iconClass: string)}
  <svg
    aria-hidden="true"
    viewBox="0 0 20 20"
    class={`h-4 w-4 shrink-0 fill-none stroke-current stroke-[1.6] ${iconClass}`}
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path d={path} />
  </svg>
{/snippet}

{#snippet option(projectId: string, label: string)}
  <Command.Item
    value={itemValue(projectId)}
    keywords={[label]}
    onSelect={() => choose(projectId)}
  >
    <span class="min-w-0 flex-1 truncate">{label}</span>
    {@render icon(
      CHECK_ICON_PATH,
      projectId === value ? "opacity-100" : "opacity-0",
    )}
  </Command.Item>
{/snippet}

<div class="flex flex-col gap-1">
  <label for={id} class="text-ui font-semibold text-fg">Project</label>
  <Popover.Root bind:open={isOpen}>
    <Popover.Trigger
      {id}
      bind:ref={trigger}
      role="combobox"
      aria-expanded={isOpen}
      class={`${FIELD_CLASS} flex items-center justify-between gap-2 text-left`}
    >
      <span class="min-w-0 truncate">{chosenLabel}</span>
      {@render icon(CHEVRON_ICON_PATH, "text-mut")}
    </Popover.Trigger>
    <!-- Inside the modal form, a list put elsewhere in the page would sit
         behind it and take no input. -->
    <Popover.Content
      aria-label="Choose a project"
      align="start"
      portalProps={{ disabled: true }}
      class="w-(--bits-popover-anchor-width) min-w-60 p-0"
    >
      <Command.Root label="Search projects" shouldFilter={false}>
        <Command.Input placeholder="Search projects" bind:value={search} />
        <Command.List aria-label="Projects">
          <Command.Group>
            {#if searchText === ""}
              {@render option(NO_PROJECT, NO_PROJECT_LABEL)}
            {:else if shownProjects.length === 0}
              <p class="px-2 py-1.5 text-mut">No project matches.</p>
            {/if}
            {#each shownProjects as project (project.id)}
              {@render option(project.id, project.name)}
            {/each}
          </Command.Group>
          <Command.Separator />
          <Command.Group>
            <Command.Item
              value={ADD_PROJECT_ITEM}
              keywords={["Add project"]}
              forceMount
              onSelect={addProject}
            >
              Add project…
            </Command.Item>
          </Command.Group>
        </Command.List>
      </Command.Root>
    </Popover.Content>
  </Popover.Root>
</div>
