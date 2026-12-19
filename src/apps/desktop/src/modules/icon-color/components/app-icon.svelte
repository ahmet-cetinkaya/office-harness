<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { IconPalette } from "../models/icon-palettes";
  import {
    BUILDING_VIEW_BOX,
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
     * False shows the building alone, filling the size, with the walls of
     * the window's palette fitted to the sidebar and the roof in the main
     * text color, so it shows on a light and a dark ground (0083/FR-007).
     */
    hasTile?: boolean;
  }

  let { size, palette, hasTile = true }: Props = $props();

  const shown = $derived(palette ?? $iconColor.palette);
  const parts = $derived(
    paintedParts(
      hasTile
        ? shown
        : {
            ...shown,
            roof: "var(--fg)",
            frontWall: "var(--icon-front)",
            sideWall: "var(--icon-side)",
          },
    ),
  );
</script>

<!-- The palette's own colors, not tokens: this is the app icon itself. The
     bare icon takes tokens, so it shows on either theme. -->
<svg
  aria-hidden="true"
  width={size}
  height={size}
  viewBox={hasTile
    ? `0 0 ${ICON_VIEW_SIDE} ${ICON_VIEW_SIDE}`
    : BUILDING_VIEW_BOX}
  class="shrink-0"
  data-has-tile={hasTile}
>
  {#if hasTile}
    <rect
      width={ICON_VIEW_SIDE}
      height={ICON_VIEW_SIDE}
      rx={TILE_RADIUS}
      fill={shown.tile}
    />
  {/if}
  {#each parts as part (part.path)}
    <path fill={part.fill} d={part.path} />
  {/each}
</svg>
