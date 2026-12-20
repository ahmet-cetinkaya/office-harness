<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { IconPalette } from "../models/icon-palettes";
  import {
    ICON_VIEW_SIDE,
    paintedParts,
    TILE_RADIUS,
  } from "../models/icon-shape";
  import { iconColor } from "../services/icon-color-service";

  interface Props {
    /** The width and height in CSS px. */
    size: number;
    /** A palette to show; without one the icon follows the icon color choice. */
    palette?: IconPalette;
    /**
     * The view box units cut from each side of the tile, for a larger
     * building in a small icon; 0 shows the whole tile.
     */
    tileInset?: number;
  }

  let { size, palette, tileInset = 0 }: Props = $props();

  const shown = $derived(palette ?? $iconColor.palette);
  const parts = $derived(paintedParts(shown));
  const tileSide = $derived(ICON_VIEW_SIDE - 2 * tileInset);
  // The corner keeps the share of the tile it has in the app icon.
  const tileRadius = $derived((TILE_RADIUS * tileSide) / ICON_VIEW_SIDE);
</script>

<!-- The palette's own colors, not tokens: this is the app icon itself. -->
<svg
  aria-hidden="true"
  width={size}
  height={size}
  viewBox={`${tileInset} ${tileInset} ${tileSide} ${tileSide}`}
  class="shrink-0"
>
  <rect
    x={tileInset}
    y={tileInset}
    width={tileSide}
    height={tileSide}
    rx={tileRadius}
    fill={shown.tile}
  />
  {#each parts as part (part.path)}
    <path fill={part.fill} d={part.path} />
  {/each}
</svg>
