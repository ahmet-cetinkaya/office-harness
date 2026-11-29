<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  interface Props {
    title: string;
    onclose: () => void;
    /** Takes focus when the dialog opens. Without it the first control does. */
    initialFocus?: HTMLElement | null;
    /** "wide" is for a dialog that holds a working view, such as a file tree. */
    size?: "normal" | "wide";
    children: Snippet;
  }

  let {
    title,
    onclose,
    initialFocus = null,
    size = "normal",
    children,
  }: Props = $props();

  // A wide dialog takes the full height, so its panes scroll inside it.
  const SIZE_CLASS = {
    normal: "w-[min(32rem,calc(100vw-2rem))]",
    wide: "h-[calc(100dvh-2rem)] w-[min(72rem,calc(100vw-2rem))]",
  };

  const uid = $props.id();
  const titleId = `${uid}-title`;
  let dialog = $state<HTMLDialogElement | null>(null);

  // showModal makes the page behind the dialog inert, so Tab stays inside it.
  // The component is mounted only while the dialog is open, so its removal
  // is the close, and focus goes back to the control that opened it.
  onMount(() => {
    const opener = document.activeElement;
    dialog?.showModal();
    return () => {
      // Later, so that the dialog has left the page by the time focus moves.
      queueMicrotask(() => {
        if (opener instanceof HTMLElement) opener.focus();
      });
    };
  });

  $effect(() => {
    initialFocus?.focus();
  });

  function closeOnEscape(event: Event): void {
    event.preventDefault();
    onclose();
  }
</script>

<dialog
  bind:this={dialog}
  aria-labelledby={titleId}
  oncancel={closeOnEscape}
  class={`m-auto max-h-[calc(100dvh-2rem)] ${SIZE_CLASS[size]} overflow-y-auto rounded-md border border-neutral-400 bg-white p-6 text-neutral-900 backdrop:bg-neutral-900/60`}
>
  <div class={`flex flex-col gap-4 ${size === "wide" ? "h-full" : ""}`}>
    <h2 id={titleId} class="text-xl font-semibold [overflow-wrap:anywhere]">
      {title}
    </h2>
    {@render children()}
  </div>
</dialog>
