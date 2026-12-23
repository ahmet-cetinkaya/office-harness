<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import type { Card } from "../models/board";
  import type { CardPageStore, TextDraft } from "../state/card-page-state";

  interface Props {
    store: CardPageStore;
    /** The id that names the card page by its heading. */
    headingId: string;
    /** The card as the board shows it, or null once it left the board. */
    card: Card | null;
    title: string;
    draft: TextDraft | null;
    isSaving: boolean;
  }

  let { store, headingId, card, title, draft, isSaving }: Props = $props();

  const uid = $props.id();
  const failureId = `${uid}-failure`;

  // svelte-ignore state_referenced_locally
  let isEditing = $state(draft !== null);
  // The title and the version that the typing starts from (0029/FR-005).
  // svelte-ignore state_referenced_locally
  let opening = {
    version: draft?.version ?? card?.version ?? 0,
    title: draft?.start ?? title,
  };
  // svelte-ignore state_referenced_locally
  let value = $state(draft?.text ?? title);
  let input = $state<HTMLInputElement | null>(null);
  let button = $state<HTMLButtonElement | null>(null);
  let heading = $state<HTMLHeadingElement | null>(null);

  // A title that another changed shows while the person has typed nothing.
  $effect(() => {
    const latest = title;
    untrack(() => {
      if (draft !== null) return;
      value = latest;
      opening = { version: card?.version ?? 0, title: latest };
    });
  });

  export function focus(): void {
    (input ?? button ?? heading)?.focus();
  }

  export async function edit(): Promise<void> {
    if (card === null) return;
    if (!isEditing) {
      opening = { version: card.version, title: card.title };
      value = card.title;
      isEditing = true;
    }
    await tick();
    input?.select();
  }

  async function end(isFocusKept: boolean): Promise<void> {
    isEditing = false;
    await tick();
    if (isFocusKept) button?.focus();
  }

  const hasNoDraft = (): boolean => store.snapshot.title === null;

  async function keepByEnter(): Promise<void> {
    if (card === null) return;
    await store.saveTitle(card.version);
    if (hasNoDraft()) await end(true);
  }

  // Leaving the field keeps the title, as leaving the description does.
  async function keepByLeaving(): Promise<void> {
    await tick();
    if (input === null || document.activeElement === input) return;
    // A question that takes the focus is not a leave: the person has not yet
    // chosen whether the title is kept (0104/FR-010).
    if (document.activeElement?.closest("dialog") != null) return;
    await store.saveTitle();
    if (hasNoDraft()) await end(false);
  }

  function handleKeys(event: KeyboardEvent): void {
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void keepByEnter();
    } else if (event.key === "Escape") {
      // The page would close otherwise.
      event.preventDefault();
      event.stopPropagation();
      store.discardTitle();
      void end(true);
    }
  }
</script>

<div class="flex flex-col gap-2">
  <!-- The heading of a deleted card takes focus by script only. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <h2
    data-region-focus={card === null ? "" : undefined}
    bind:this={heading}
    id={headingId}
    tabindex={card === null ? -1 : undefined}
    class={isEditing && card !== null
      ? "sr-only"
      : "text-[27px] leading-tight font-bold [overflow-wrap:anywhere] text-fg outline-none! max-[500px]:text-[22px]"}
  >
    {#if card === null}
      {title}
    {:else}
      <button
        data-region-focus={isEditing ? undefined : ""}
        bind:this={button}
        type="button"
        title="Change title"
        tabindex={isEditing ? -1 : 0}
        class="-mx-1.5 w-full cursor-text rounded-md px-1.5 py-1 text-left [overflow-wrap:anywhere] hover:bg-s2"
        onclick={() => void edit()}>{title}</button
      >
    {/if}
  </h2>
  {#if isEditing && card !== null}
    <input
      data-region-focus=""
      bind:this={input}
      bind:value
      aria-label="Title"
      aria-describedby={draft?.failure ? failureId : undefined}
      aria-invalid={draft?.failure ? "true" : undefined}
      readonly={isSaving}
      oninput={() => store.typeTitle(opening, value)}
      onkeydown={handleKeys}
      onfocusout={() => void keepByLeaving()}
      class={FIELD_CLASS}
    />
    {#if draft?.failure}
      <FailureMessage
        lead="The title was not saved."
        message={draft.failure.reason}
        id={failureId}
        isAnnounced={false}
      />
      {#if draft.failure.kind === "conflict"}
        <p class="text-ui [overflow-wrap:anywhere] text-fg">
          The title now: {card.title}. Press Enter to save yours over it.
        </p>
      {/if}
    {/if}
  {/if}
</div>
