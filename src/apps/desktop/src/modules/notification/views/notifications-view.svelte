<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  type NotificationRow = {
    id: string;
    text: string;
  };

  interface Props {
    /** The rows to show, in the list order (D4). */
    rows: NotificationRow[];
    onopen: (id: string) => void;
  }

  let { rows, onopen }: Props = $props();

  let list = $state<HTMLElement | null>(null);

  const HEADING_ID = "notifications-heading";
  const HEADING_CLASS = "text-ui font-bold text-fg";
  const OPTION_CLASS =
    "min-h-7 w-full px-3 text-left text-ui text-fg hover:bg-s2";

  function focusOption(step: number, from: HTMLElement): void {
    const buttons = [...(list?.querySelectorAll<HTMLElement>("button") ?? [])];
    buttons[buttons.indexOf(from) + step]?.focus();
  }

  function handleOptionKeys(event: KeyboardEvent): void {
    const step =
      event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    focusOption(step, event.currentTarget as HTMLElement);
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  <header class="flex h-10 items-center border-b border-hair px-3">
    <h1 id={HEADING_ID} tabindex="-1" class={HEADING_CLASS}>Notifications</h1>
  </header>
  {#if rows.length === 0}
    <p class="px-3 pt-2 text-ui text-mut">No notification has arrived.</p>
  {:else}
    <ul bind:this={list} class="flex flex-col">
      {#each rows as row (row.id)}
        <li class="border-b border-hair">
          <button
            type="button"
            class={OPTION_CLASS}
            onclick={() => onopen(row.id)}
            onkeydown={handleOptionKeys}
          >
            {row.text}
          </button>
        </li>
      {/each}
    </ul>
    <p class="px-3 pt-2 text-xs text-mut">
      Enter or Space opens the focused notification.
    </p>
  {/if}
</section>
