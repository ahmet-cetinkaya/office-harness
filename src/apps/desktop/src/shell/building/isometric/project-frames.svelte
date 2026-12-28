<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The tinted ground under the floors of each project (0114/FR-001). It lies
  behind the canvas, so the tint changes no color of the scene. A forced-colors
  mode drops the tint, so a border takes its place there.
-->
<script lang="ts">
  import type { ProjectFrame } from "./isometric-layout";

  interface Props {
    frames: readonly ProjectFrame[];
    /** How far from the top of the building the element with the frames starts, in CSS px. */
    offset: number;
  }

  let { frames, offset }: Props = $props();
</script>

{#each frames as { id, box } (id)}
  <div
    aria-hidden="true"
    data-project-frame={id}
    class="pointer-events-none absolute rounded-2xl bg-group forced-colors:border"
    style:top="{box.top - offset}px"
    style:left="{box.left}px"
    style:width="{box.width}px"
    style:height="{box.height}px"
  ></div>
{/each}
