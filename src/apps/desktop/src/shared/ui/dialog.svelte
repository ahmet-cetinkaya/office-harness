<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  interface Props {
    title: string;
    onclose: () => void;
    /** Takes focus when the dialog opens. Without it the first control does. */
    initialFocus?: HTMLElement | null;
    /** Takes the first focus on the title, for a dialog that is a page to
     * read (0090/FR-003). */
    isTitleFocused?: boolean;
    /** "wide" is for a dialog that holds a working view, such as a file tree. */
    size?: "normal" | "wide";
    /** Shown in the place of the title while the person changes it; the title
     * stays the name of the dialog. */
    titleField?: Snippet;
    /** A control beside the title, such as the one that changes it. */
    titleAction?: Snippet;
    /** The body; its actions go in a `DialogFooter` at its end (0045). */
    children: Snippet;
  }

  let {
    title,
    onclose,
    initialFocus = null,
    isTitleFocused = false,
    size = "normal",
    titleField,
    titleAction,
    children,
  }: Props = $props();

  // A wide dialog takes the full height, so its panes scroll inside it.
  const SIZE_CLASS = {
    normal: "w-[min(32rem,calc(100vw-2rem))]",
    wide: "h-[calc(100dvh-2rem)] w-[min(72rem,calc(100vw-2rem))]",
  };
  const CLOSE_ICON_PATH = "M5 5l10 10M15 5L5 15";
  const FOCUSABLE =
    "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])";

  const uid = $props.id();
  const titleId = `${uid}-title`;
  let dialog = $state<HTMLDialogElement | null>(null);
  let body = $state<HTMLDivElement | null>(null);
  let heading = $state<HTMLHeadingElement | null>(null);
  /** True while the body scrolls and holds no control (0045/FR-010). */
  let isBodyFocusable = $state(false);

  function firstControl(): HTMLElement | null {
    return body?.querySelector<HTMLElement>(FOCUSABLE) ?? null;
  }

  // The footer stays in view over the end of the body, so a control or a
  // message that scrolls into view stops above it (0045/FR-005).
  function fitBodyToFooter(): void {
    if (body === null) return;
    const footer = body.querySelector<HTMLElement>("[data-dialog-footer]");
    body.style.scrollPaddingBottom = `${footer?.offsetHeight ?? 0}px`;
    const isScrolling = body.scrollHeight > body.clientHeight;
    isBodyFocusable = isScrolling && firstControl() === null;
  }

  // showModal makes the page behind the dialog inert, so Tab stays inside it.
  // The component is mounted only while the dialog is open, so its removal
  // is the close, and focus goes back to the control that opened it.
  onMount(() => {
    const opener = document.activeElement;
    dialog?.showModal();
    // showModal focuses the first control, which is now Close; the first
    // focus belongs to the body (0045/FR-009).
    if (isTitleFocused) heading?.focus();
    else if (initialFocus === null) firstControl()?.focus();
    fitBodyToFooter();
    const resizes = new ResizeObserver(fitBodyToFooter);
    if (body !== null) {
      resizes.observe(body);
      if (body.firstElementChild) resizes.observe(body.firstElementChild);
    }
    return () => {
      resizes.disconnect();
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

<!-- When the window is too short for the header, the footer, and some body,
the whole dialog scrolls as one (0045/FR-003). -->
<dialog
  bind:this={dialog}
  aria-labelledby={titleId}
  oncancel={closeOnEscape}
  class={`m-auto max-h-[calc(100dvh-2rem)] ${SIZE_CLASS[size]} overflow-y-auto rounded-lg border border-line bg-s1 text-fg`}
>
  <div class="flex h-full max-h-[calc(100dvh-2rem-2px)] flex-col">
    <div class="flex shrink-0 items-start gap-3 px-[18px] pt-[18px] pb-3">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <h2
        bind:this={heading}
        id={titleId}
        tabindex={isTitleFocused ? -1 : undefined}
        class={titleField === undefined
          ? "flex-1 text-[17px] font-[650] [overflow-wrap:anywhere]"
          : "sr-only"}
      >
        {title}
      </h2>
      {#if titleField !== undefined}
        <div class="flex-1">{@render titleField()}</div>
      {/if}
      {@render titleAction?.()}
      <button
        type="button"
        class="-mt-0.5 -mr-1 grid size-7 shrink-0 place-items-center rounded-md text-mut hover:bg-s2 hover:text-fg"
        onclick={onclose}
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 20 20"
          class="h-4 w-4 fill-none stroke-current stroke-[1.8]"
          stroke-linecap="round"
        >
          <path d={CLOSE_ICON_PATH} />
        </svg>
        <span class="sr-only">Close</span>
      </button>
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      bind:this={body}
      data-dialog-body
      role={isBodyFocusable ? "region" : undefined}
      aria-labelledby={isBodyFocusable ? titleId : undefined}
      tabindex={isBodyFocusable ? 0 : undefined}
      class={`flex min-h-20 flex-1 flex-col gap-3 overflow-y-auto px-[18px] pb-[18px] has-data-dialog-footer:pb-0 ${size === "wide" ? "h-full" : ""}`}
    >
      {@render children()}
    </div>
  </div>
</dialog>
