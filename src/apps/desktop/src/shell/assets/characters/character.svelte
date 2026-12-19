<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { ART_SIZE, EYE_ANCHORS } from "./eye-anchors";
  import { characterArtOf, characterKindOf } from "./character-kind";
  import { lookOf } from "./character-eyes";
  import { IMAGE_SOURCE_BY_NAME, SOURCE_BY_NAME } from "./character-sources";
  import {
    PICTURE_FRAME_FACTOR,
    PICTURE_FRAME_ORIGIN,
    eyeInkOf,
    isSeeThroughWhenFaded,
  } from "./mascot-looks";
  import {
    EYE_STROKE_WIDTH,
    INK,
    SLEEP_STROKE_WIDTH,
    WHITE,
    eyeMarksOf,
    sleepSignPathsOf,
  } from "./eye-shapes";

  interface Props {
    /** The program of the agent (`agent.command`). */
    command: string;
    /** The status word of the server (0001/FR-014). */
    status: string;
  }

  const PERCENT = 100;
  const frameOrigin = `${(PICTURE_FRAME_ORIGIN.x / ART_SIZE) * PERCENT}% ${(PICTURE_FRAME_ORIGIN.y / ART_SIZE) * PERCENT}%`;

  let { command, status }: Props = $props();

  const look = $derived(lookOf(status));
  const art = $derived(
    characterArtOf(characterKindOf(command), SOURCE_BY_NAME, look.isFaded),
  );
  const isMascot = $derived(art.look === "chosen" || art.look === "kind");
  const anchors = $derived(EYE_ANCHORS[art.kind]);
  const eyeInk = $derived(
    eyeInkOf(art.kind, art.look) === "dark" ? INK : WHITE,
  );
  const eyeMarks = $derived(eyeMarksOf(anchors, look.shape, look.gaze));
  const sleepSignPaths = $derived(sleepSignPathsOf(anchors.sleepSign));
</script>

<span
  class="character"
  aria-hidden="true"
  data-mascot="{art.kind}:{art.look}"
  data-laptop={look.laptop}
  data-movement={look.movement}
  data-faded={look.isFaded}
  data-see-through={!isMascot || isSeeThroughWhenFaded(art.kind)}
  style:--frame-factor={PICTURE_FRAME_FACTOR}
  style:--frame-origin={frameOrigin}
>
  {#if isMascot}
    <img
      class="mascot figure"
      src={IMAGE_SOURCE_BY_NAME[art.name]}
      alt=""
      draggable="false"
    />
  {:else}
    <!-- eslint-disable-next-line svelte/no-at-html-tags -->
    {@html art.svg}
  {/if}
  <svg
    class="eyes"
    class:figure={isMascot}
    viewBox="0 0 {ART_SIZE} {ART_SIZE}"
    fill="none"
    stroke={eyeInk}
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
  /*
   * A mascot picture carries its own faded colors, so only the whole
   * character goes see-through; a mascot that stays opaque when faded keeps
   * its picture opaque and fades only its eyes, as the scene does (0076/D3).
   * The 0032 art and the placeholder have no faded file, so they are washed
   * here as before.
   */
  .character[data-faded="true"][data-see-through="true"],
  .character[data-faded="true"]:not([data-see-through="true"]) .eyes {
    opacity: 0.55;
  }
  .character[data-faded="true"]:not(:has(.mascot)) {
    filter: saturate(0.4);
  }
  .mascot,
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
  /* The mascot picture, its eyes, and its sleep sign scale as one. */
  .figure {
    transform: scale(var(--frame-factor));
    transform-origin: var(--frame-origin);
  }
  .character[data-laptop="closed"] :global(.laptop-lit),
  .character:not([data-laptop="closed"]) :global(.laptop-closed) {
    display: none;
  }
  .character[data-laptop="dim"] :global(.screen) {
    opacity: 0.12;
  }
</style>
