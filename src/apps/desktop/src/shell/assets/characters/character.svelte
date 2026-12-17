<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { ART_SIZE, EYE_ANCHORS } from "./eye-anchors";
  import { characterArtOf, characterKindOf } from "./character-kind";
  import { lookOf } from "./character-eyes";
  import { SOURCE_BY_KIND } from "./character-sources";
  import {
    EYE_STROKE_WIDTH,
    INK,
    SLEEP_STROKE_WIDTH,
    eyeMarksOf,
    sleepSignPathsOf,
  } from "./eye-shapes";

  interface Props {
    /** The program of the agent (`agent.command`). */
    command: string;
    /** The status word of the server (0001/FR-014). */
    status: string;
  }

  let { command, status }: Props = $props();

  const art = $derived(
    characterArtOf(characterKindOf(command), SOURCE_BY_KIND),
  );
  const anchors = $derived(EYE_ANCHORS[art.kind]);
  const look = $derived(lookOf(status));
  const eyeMarks = $derived(eyeMarksOf(anchors, look.shape, look.gaze));
  const sleepSignPaths = $derived(sleepSignPathsOf(anchors.sleepSign));
</script>

<span
  class="character"
  aria-hidden="true"
  data-laptop={look.laptop}
  data-movement={look.movement}
  data-faded={look.isFaded}
>
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  {@html art.svg}
  <svg
    class="eyes"
    viewBox="0 0 {ART_SIZE} {ART_SIZE}"
    fill="none"
    stroke={INK}
    stroke-width={EYE_STROKE_WIDTH}
    stroke-linecap="round"
  >
    <g class:blink={look.blinks} data-shape={look.shape}>
      {#each eyeMarks as mark, index (index)}
        {#if mark.type === "circle"}
          <circle cx={mark.cx} cy={mark.cy} r={mark.r} fill={mark.fill} />
        {:else}
          <path d={mark.d} fill={mark.fill} stroke-width={mark.strokeWidth} />
        {/if}
      {/each}
    </g>
    {#if look.hasSleepSign}
      <g
        class="sleep-sign"
        stroke="var(--fg)"
        stroke-width={SLEEP_STROKE_WIDTH}
      >
        {#each sleepSignPaths as path (path)}
          <path d={path} />
        {/each}
      </g>
    {/if}
  </svg>
</span>

<style>
  .character {
    position: relative;
    display: block;
    width: 100%;
    aspect-ratio: 1;
  }
  .character[data-faded="true"] {
    opacity: 0.55;
    filter: saturate(0.4);
  }
  .character :global(svg),
  .eyes {
    display: block;
    width: 100%;
    height: 100%;
  }
  .eyes {
    position: absolute;
    inset: 0;
  }
  .character[data-laptop="closed"] :global(.laptop-lit),
  .character:not([data-laptop="closed"]) :global(.laptop-closed) {
    display: none;
  }
  .character[data-laptop="dim"] :global(.screen) {
    opacity: 0.12;
  }
</style>
