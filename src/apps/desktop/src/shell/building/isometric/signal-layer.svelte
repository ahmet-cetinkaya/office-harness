<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The light signals between desks (0081): a layer over the scene canvas and
  under the floors, plates, and cards, placed as the canvas is. While an
  agent sends something to another agent, a thin line in the theme accent
  shows between their desks, a pulse runs along it to the receiver, and the
  receiver's desk glows. It is decoration only: hidden from screen readers,
  out of the keyboard order and of the pointer's way, and empty while no
  signal runs.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import type { ActionEntry } from "../../../modules/audit";
  import { REDUCED_MOTION_QUERY } from "../motion";
  import type { IsometricLayout } from "./isometric-layout";
  import { floorsOfLooks } from "./office-look-colors";
  import { signalColorOf } from "./signal-color";
  import { signalPairOf } from "./signal-events";
  import {
    deskPlacesOf,
    isLineInView,
    lengthOf,
    viewLineOf,
    type SignalView,
    type ViewLine,
  } from "./signal-geometry";
  import {
    createSignalSchedule,
    DESK_NOT_YET,
    signalLightAt,
    type LineLength,
    type RunningSignal,
  } from "./signal-schedule";

  interface Props {
    layout: IsometricLayout;
    /** The sticky top and the height of the scene canvas, which the layer matches. */
    top: number;
    height: number;
    /** True once the scene has drawn a frame; until then no signal shows. */
    isSceneShown: boolean;
    /** Calls back with each action record entry as the office records it. */
    watchActions: (listener: (entry: ActionEntry) => void) => () => void;
  }

  let { layout, top, height, isSceneShown, watchActions }: Props = $props();

  /** At most 30 drawings in a second (0081/FR-007). */
  const FRAME_INTERVAL_MS = 1_000 / 30;
  const LINE_WIDTH_PX = 1.5;
  const LINE_PEAK_OPACITY = 0.45;
  const PULSE_RADIUS_PX = 3;
  const HALO_RADIUS_PX = 9;
  const GLOW_RADIUS_PX = 14;
  const GLOW_PEAK_OPACITY = 0.6;
  /** The theme accent of 0071 and the scene floor it must stand out from. */
  const ACCENT_TOKEN = "--pri";
  const FLOOR_TOKEN = "--iso-floor";

  const ids = $props.id();
  const haloId = `${ids}-halo`;
  const glowId = `${ids}-glow`;
  const bandClipId = `${ids}-band`;

  interface DrawnSignal {
    id: number;
    sender: string;
    receiver: string;
    line: ViewLine;
    pulse: { x: number; y: number };
    brightness: number;
    glow: number;
  }

  let svg = $state<SVGSVGElement | null>(null);
  let drawn = $state.raw<DrawnSignal[]>([]);
  let width = $state(0);
  let color = $state("");
  const schedule = createSignalSchedule();
  const deskPlaces = $derived(deskPlacesOf(layout));
  let frameRequest: number | null = null;
  let lastDrawMs = 0;

  const isReducedMotion = (): boolean =>
    window.matchMedia(REDUCED_MOTION_QUERY).matches;

  function currentView(): SignalView | null {
    const root = svg?.parentElement;
    if (svg === null || !root) return null;
    return {
      top: svg.getBoundingClientRect().top - root.getBoundingClientRect().top,
      width: svg.clientWidth,
      height,
      pinnedHeight: layout.pinnedHeight,
    };
  }

  function lineOf(
    signal: { sender: string; receiver: string },
    view: SignalView,
  ): ViewLine | null {
    const from = deskPlaces.get(signal.sender);
    const to = deskPlaces.get(signal.receiver);
    if (from === undefined || to === undefined) return null;
    return viewLineOf(from, to, view);
  }

  function drawnOf(
    signal: RunningSignal,
    view: SignalView,
    nowMs: number,
  ): DrawnSignal[] {
    // A fading signal whose desk has gone keeps the line it last drew.
    const line =
      lineOf(signal, view) ??
      drawn.find((previous) => previous.id === signal.id)?.line;
    if (line === undefined) return [];
    const light = signalLightAt(signal, nowMs);
    const pulse = {
      x: line.from.x + (line.to.x - line.from.x) * light.progress,
      y: line.from.y + (line.to.y - line.from.y) * light.progress,
    };
    return [{ ...signal, line, pulse, ...light }];
  }

  /** The accent of the palette, or its nearest lighter or darker one with 3:1 on the floor in the day and in the night look. */
  function signalColorNow(target: SVGSVGElement): string {
    const style = getComputedStyle(target);
    return signalColorOf(
      style.getPropertyValue(ACCENT_TOKEN).trim(),
      floorsOfLooks(style.getPropertyValue(FLOOR_TOKEN).trim()),
    );
  }

  /** A hidden window or a lost scene ends every signal with no fade (0081/FR-003). */
  function endAll(): void {
    schedule.endAll();
    drawn = [];
  }

  function draw(nowMs: number): void {
    const view = currentView();
    if (svg === null || view === null) return endAll();
    const lineLength: LineLength = (pair) => {
      const line = lineOf(pair, view);
      if (line === null) return DESK_NOT_YET;
      return isLineInView(line, view) ? lengthOf(line) : null;
    };
    const running = schedule.advance(nowMs, lineLength);
    width = view.width;
    color = signalColorNow(svg);
    drawn = running.flatMap((signal) => drawnOf(signal, view, nowMs));
  }

  function onFrame(nowMs: number): void {
    frameRequest = null;
    if (document.hidden) return endAll();
    if (isReducedMotion()) schedule.fadeOutAll(nowMs);
    const sinceDrawMs = nowMs - lastDrawMs;
    if (sinceDrawMs >= FRAME_INTERVAL_MS) {
      // Keeps the drawings on a 30-per-second beat whatever the display rate.
      lastDrawMs = nowMs - (sinceDrawMs % FRAME_INTERVAL_MS);
      draw(nowMs);
    }
    if (schedule.hasWork()) requestDraw();
    else drawn = [];
  }

  function requestDraw(): void {
    frameRequest ??= requestAnimationFrame(onFrame);
  }

  function takeEntry(entry: ActionEntry): void {
    if (!isSceneShown || document.hidden || isReducedMotion()) return;
    const pair = signalPairOf(entry);
    if (pair === null) return;
    schedule.add(pair, performance.now());
    requestDraw();
  }

  $effect(() => watchActions((entry) => untrack(() => takeEntry(entry))));

  // A desk that leaves the layout (archived, deleted, hidden) fades its
  // signal from that moment, not from the next drawing (0081/FR-003).
  $effect(() => {
    const places = deskPlaces;
    schedule.fadeOutWhere(
      ({ sender, receiver }) => !places.has(sender) || !places.has(receiver),
      performance.now(),
    );
  });

  // A scene that stops showing ends every signal with it (0081/FR-006).
  $effect(() => {
    if (!isSceneShown) untrack(endAll);
  });

  // Reduce motion fades the running signals out within 200 ms (FR-005); a
  // hidden window ends them with the drawing.
  $effect(() => {
    const query = window.matchMedia(REDUCED_MOTION_QUERY);
    const followSetting = () => {
      if (document.hidden) return endAll();
      if (!isReducedMotion()) return;
      schedule.fadeOutAll(performance.now());
      requestDraw();
    };
    query.addEventListener("change", followSetting);
    document.addEventListener("visibilitychange", followSetting);
    // Some web views send no change event, so the setting is read on focus too.
    window.addEventListener("focus", followSetting);
    return () => {
      query.removeEventListener("change", followSetting);
      document.removeEventListener("visibilitychange", followSetting);
      window.removeEventListener("focus", followSetting);
      if (frameRequest !== null) cancelAnimationFrame(frameRequest);
      frameRequest = null;
      schedule.endAll();
    };
  });
</script>

<svg
  bind:this={svg}
  aria-hidden="true"
  focusable="false"
  class="pointer-events-none sticky block w-full"
  style:top="{top}px"
  style:height="{height}px"
  style:margin-bottom="-{height}px"
  data-signal-layer
  data-ready={isSceneShown}
>
  {#if drawn.length > 0}
    <defs>
      <radialGradient id={haloId}>
        <stop offset="0" style:stop-color={color} stop-opacity="0.55" />
        <stop offset="1" style:stop-color={color} stop-opacity="0" />
      </radialGradient>
      <radialGradient id={glowId}>
        <stop offset="0" style:stop-color={color} stop-opacity="1" />
        <stop offset="0.45" style:stop-color={color} stop-opacity="0.4" />
        <stop offset="1" style:stop-color={color} stop-opacity="0" />
      </radialGradient>
      <clipPath id={bandClipId}>
        <rect x="0" y={layout.pinnedHeight} {width} {height} />
      </clipPath>
    </defs>
    {#each drawn as signal (signal.id)}
      <g
        data-signal
        data-sender={signal.sender}
        data-receiver={signal.receiver}
        data-brightness={signal.brightness.toFixed(3)}
        clip-path={signal.line.clipTop > 0 ? `url(#${bandClipId})` : undefined}
      >
        <line
          x1={signal.line.from.x}
          y1={signal.line.from.y}
          x2={signal.line.to.x}
          y2={signal.line.to.y}
          style:stroke={color}
          stroke-width={LINE_WIDTH_PX}
          stroke-linecap="round"
          stroke-opacity={LINE_PEAK_OPACITY * signal.brightness}
        />
        <circle
          cx={signal.line.to.x}
          cy={signal.line.to.y}
          r={GLOW_RADIUS_PX}
          fill="url(#{glowId})"
          opacity={GLOW_PEAK_OPACITY * signal.glow}
        />
        <circle
          cx={signal.pulse.x}
          cy={signal.pulse.y}
          r={HALO_RADIUS_PX}
          fill="url(#{haloId})"
          opacity={signal.brightness}
        />
        <circle
          cx={signal.pulse.x}
          cy={signal.pulse.y}
          r={PULSE_RADIUS_PX}
          style:fill={color}
          opacity={signal.brightness}
          data-signal-pulse
        />
      </g>
    {/each}
  {/if}
</svg>
