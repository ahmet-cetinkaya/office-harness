<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "../utils";

  interface Props {
    children: Snippet;
    /** Runs on a click; the event names the control, for a caller whose action needs its origin. */
    onclick?: (
      event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement },
    ) => void;
    disabled?: boolean;
    variant?: "primary" | "secondary" | "danger" | "outline-danger";
    /** "compact" is for a dense row, such as the header of the agent region. */
    size?: "default" | "compact";
    type?: "button" | "submit";
    element?: HTMLButtonElement | null;
    /** The id of the text that explains the button, for assistive tech. */
    describedby?: string;
    /** The hover text, for a button that shows only an icon. */
    title?: string;
    /** Set on a toggle button: its pressed state, shown by a fill and a bar. */
    pressed?: boolean;
  }

  let {
    children,
    onclick,
    disabled = false,
    variant = "primary",
    size = "default",
    type = "button",
    element = $bindable(null),
    describedby,
    title,
    pressed,
  }: Props = $props();

  // The primary colour marks the main action and the bad colour marks one that
  // cannot be undone. The compact height of 1.5rem is the smallest target that
  // WCAG 2.5.8 allows. Every variant has a border, so that the filled and the
  // outlined buttons have the same height. The ring of the bad button is two
  // colours: the outside ring has the contrast against the surface and the
  // inside ring against the red fill.
  const base = "rounded-md border font-medium disabled:opacity-60";
  const sizes = {
    default: "min-h-[30px] px-3 text-ui",
    compact: "min-h-6 px-2 text-xs",
  };
  const variants = {
    primary: "border-pri bg-pri text-pri-ink hover:bg-pri/85",
    danger:
      "border-bad bg-bad text-bad-ink hover:bg-bad/85 focus-visible:shadow-[inset_0_0_0_2px_var(--bad-ink)]",
    secondary: "border-line bg-card text-fg hover:bg-s2",
    // Outlined, so that the solid fill stays with the confirmation of the
    // dialog that follows.
    "outline-danger": "border-bad bg-card text-bad hover:bg-bad-bg",
  };
  // The bar is a shape, so the pressed state is not colour alone.
  const PRESSED = "bg-s2 shadow-[inset_0_-2px_0_var(--acc)]";
</script>

<button
  bind:this={element}
  {type}
  {onclick}
  {disabled}
  aria-describedby={describedby}
  {title}
  aria-pressed={pressed}
  class={cn(base, sizes[size], variants[variant], pressed && PRESSED)}
>
  {@render children()}
</button>
