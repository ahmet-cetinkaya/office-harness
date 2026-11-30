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
  const HEADING_CLASS =
    "text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc";
  const OPTION_CLASS =
    "min-h-11 w-full rounded-md px-3 py-2 text-left text-sm text-fg hover:bg-s2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc";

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

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <h2 id={HEADING_ID} tabindex="-1" class={HEADING_CLASS}>Notifications</h2>
  {#if rows.length === 0}
    <p class="text-sm text-mut">No notification has arrived.</p>
  {:else}
    <ul bind:this={list} class="flex flex-col gap-1">
      {#each rows as row (row.id)}
        <li>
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
    <p class="text-sm text-mut">
      Enter or Space opens the focused notification.
    </p>
  {/if}
</section>
