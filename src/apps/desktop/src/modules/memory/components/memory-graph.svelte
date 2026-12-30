<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The living graph of the memory of the whole office (0119/FR-008). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import GraphSettings from "./graph-settings.svelte";
  import { FORCED_COLORS, readGraphColors } from "../graph/graph-colors";
  import { GraphStage } from "../graph/graph-stage";
  import type { GraphStrengths } from "../models/graph-strengths";
  import type { GraphScene } from "../models/graph-scene";
  import type { GraphEntry } from "../models/memory-graph";
  import {
    keepStrengths,
    loadStrengths,
  } from "../services/graph-strengths-service";
  import GraphForcesWorker from "../workers/graph-forces.worker?worker";

  interface Props {
    scene: GraphScene;
    /** The entries that match; null while nothing is left out. */
    matches: GraphEntry[] | null;
    /** The open entry or the chosen memory, by its key. */
    openKey: string | null;
    /** The entry whose row the person points at. */
    pointedKey: string | null;
    /** The entries that agents added with the last change. */
    arrivedKeys: string[];
    summary: string;
    onpress: (key: string) => void;
    /** This computer cannot draw the graph. */
    onunavailable: () => void;
  }

  let {
    scene,
    matches,
    openKey,
    pointedKey,
    arrivedKeys,
    summary,
    onpress,
    onunavailable,
  }: Props = $props();

  const REDUCED_MOTION = "(prefers-reduced-motion: reduce)";
  const MOST_PIXEL_RATIO = 2;
  const KEY_ZOOM = 1.3;
  const BUTTON_ZOOM = 1.4;
  const KEY_STEP = 60;
  const MOVES: Record<string, [number, number]> = {
    ArrowLeft: [KEY_STEP, 0],
    ArrowRight: [-KEY_STEP, 0],
    ArrowUp: [0, KEY_STEP],
    ArrowDown: [0, -KEY_STEP],
  };

  const uid = $props.id();
  const summaryId = `${uid}-summary`;
  let frame: HTMLElement;
  let canvas: HTMLCanvasElement;
  let stage = $state.raw<GraphStage | null>(null);

  let strengths = $state.raw(loadStrengths());
  function changeStrengths(next: GraphStrengths): void {
    strengths = next;
    keepStrengths(next);
  }

  onMount(() => {
    if (canvas.getContext("2d") === null) return onunavailable();
    const forces = new GraphForcesWorker();
    forces.onerror = onunavailable;
    const started = new GraphStage({
      canvas,
      colors: readGraphColors(canvas),
      forces,
      strengths,
      isStill: () => matchMedia(REDUCED_MOTION).matches,
      onpress: (key) => onpress(key),
    });
    const measure = () => {
      const { width, height } = frame.getBoundingClientRect();
      const ratio = Math.min(MOST_PIXEL_RATIO, devicePixelRatio || 1);
      started.resize({ width, height }, ratio);
    };
    measure();
    stage = started;
    const sizes = new ResizeObserver(measure);
    sizes.observe(frame);
    const recolor = () => started.recolor(readGraphColors(canvas));
    const theme = new MutationObserver(recolor);
    theme.observe(document.documentElement, { attributes: true });
    const forcedColors = matchMedia(FORCED_COLORS);
    forcedColors.addEventListener("change", recolor);
    return () => {
      sizes.disconnect();
      theme.disconnect();
      forcedColors.removeEventListener("change", recolor);
      started.end();
    };
  });

  $effect(() =>
    stage?.show(
      scene,
      untrack(() => arrivedKeys),
    ),
  );
  $effect(() => stage?.feel(strengths));
  $effect(() => stage?.lightUp(matches));
  $effect(() => stage?.markOpen(openKey));
  $effect(() => stage?.pointAt(pointedKey));

  function onkeydown(event: KeyboardEvent): void {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const move = MOVES[event.key];
    if (move !== undefined) stage?.moveBy(...move);
    else if (event.key === "+" || event.key === "=") stage?.zoomBy(KEY_ZOOM);
    else if (event.key === "-") stage?.zoomBy(1 / KEY_ZOOM);
    else if (event.key === "0") stage?.showAll();
    else return;
    event.preventDefault();
  }

  const BUTTON_CLASS =
    "grid h-7 w-7 place-items-center rounded-[7px] border border-hair bg-card text-fg hover:bg-s2";
  const zoomButtons = [
    {
      label: "Zoom in",
      path: "M10 4v12M4 10h12",
      act: () => stage?.zoomBy(BUTTON_ZOOM),
    },
    {
      label: "Zoom out",
      path: "M4 10h12",
      act: () => stage?.zoomBy(1 / BUTTON_ZOOM),
    },
    {
      label: "Show all",
      path: "M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4",
      act: () => stage?.showAll(),
    },
  ];
</script>

<!-- The margin is the room of the focus mark. -->
<div bind:this={frame} class="relative m-1 min-h-0 flex-1">
  <!-- svelte-ignore a11y_no_interactive_element_to_noninteractive_role -->
  <canvas
    bind:this={canvas}
    tabindex="0"
    role="img"
    aria-label="Graph of the memory"
    aria-describedby={summaryId}
    class="absolute inset-0 h-full w-full cursor-grab touch-none"
    {onkeydown}
  ></canvas>
  <p id={summaryId} class="sr-only">
    {summary}. The list holds the same entries.
  </p>
  <div class="absolute top-1.5 left-1.5 flex flex-col gap-1">
    {#each zoomButtons as { label, path, act } (label)}
      <button
        type="button"
        aria-label={label}
        title={label}
        class={BUTTON_CLASS}
        onclick={act}
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 20 20"
          class="h-[15px] w-[15px] fill-none stroke-current stroke-[1.6]"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d={path} />
        </svg>
      </button>
    {/each}
    <GraphSettings
      {strengths}
      onchange={changeStrengths}
      triggerClass={BUTTON_CLASS}
    />
  </div>
</div>
