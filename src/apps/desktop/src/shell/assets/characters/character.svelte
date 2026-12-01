<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { ART_SIZE, EYE_ANCHORS, type Point } from "./eye-anchors";
  import { characterArtOf, characterKindOf } from "./character-kind";
  import { lookOf } from "./character-eyes";

  interface Props {
    /** The program of the agent (`agent.command`). */
    command: string;
    /** The status word of the server (0001/FR-014). */
    status: string;
  }

  const INK = "#1d1d22";
  const WHITE = "#ffffff";
  const PUPIL_SHARE = 0.5;
  const CROSS_SHARE = 0.7;
  const CLOSED_DROOP = 0.8;
  const SLEEP_SIGN_SIZE = 5;
  const SMALL_SIGN_SIZE = 3.5;
  const SMALL_SIGN_OFFSET = { x: 6, y: -6 };

  // The art files ship inside the app, so they load at build time.
  const sources = import.meta.glob<string>("./*.svg", {
    query: "?raw",
    import: "default",
    eager: true,
  });
  const sourceByKind = Object.fromEntries(
    Object.entries(sources).map(([path, source]) => [
      path.slice(2, -".svg".length),
      source,
    ]),
  );

  let { command, status }: Props = $props();

  const art = $derived(characterArtOf(characterKindOf(command), sourceByKind));
  const anchors = $derived(EYE_ANCHORS[art.kind]);
  const look = $derived(lookOf(status));
  const eyes = $derived([anchors.left, anchors.right]);

  function zed(corner: Point, size: number): string {
    return `M${corner.x} ${corner.y}h${size}l${-size} ${size}h${size}`;
  }

  function lowerHalf(centre: Point, radius: number): string {
    return `M${centre.x - radius} ${centre.y}A${radius} ${radius} 0 0 0 ${centre.x + radius} ${centre.y}Z`;
  }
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
    stroke-width="1.2"
    stroke-linecap="round"
  >
    <g class:blink={look.blinks} data-shape={look.shape}>
      {#each eyes as eye (eye.x)}
        {@const radius = anchors.radius}
        {@const pupil = {
          x: eye.x + look.gaze.x * radius,
          y: eye.y + look.gaze.y * radius,
        }}
        {#if look.shape === "open"}
          <circle cx={eye.x} cy={eye.y} r={radius} fill={WHITE} />
          <circle
            cx={pupil.x}
            cy={pupil.y}
            r={radius * PUPIL_SHARE}
            fill={INK}
          />
        {:else if look.shape === "half"}
          <path d={lowerHalf(eye, radius)} fill={WHITE} />
          <path d={lowerHalf(pupil, radius * PUPIL_SHARE)} fill={INK} />
        {:else if look.shape === "closed"}
          <path
            d="M{eye.x - radius} {eye.y}Q{eye.x} {eye.y +
              radius * CLOSED_DROOP} {eye.x + radius} {eye.y}"
          />
        {:else}
          {@const reach = radius * CROSS_SHARE}
          <path
            d="M{eye.x - reach} {eye.y - reach}L{eye.x + reach} {eye.y +
              reach}M{eye.x + reach} {eye.y - reach}L{eye.x - reach} {eye.y +
              reach}"
            stroke-width="1.8"
          />
        {/if}
      {/each}
    </g>
    {#if look.hasSleepSign}
      {@const sign = anchors.sleepSign}
      <g class="sleep-sign" stroke="var(--fg)" stroke-width="1.6">
        <path d={zed(sign, SLEEP_SIGN_SIZE)} />
        <path
          d={zed(
            {
              x: sign.x + SMALL_SIGN_OFFSET.x,
              y: sign.y + SMALL_SIGN_OFFSET.y,
            },
            SMALL_SIGN_SIZE,
          )}
        />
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

  /*
   * Motion runs only while the body has no motion-off class and the floor is
   * in view (0032/FR-005). Each keyframe list holds one pose per step, so an
   * element changes at most twice per period, far under 3 times per second,
   * and nothing flashes. The eyes change shape with no transition.
   */
  :global(body:not(.motion-off) [data-in-view="true"])
    .character[data-movement="bob"] {
    animation: bob var(--bob-period, 3s) step-end var(--motion-delay, 0s)
      infinite;
  }
  :global(body:not(.motion-off) [data-in-view="true"])
    .character[data-movement="breathe"] {
    transform-origin: 50% 100%;
    animation: breathe 6s step-end var(--motion-delay, 0s) infinite;
  }
  :global(body:not(.motion-off) [data-in-view="true"]) .blink {
    transform-box: fill-box;
    transform-origin: center;
    animation: blink 5s step-end var(--motion-delay, 0s) infinite;
  }
  :global(body:not(.motion-off) [data-in-view="true"]) .sleep-sign {
    animation: drift 4s step-end var(--motion-delay, 0s) infinite;
  }

  @keyframes bob {
    0% {
      transform: translateY(0);
    }
    50% {
      transform: translateY(-2px);
    }
  }
  @keyframes breathe {
    0% {
      transform: scale(1);
    }
    50% {
      transform: scale(1.03);
    }
  }
  @keyframes blink {
    0% {
      transform: scaleY(1);
    }
    96% {
      transform: scaleY(0.1);
    }
    98% {
      transform: scaleY(1);
    }
  }
  @keyframes drift {
    0% {
      transform: translateY(0);
    }
    50% {
      transform: translateY(-2px);
    }
  }
</style>
