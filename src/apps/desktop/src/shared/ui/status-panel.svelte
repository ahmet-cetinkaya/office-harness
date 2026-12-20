<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    /** The picture of the state, before the heading (0085/FR-002). */
    icon: "progress" | "busy" | "stopped" | "locked" | "warning";
    children: Snippet;
  }

  let { title, icon, children }: Props = $props();

  // A waiting state is calm; a state that needs the person is in the
  // attention colour, which keeps 3:1 on a card in every palette (0083).
  const isWaiting = $derived(icon === "progress" || icon === "busy");
</script>

<!-- The card sits in the middle of the window (0085/FR-001). In a short
  window the page grows with the card, so its top is never cut off. -->
<div class="flex min-h-dvh items-center justify-center p-4">
  <section
    class="flex w-full max-w-lg flex-col gap-4 rounded-lg border border-line bg-card p-5 sm:p-6"
  >
    <div class="flex items-center gap-3">
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        width="28"
        height="28"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        class={[
          "shrink-0",
          isWaiting ? "text-mut" : "text-acc",
          icon === "progress" && "motion-safe:animate-spin",
        ]}
      >
        {#if icon === "progress"}
          <circle cx="12" cy="12" r="9" opacity="0.3" />
          <path d="M21 12a9 9 0 0 0-9-9" />
        {:else if icon === "busy"}
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7v5l3 2" />
        {:else if icon === "stopped"}
          <path d="M12 3v9" />
          <path d="M17.66 6.34a8 8 0 1 1-11.32 0" />
        {:else if icon === "locked"}
          <rect x="5" y="11" width="14" height="10" rx="2" />
          <path d="M8 11V8a4 4 0 0 1 8 0v3" />
        {:else}
          <path d="M12 3 2 21h20Z" />
          <path d="M12 10v5" />
          <path d="M12 18h.01" />
        {/if}
      </svg>
      <h1 tabindex="-1" class="text-[15px] font-semibold text-fg">{title}</h1>
    </div>
    {@render children()}
  </section>
</div>
