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
  }

  let { size, palette }: Props = $props();

  const shown = $derived(palette ?? $iconColor.palette);
</script>

<!-- The palette's own colors, not tokens: this is the app icon itself. -->
<svg
  aria-hidden="true"
  width={size}
  height={size}
  viewBox="0 0 {ICON_VIEW_SIDE} {ICON_VIEW_SIDE}"
  class="shrink-0"
>
  <rect
    width={ICON_VIEW_SIDE}
    height={ICON_VIEW_SIDE}
    rx={TILE_RADIUS}
    fill={shown.tile}
  />
  {#each paintedParts(shown) as part (part.path)}
    <path fill={part.fill} d={part.path} />
  {/each}
</svg>
