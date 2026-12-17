<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { IconPalette } from "../models/icon-palettes";
  import {
    BUILDING_PARTS,
    ICON_VIEW_SIDE,
    TILE_RADIUS,
  } from "../models/icon-shape";

  interface Props {
    palette: IconPalette;
  }

  let { palette }: Props = $props();

  // At least 24 CSS px wide (0071/FR-001).
  const PREVIEW_SIZE = 28;
</script>

<!-- The palette's own colors, not tokens: the preview shows the icon itself. -->
<svg
  aria-hidden="true"
  width={PREVIEW_SIZE}
  height={PREVIEW_SIZE}
  viewBox="0 0 {ICON_VIEW_SIDE} {ICON_VIEW_SIDE}"
  class="shrink-0"
>
  <rect
    width={ICON_VIEW_SIDE}
    height={ICON_VIEW_SIDE}
    rx={TILE_RADIUS}
    fill={palette.tile}
  />
  {#each BUILDING_PARTS as part (part.color)}
    <path fill={palette[part.color]} d={part.path} />
  {/each}
</svg>
