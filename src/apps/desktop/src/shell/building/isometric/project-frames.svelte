<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The frames around the floors of each project (0114/FR-001). They only show:
  the group element of the floors gives the name to assistive technology, and
  a press goes to what lies under a frame.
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

{#each frames as { id, label, box, labelHeight } (id)}
  <div
    aria-hidden="true"
    data-project-frame={id}
    class="pointer-events-none absolute rounded-lg border border-line"
    style:top="{box.top - offset}px"
    style:left="{box.left}px"
    style:width="{box.width}px"
    style:height="{box.height}px"
  >
    <span
      class="pointer-events-auto absolute left-3 max-w-[calc(100%-1.5rem)] -translate-y-1/2 truncate rounded-md border border-line bg-bg px-2 text-ui leading-none font-semibold text-fg"
      style:top="0"
      style:height="{labelHeight}px"
      style:line-height="{labelHeight - 2}px"
      title={label}
    >
      {label}
    </span>
  </div>
{/each}
