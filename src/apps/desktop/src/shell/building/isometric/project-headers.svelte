<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The project name at the top of each project frame (0114/FR-001). It only
  shows: the group element of the floors gives the name to assistive
  technology. It takes the pointer for its tooltip alone.
-->
<script lang="ts">
  import type { ProjectFrame } from "./isometric-layout";

  interface Props {
    frames: readonly ProjectFrame[];
    /** How far from the top of the building the element with the headers starts, in CSS px. */
    offset: number;
  }

  let { frames, offset }: Props = $props();
</script>

{#each frames as { id, label, header } (id)}
  <p
    aria-hidden="true"
    data-project-header={id}
    class="pointer-events-none absolute flex text-sm font-semibold text-fg"
    style:top="{header.top - offset}px"
    style:left="{header.left}px"
    style:width="{header.width}px"
    style:line-height="{header.height}px"
  >
    <span class="pointer-events-auto truncate" title={label}>{label}</span>
  </p>
{/each}
