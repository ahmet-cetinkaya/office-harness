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
  }: Props = $props();

  // The primary colour marks the main action and the bad colour marks one that
  // cannot be undone; the 2.75rem height keeps the target above the 44px
  // minimum. The ring of the bad button is two colours: the outside ring has
  // the contrast against the surface and the inside ring against the red fill.
  const base = "rounded-md font-medium disabled:opacity-60";
  const sizes = {
    default: "min-h-11 px-4 text-sm",
    compact: "min-h-8 px-3 text-xs",
  };
  const variants = {
    primary: "bg-pri text-pri-ink hover:bg-pri/85",
    danger:
      "bg-bad text-bad-ink hover:bg-bad/85 focus-visible:shadow-[inset_0_0_0_2px_var(--bad-ink)]",
    secondary: "border border-line bg-card text-fg hover:bg-s2",
    // Outlined, so that the solid fill stays with the confirmation of the
    // dialog that follows.
    "outline-danger": "border border-bad bg-card text-bad hover:bg-bad-bg",
  };
</script>

<button
  bind:this={element}
  {type}
  {onclick}
  {disabled}
  aria-describedby={describedby}
  class={cn(base, sizes[size], variants[variant])}
>
  {@render children()}
</button>
