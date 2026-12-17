<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The speed check of the scene (0051/FR-006, D8): a canvas under the Preparing
  text, almost fully see-through so that the page still composites it,
  draws the current building while the user sees the Preparing text. The canvas is
  inert and hidden from assistive technology, and takes no pointer events.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { sceneContentOf, type IsometricLayout } from "./isometric-layout";
  import { loadOfficeScene } from "./load-office-scene";
  import type { OfficeScene } from "./scene";
  import {
    checkScrollTop,
    runSpeedCheck,
    type CheckDisplay,
    type CheckedScene,
  } from "./scene-check";
  import type { CheckReport, CheckStage } from "./scene-state";

  interface Props {
    layout: IsometricLayout;
    width: number;
    height: number;
    /** How the check ended; nothing is reported when it was stopped. */
    onresult: (report: CheckReport, error?: unknown) => void;
    /** Where the check stands, for the log of the Preparing limit (0070/D5). */
    onstage: (stage: CheckStage) => void;
  }

  let { layout, width, height, onresult, onstage }: Props = $props();

  /** A check that tests hold for a set time and then end with a set report. */
  interface HeldCheck {
    holdMs: number;
    report: Extract<
      CheckReport,
      "check-passed" | "check-too-slow" | "start-failed"
    >;
  }

  // Tests set this window global before the page loads to hold the check and
  // end it with a given report, without the real scene (0070/D6, 0051/A12);
  // nothing in the app writes it.
  const heldCheck = (window as Window & { __OFFICE_SCENE_CHECK__?: HeldCheck })
    .__OFFICE_SCENE_CHECK__;

  let canvas = $state<HTMLCanvasElement | null>(null);
  // A hidden page shows no frames, so the check stops and starts again once
  // the page shows, on a new canvas: the stopped check frees the drawing
  // context of its canvas, which stays lost for that element.
  let isPageShown = $state(!document.hidden);

  $effect(() => {
    const onVisibility = () => (isPageShown = !document.hidden);
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  });

  function checkedSceneOf(
    scene: OfficeScene,
    checkedLayout: IsometricLayout,
    size: { width: number; height: number },
  ): CheckedScene {
    const maxTop = Math.max(0, checkedLayout.height - size.height);
    const middle = { x: size.width / 2, y: size.height / 2 };
    return {
      drawCheckFrame(step) {
        scene.draw({
          view: { top: checkScrollTop(step, maxTop), ...size },
          pinnedHeight: checkedLayout.pinnedHeight,
          pixelRatio: window.devicePixelRatio,
          nowMs: performance.now(),
          isMotionOff: false,
        });
        scene.readPixel(middle);
      },
      remove: () => scene.dispose(),
    };
  }

  $effect(() => {
    if (canvas === null || heldCheck === undefined) return;
    const held = heldCheck;
    untrack(() => onstage("checking"));
    const timer = window.setTimeout(() => onresult(held.report), held.holdMs);
    return () => window.clearTimeout(timer);
  });

  $effect(() => {
    const target = canvas;
    if (target === null || heldCheck !== undefined) return;
    untrack(() => onstage("loading"));
    // The check draws the building as it is when the check starts.
    const checkedLayout = untrack(() => layout);
    const size = untrack(() => ({ width, height }));
    let isStopped = false;
    const onContextLost = (event: Event) => {
      if (!isStopped) onresult("context-lost", event);
      isStopped = true;
    };
    target.addEventListener("webglcontextlost", onContextLost);
    const display: CheckDisplay = {
      nextFrame: () =>
        new Promise<void>((resolve, reject) =>
          requestAnimationFrame(() =>
            isStopped ? reject(new Error("The check stopped.")) : resolve(),
          ),
        ),
      now: () => performance.now(),
      wait: (delayMs) =>
        new Promise<void>((resolve) => window.setTimeout(resolve, delayMs)),
    };
    loadOfficeScene(target).then(
      (scene) => {
        if (isStopped) {
          scene.dispose();
          return;
        }
        onstage("checking");
        try {
          scene.setContent(sceneContentOf(checkedLayout));
        } catch (error) {
          scene.dispose();
          onresult("draw-failed", error);
          return;
        }
        runSpeedCheck(display, checkedSceneOf(scene, checkedLayout, size)).then(
          ({ isFastEnough }) => {
            if (!isStopped) {
              onresult(isFastEnough ? "check-passed" : "check-too-slow");
            }
          },
          (error: unknown) => {
            if (!isStopped) onresult("draw-failed", error);
          },
        );
      },
      (error: unknown) => {
        if (!isStopped) onresult("start-failed", error);
      },
    );
    return () => {
      isStopped = true;
      target.removeEventListener("webglcontextlost", onContextLost);
    };
  });
</script>

{#if isPageShown}
  <!-- The clip keeps the canvas from adding to the height of the scroll area. -->
  <div class="pointer-events-none absolute inset-0 overflow-clip">
    <canvas
      bind:this={canvas}
      class="absolute top-0 left-0 opacity-[0.01]"
      style:width="{width}px"
      style:height="{height}px"
      aria-hidden="true"
      inert
      data-scene-check
    ></canvas>
  </div>
{/if}
