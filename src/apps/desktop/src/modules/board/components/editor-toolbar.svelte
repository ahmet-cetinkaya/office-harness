<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    ariaKey,
    EDITOR_ACTIONS,
    shownKey,
    type EditorAction,
  } from "../models/editor-action";

  interface Props {
    /** The actions that hold at the selection. */
    active: EditorAction[];
    isDisabled: boolean;
    onrun: (action: EditorAction) => void;
  }

  let { active, isDisabled, onrun }: Props = $props();

  const IS_MAC = navigator.userAgent.includes("Mac");
  // The numbered list has a drawn sign: "1." would be a text that its name
  // does not hold.
  const TEXT_SIGNS: Record<Exclude<EditorAction, "orderedList">, string> = {
    bold: "B",
    italic: "I",
    strikethrough: "S",
    code: "<>",
    link: "Link",
    heading1: "H1",
    heading2: "H2",
    heading3: "H3",
    bulletList: "\u2022",
    taskList: "[ ]",
    quote: "\u201D",
    codeBlock: "{ }",
  };
  const NUMBERED_LIST_PATH =
    "M2 3l1-.7V6M1.7 10.5c.5-1 2-.8 2 .2 0 .8-2 1.5-2 2.6h2.1M7 4.3h7M7 11.7h7";
  const SIGN_CLASSES: Partial<Record<EditorAction, string>> = {
    bold: "font-bold",
    italic: "italic",
    strikethrough: "line-through",
  };

  let bar = $state<HTMLElement | null>(null);
  // One stop for Tab; the arrow keys, Home, and End walk the buttons.
  let stopIndex = $state(0);

  const LAST_INDEX = EDITOR_ACTIONS.length - 1;
  const INDEX_AFTER: Record<string, (index: number) => number> = {
    ArrowRight: (index) => (index === LAST_INDEX ? 0 : index + 1),
    ArrowLeft: (index) => (index === 0 ? LAST_INDEX : index - 1),
    Home: () => 0,
    End: () => LAST_INDEX,
  };

  function walk(event: KeyboardEvent): void {
    const next = INDEX_AFTER[event.key]?.(stopIndex);
    if (next === undefined || event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }
    event.preventDefault();
    stopIndex = next;
    bar?.querySelectorAll("button")[next]?.focus();
  }
</script>

<div
  bind:this={bar}
  role="toolbar"
  tabindex="-1"
  aria-label="Formatting"
  onkeydown={walk}
  class="flex flex-wrap gap-1"
>
  {#each EDITOR_ACTIONS as { action, label, key }, index (action)}
    <!-- The pointer must not take the selection from the editor. -->
    <button
      type="button"
      disabled={isDisabled}
      tabindex={index === stopIndex ? 0 : -1}
      aria-label={label}
      aria-pressed={active.includes(action)}
      aria-keyshortcuts={ariaKey(key, IS_MAC)}
      title="{label} ({shownKey(key, IS_MAC)})"
      onfocus={() => (stopIndex = index)}
      onpointerdown={(event) => event.preventDefault()}
      onclick={() => onrun(action)}
      class="grid h-7 min-w-7 place-items-center rounded-md border border-transparent px-1.5 text-xs text-fg hover:bg-s2 disabled:text-mut aria-pressed:border-line aria-pressed:bg-s2 {SIGN_CLASSES[
        action
      ] ?? ''}"
    >
      {#if action === "orderedList"}
        <svg
          aria-hidden="true"
          viewBox="0 0 16 16"
          class="size-4 fill-none stroke-current stroke-[1.4]"
          stroke-linecap="round"
        >
          <path d={NUMBERED_LIST_PATH} />
        </svg>
      {:else}
        <span aria-hidden="true">{TEXT_SIGNS[action]}</span>
      {/if}
    </button>
  {/each}
</div>
