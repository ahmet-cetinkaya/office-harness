<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Project } from "../models/agent";

  interface Props {
    projects: Project[];
    isBusy: boolean;
    ondelete: (project: Project) => void;
  }

  let { projects, isBusy, ondelete }: Props = $props();
</script>

<section aria-labelledby="projects-heading" class="flex flex-col">
  <h2 id="projects-heading" class="pb-1 text-xs font-normal text-mut">
    Projects
  </h2>
  {#if projects.length === 0}
    <p class="text-ui text-mut">No project exists yet.</p>
  {:else}
    <ul class="flex flex-col">
      {#each projects as project (project.id)}
        <li
          class="flex min-h-7 flex-wrap items-center gap-3 border-b border-hair text-ui text-fg last:border-b-0"
        >
          <span>
            <span class="font-medium">{project.name}</span>
            <span class="break-all text-mut">{project.folder}</span>
          </span>
          <button
            type="button"
            disabled={isBusy}
            onclick={() => ondelete(project)}
            class="ml-auto min-h-6 rounded-md px-2 text-xs font-medium text-mut hover:bg-s2 hover:text-fg disabled:opacity-60"
          >
            Delete project {project.name}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>
