<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "../utils";

  interface Props {
    children: Snippet;
    onclick?: () => void;
    disabled?: boolean;
    variant?: "primary" | "secondary" | "danger";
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
    type = "button",
    element = $bindable(null),
    describedby,
  }: Props = $props();

  // The primary colour marks the main action and the bad colour marks one that
  // cannot be undone; the 2.75rem height keeps the target above the 44px
  // minimum.
  const base =
    "min-h-11 rounded-md px-4 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc disabled:opacity-60";
  const variants = {
    primary: "bg-pri text-pri-ink hover:bg-pri/85",
    danger: "bg-bad text-bad-ink hover:bg-bad/85",
    secondary: "border border-line bg-card text-fg hover:bg-s2",
  };
</script>

<button
  bind:this={element}
  {type}
  {onclick}
  {disabled}
  aria-describedby={describedby}
  class={cn(base, variants[variant])}
>
  {@render children()}
</button>
