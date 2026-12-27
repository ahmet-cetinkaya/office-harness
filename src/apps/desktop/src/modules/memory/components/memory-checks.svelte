<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- What looks after the memory: the daily check, the weekly review, and a
  review by an agent (0101/FR-008 to FR-010). -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { keepFocusFrom } from "$shared/ui/lost-focus";
  import SwitchField from "$shared/ui/switch-field.svelte";
  import { formatTimestamp } from "$shared/utils";
  import {
    NEAR_CAP_TEXT,
    SOURCES_NOT_CHECKED_TEXT,
    weeklyReviewText,
    type MemoryChecks,
    type OpenReview,
  } from "../models/memory-checks";
  import type {
    ActionResult,
    MemoryTabController,
  } from "../state/memory-tab-controller";
  import ReviewDialog from "./review-dialog.svelte";
  import WeeklyReviewDialog from "./weekly-review-dialog.svelte";

  interface Props {
    tab: MemoryTabController;
    checks: MemoryChecks;
    review: OpenReview | null;
    /** When the last check ran, and what it found. */
    lastCheckText: string;
    /** Shows and speaks what an action did. */
    onresult: (text: string) => void;
  }

  let { tab, checks, review, lastCheckText, onresult }: Props = $props();

  const uid = $props.id();
  const headingId = `${uid}-heading`;
  const lastCheckId = `${uid}-last-check`;

  // A change from the office, or a refused save, shows as the saved choice.
  let isDailyCheckOn = $derived(checks.daily_check);
  let openDialog = $state<"review" | "weekly" | null>(null);
  let failure = $state<string | null>(null);
  let isBusy = $state(false);
  let heading = $state<HTMLElement | null>(null);
  let opener: HTMLButtonElement | null = null;

  /** Runs one change and says what it did, or why it was refused. */
  async function run(
    work: () => Promise<ActionResult>,
    doneText: string,
  ): Promise<boolean> {
    isBusy = true;
    const result = await work();
    isBusy = false;
    failure = result.kind === "done" ? null : result.message;
    if (result.kind === "done") onresult(doneText);
    return result.kind === "done";
  }

  async function setDailyCheck(isOn: boolean): Promise<void> {
    isDailyCheckOn = isOn;
    const isSaved = await run(
      () => tab.setDailyCheck(isOn),
      `The daily check is ${isOn ? "on" : "off"}.`,
    );
    if (!isSaved) isDailyCheckOn = checks.daily_check;
  }

  // The agent can end its review, or another window can start one, while the
  // button that goes with it has the focus.
  let section = $state<HTMLElement | null>(null);
  $effect.pre(() => {
    void [review, checks.weekly_review];
    void untrack(() => keepFocusFrom(section, () => heading));
  });

  /** The pressed button can go with its state, and it is unavailable while the
   * request runs, so the heading takes the focus. */
  async function focusHeading(): Promise<void> {
    await tick();
    heading?.focus();
  }

  async function turnWeeklyReviewOff(): Promise<void> {
    await run(() => tab.setWeeklyReview(null), "The weekly review is off.");
    await focusHeading();
  }

  async function endReview(reviewId: string): Promise<void> {
    await run(() => tab.endReview(reviewId), "The review ended.");
    await focusHeading();
  }

  function open(dialog: "review" | "weekly", control: HTMLButtonElement): void {
    opener = control;
    failure = null;
    openDialog = dialog;
  }

  async function cancelDialog(): Promise<void> {
    openDialog = null;
    await tick();
    (opener?.isConnected ? opener : heading)?.focus();
  }

  async function finishDialog(doneText: string): Promise<void> {
    openDialog = null;
    onresult(doneText);
    await focusHeading();
  }
</script>

<section
  bind:this={section}
  aria-labelledby={headingId}
  class="flex flex-col gap-2 border-t border-hair pt-3"
>
  <h3
    bind:this={heading}
    id={headingId}
    tabindex="-1"
    class="font-semibold text-fg"
  >
    Checks
  </h3>
  <div class="flex flex-col gap-1">
    <SwitchField
      label="Daily check"
      describedby={lastCheckId}
      bind:checked={() => isDailyCheckOn, (isOn) => void setDailyCheck(isOn)}
    />
    <p id={lastCheckId} class="text-mut">{lastCheckText}</p>
    {#if !checks.sources_checked}
      <p>{SOURCES_NOT_CHECKED_TEXT}</p>
    {/if}
    {#if checks.is_near_cap}
      <p>{NEAR_CAP_TEXT}</p>
    {/if}
  </div>
  <div class="flex flex-wrap items-center gap-2">
    <p class="min-w-0 flex-1 [overflow-wrap:anywhere]">
      Weekly review: {weeklyReviewText(checks.weekly_review)}
    </p>
    <Button
      variant="secondary"
      size="compact"
      disabled={isBusy}
      onclick={(event) => open("weekly", event.currentTarget)}
    >
      {checks.weekly_review === null ? "Set up" : "Change"}<span
        class="sr-only"
      >
        weekly review</span
      >
    </Button>
    {#if checks.weekly_review !== null}
      <Button
        variant="secondary"
        size="compact"
        disabled={isBusy}
        onclick={() => void turnWeeklyReviewOff()}
      >
        Turn off<span class="sr-only"> weekly review</span>
      </Button>
    {/if}
  </div>
  <div class="flex flex-wrap items-center gap-2">
    {#if review === null}
      <Button
        variant="secondary"
        size="compact"
        onclick={(event) => open("review", event.currentTarget)}
      >
        Review with an agent
      </Button>
    {:else}
      <p class="min-w-0 flex-1 [overflow-wrap:anywhere]">
        {review.agent_name} reviews this memory since {formatTimestamp(
          review.started_at,
        )}.
      </p>
      <Button
        variant="secondary"
        size="compact"
        disabled={isBusy}
        onclick={() => void endReview(review.review_id)}
      >
        End review
      </Button>
    {/if}
  </div>
  {#if failure !== null}
    <FailureMessage lead="Nothing was changed." message={failure} />
  {/if}
</section>

{#if openDialog === "review"}
  <ReviewDialog
    {tab}
    onstarted={() => void finishDialog("The review started.")}
    oncancel={() => void cancelDialog()}
  />
{:else if openDialog === "weekly"}
  <WeeklyReviewDialog
    {tab}
    current={checks.weekly_review}
    onsaved={() => void finishDialog("The weekly review is on.")}
    oncancel={() => void cancelDialog()}
  />
{/if}
