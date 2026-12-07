<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { MIN_REGION } from "./layout-mode";
  import { SEPARATOR_STEP } from "./agent-width";

  interface Props {
    /** The width of the agent region now, in CSS px. */
    value: number;
    /** The most the agent region may take, in CSS px. */
    max: number;
    onchange: (width: number) => void;
  }

  let { value, max, onchange }: Props = $props();

  let separator = $state<HTMLElement | null>(null);
  let isDragging = $state(false);

  // Left makes the agent region wider, as the separator moves left.
  const KEY_CHANGE: Record<string, (value: number) => number> = {
    ArrowLeft: (current) => current + SEPARATOR_STEP,
    ArrowRight: (current) => current - SEPARATOR_STEP,
    Home: () => MIN_REGION,
    End: () => max,
  };

  function onkeydown(event: KeyboardEvent): void {
    const change = KEY_CHANGE[event.key];
    if (change === undefined) return;
    event.preventDefault();
    onchange(change(value));
  }

  function onpointerdown(event: PointerEvent): void {
    separator?.setPointerCapture(event.pointerId);
    isDragging = true;
  }

  function onpointermove(event: PointerEvent): void {
    const container = separator?.parentElement;
    if (!isDragging || !container) return;
    onchange(container.getBoundingClientRect().right - event.clientX);
  }
</script>

<!-- A separator that takes focus is a window splitter, a widget (ARIA 1.2). -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  bind:this={separator}
  role="separator"
  tabindex="0"
  aria-orientation="vertical"
  aria-label="Agent region width"
  aria-valuemin={MIN_REGION}
  aria-valuemax={max}
  aria-valuenow={value}
  aria-valuetext="{value} pixels"
  {onkeydown}
  {onpointerdown}
  {onpointermove}
  onpointerup={() => (isDragging = false)}
  onpointercancel={() => (isDragging = false)}
  class="group absolute inset-y-0 left-0 z-10 -ml-1 w-4 cursor-col-resize touch-none"
>
  <span
    aria-hidden="true"
    class="absolute top-1/2 left-1/2 h-10 w-0.5 -translate-x-1/2 -translate-y-1/2 rounded-full bg-line group-hover:w-1 group-hover:bg-fg"
  ></span>
</div>
