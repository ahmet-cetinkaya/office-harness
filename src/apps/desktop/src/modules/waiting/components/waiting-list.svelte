<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import { ConfirmDialog } from "../../agent";
  import {
    EMPTY_TEXT,
    ERROR_TEXT,
    HEADING_TEXT,
    LOADING_TEXT,
    RETRY_TEXT,
    WITHDRAW_TEXT,
    withdrawConfirmation,
    type WaitingEntry,
  } from "../models/waiting-entry";
  import {
    INITIAL_WAITING,
    type WaitingController,
    type WaitingSnapshot,
  } from "../state/waiting-controller";
  import WaitingLine from "./waiting-line.svelte";

  interface Props {
    controller: WaitingController;
    agentId: string;
  }

  let { controller, agentId }: Props = $props();

  // The id alone, not the agent object it comes from: a new object with the
  // same id must not reload the list.
  const listedAgentId = $derived(agentId);

  const AGE_REFRESH_MS = 30_000;
  const WITHDRAW_TITLE = "Withdraw this entry?";

  /** The control that had focus: its line, its place, and what it did. */
  interface FocusedAction {
    entryId: string;
    index: number;
    action: string;
    /** The control itself: focus comes back only once it left the page. */
    control: HTMLElement;
  }

  let snapshot = $state<WaitingSnapshot>(INITIAL_WAITING);
  let now = $state(Date.now());
  let withdrawing = $state<WaitingEntry | null>(null);
  let spoken = $state<{ text: string | null; count: number }>({
    text: null,
    count: 0,
  });
  let heading = $state<HTMLHeadingElement | null>(null);
  let listElement = $state<HTMLUListElement | null>(null);
  let focusedAction: FocusedAction | null = null;
  let announcedCount: number | null = null;

  const id = $props.id();
  const headingId = `${id}-heading`;
  const withdrawalText = $derived(
    withdrawing === null
      ? null
      : {
          title: WITHDRAW_TITLE,
          body: [
            withdrawConfirmation(withdrawing).message,
            withdrawConfirmation(withdrawing).extraLine,
          ]
            .filter((part) => part !== null)
            .join(" "),
          confirmLabel: WITHDRAW_TEXT,
          isDestructive: true,
        },
  );

  $effect(() =>
    controller.subscribe(listedAgentId, (next) => (snapshot = next)),
  );

  $effect(() => {
    void controller.load(listedAgentId);
  });

  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), AGE_REFRESH_MS);
    return () => clearInterval(timer);
  });

  function announce(text: string | null): void {
    spoken = { text, count: spoken.count + 1 };
  }

  // The list's own changes are not announced: only a new refusal or result
  // of the person's own action is. The count on the first run is the state
  // of the agent before this list opened.
  $effect(() => {
    const { announcement, announcementCount } = snapshot;
    if (announcedCount !== null && announcementCount !== announcedCount) {
      announce(announcement);
    }
    announcedCount = announcementCount;
  });

  function rememberFocus(event: FocusEvent): void {
    const origin = event.target as HTMLElement;
    const entryId =
      origin.closest<HTMLElement>("[data-entry-id]")?.dataset.entryId;
    const action = origin.closest<HTMLElement>("[data-action]")?.dataset.action;
    if (entryId === undefined || action === undefined) return;
    const index = snapshot.entries.findIndex(
      (entry) => entry.entryId === entryId,
    );
    focusedAction = { entryId, index, action, control: origin };
  }

  // Focus that leaves for the page by the person's own choice is not ours to
  // take back. Chromium sends the focusout of a removed control while it is
  // still in the page, so whether it was removed is known only once the
  // removal is done.
  function forgetFocus(event: FocusEvent): void {
    if (event.relatedTarget !== null) return;
    const origin = event.target as HTMLElement;
    queueMicrotask(() => {
      if (origin.isConnected) focusedAction = null;
    });
  }

  function lineElement(entryId: string): HTMLElement | null {
    return (
      listElement?.querySelector<HTMLElement>(`[data-entry-id="${entryId}"]`) ??
      null
    );
  }

  function actionOf(line: HTMLElement, action: string): HTMLElement | null {
    return (
      line.querySelector<HTMLElement>(
        `span[data-action="${action}"] > button`,
      ) ?? line.querySelector<HTMLElement>("button")
    );
  }

  // The remembered control was removed, so focus fell to the page. A control
  // that is still in the page was left by the person's own choice. When
  // its line stays (the office began typing it, which removes Withdraw and
  // Edit), focus goes to the same action of that line or its first control;
  // when the line left, to the same action of the line that took its place,
  // or to the heading when no line follows.
  function moveFocusFromRemovedControl(): void {
    const left = focusedAction;
    if (left === null || left.control.isConnected) return;
    if (document.activeElement !== document.body) return;
    const next = snapshot.entries[left.index];
    const line =
      lineElement(left.entryId) ??
      (next === undefined ? null : lineElement(next.entryId));
    // It forgets the left control first: the focus call records the control
    // it moves to.
    focusedAction = null;
    (line === null ? heading : actionOf(line, left.action))?.focus();
  }

  $effect(() => {
    void snapshot.entries;
    void tick().then(moveFocusFromRemovedControl);
  });

  async function confirmWithdraw(): Promise<void> {
    const entry = withdrawing;
    withdrawing = null;
    if (entry === null) return;
    await controller.withdraw(listedAgentId, entry);
    await tick();
    moveFocusFromRemovedControl();
  }

  async function edit(
    entry: WaitingEntry,
    text: string,
  ): Promise<string | null> {
    const isSaved = await controller.edit(listedAgentId, entry, text);
    return isSaved ? null : controller.snapshotOf(listedAgentId).announcement;
  }
</script>

<section aria-labelledby={headingId} class="flex flex-col border-t border-hair">
  <h3
    id={headingId}
    bind:this={heading}
    tabindex="-1"
    class="px-3 pt-2 text-[13px] font-semibold text-fg"
  >
    {HEADING_TEXT}
  </h3>
  <Announcer announcement={spoken.text} count={spoken.count} role="status" />
  {#if snapshot.phase === "loading"}
    <p class="px-3 py-2 text-ui text-mut">{LOADING_TEXT}</p>
  {:else if snapshot.phase === "error"}
    <div class="flex items-center gap-2 px-3 py-2 text-ui text-fg">
      <p>{ERROR_TEXT}</p>
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void controller.retry(listedAgentId)}
      >
        {RETRY_TEXT}
      </Button>
    </div>
  {:else if snapshot.entries.length === 0}
    <p class="px-3 py-2 text-ui text-mut">{EMPTY_TEXT}</p>
  {:else}
    <ul
      bind:this={listElement}
      onfocusin={rememberFocus}
      onfocusout={forgetFocus}
      class="flex flex-col"
    >
      {#each snapshot.entries as entry (entry.entryId)}
        <li
          data-entry-id={entry.entryId}
          class="border-b border-hair last:border-b-0"
        >
          <WaitingLine
            {entry}
            {now}
            onwithdraw={(target) => (withdrawing = target)}
            onedit={edit}
            onannounce={announce}
          />
        </li>
      {/each}
    </ul>
  {/if}
</section>
{#if withdrawalText !== null}
  <ConfirmDialog
    text={withdrawalText}
    onconfirm={() => void confirmWithdraw()}
    oncancel={() => (withdrawing = null)}
  />
{/if}
