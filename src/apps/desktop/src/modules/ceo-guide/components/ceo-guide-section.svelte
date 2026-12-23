<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import SecretPlaceholderNote from "$shared/ui/secret-placeholder-note.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import {
    countText,
    GUIDE_HELP_TEXT,
    GUIDE_SUMMARY,
    hasSomethingToSave,
    isNearLimit,
    NEAR_LIMIT_SPOKEN_TEXT,
    NEWER_DEFAULT_TEXT,
    resetOffReason,
    showsNewerDefault,
    sourceText,
  } from "../models/ceo-guide";
  import type {
    CeoGuideController,
    CeoGuidePhase,
  } from "../state/ceo-guide-controller";
  import GuideApprovalDialog from "./guide-approval-dialog.svelte";
  import GuideResetDialog from "./guide-reset-dialog.svelte";
  import NewerDefaultDialog from "./newer-default-dialog.svelte";

  interface Props {
    controller: CeoGuideController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "ceo-guide-heading";
  const FIELD_ID = "ceo-guide-text";
  const SOURCE_ID = "ceo-guide-source";
  const COUNT_ID = "ceo-guide-count";
  const ERROR_ID = "ceo-guide-error";
  const RESET_REASON_ID = "ceo-guide-reset-reason";
  const LOAD_FAILED_LEAD = "The CEO guide did not load.";
  const SAVE_FAILED_LEAD = "The CEO guide was not saved.";
  const RESET_FAILED_LEAD = "The CEO guide was not reset.";
  const RULE_LEAD = "The guide cannot be saved.";

  let snapshot = $state(untrack(() => controller.snapshot));
  let isNewerDefaultOpen = $state(false);
  let field = $state<HTMLTextAreaElement | null>(null);
  let editButton = $state<HTMLButtonElement | null>(null);

  const view = $derived(snapshot.view);
  const isEditing = $derived(
    snapshot.phase === "editing" || snapshot.phase === "saving",
  );
  const isApproving = $derived(snapshot.phase === "approving");
  const isResetOpen = $derived(
    snapshot.phase === "confirmingReset" || snapshot.phase === "resetting",
  );
  const resetReason = $derived(view === null ? null : resetOffReason(view));
  const failureLead = $derived(
    snapshot.phase === "failed"
      ? LOAD_FAILED_LEAD
      : isEditing
        ? SAVE_FAILED_LEAD
        : RESET_FAILED_LEAD,
  );
  const describedBy = $derived(
    [SOURCE_ID, isEditing ? COUNT_ID : null, snapshot.problem ? ERROR_ID : null]
      .filter((id) => id !== null)
      .join(" "),
  );

  onMount(() => {
    const unsubscribe = controller.subscribe((next) => (snapshot = next));
    void controller.load();
    return unsubscribe;
  });

  // The person keeps the place: the field after the approval, the Edit
  // action after the editor or a dialog closes.
  let previousPhase: CeoGuidePhase = "loading";
  $effect(() => {
    const phase = snapshot.phase;
    if (phase === "editing" && previousPhase === "approving") field?.focus();
    const isBackToReading =
      phase === "reading" &&
      ["editing", "saving", "confirmingReset", "resetting"].includes(
        previousPhase,
      );
    if (isBackToReading) editButton?.focus();
    previousPhase = phase;
  });
</script>

<SettingsCard title="CEO guide" headingId={HEADING_ID} summary={GUIDE_SUMMARY}>
  {#snippet details()}
    <p>{GUIDE_HELP_TEXT}</p>
  {/snippet}
  {#if snapshot.phase === "loading"}
    <p role="status" class="text-mut">Loading the CEO guide.</p>
  {:else if view === null}
    <FailureMessage lead={failureLead} message={snapshot.failure ?? ""} />
    <div class="flex justify-end">
      <Button size="compact" onclick={() => void controller.load()}>
        Try again
      </Button>
    </div>
  {:else}
    <div class="flex flex-col gap-3">
      <p class="flex flex-wrap items-center gap-2 text-ui text-fg">
        <span id={SOURCE_ID}>{sourceText(view)}</span>
        {#if showsNewerDefault(view)}
          <span class="text-mut">{NEWER_DEFAULT_TEXT}.</span>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => (isNewerDefaultOpen = true)}
          >
            Read it<span class="sr-only"> (the newer default guide)</span>
          </Button>
        {/if}
      </p>
      <label for={FIELD_ID} class="sr-only">CEO guide text</label>
      <textarea
        bind:this={field}
        id={FIELD_ID}
        aria-describedby={describedBy}
        aria-readonly={isEditing ? undefined : "true"}
        aria-invalid={snapshot.problem === null ? undefined : "true"}
        readonly={!isEditing}
        rows="14"
        value={isEditing ? snapshot.draft : view.text}
        oninput={(event) => controller.changeDraft(event.currentTarget.value)}
        class={`${FIELD_CLASS} w-full resize-y whitespace-pre-wrap`}></textarea>
      <SecretPlaceholderNote text={isEditing ? snapshot.draft : view.text} />
      {#if isEditing}
        <p id={COUNT_ID} class="text-xs text-mut">
          {countText(snapshot.draft)}
        </p>
        {#if isNearLimit(snapshot.draft)}
          <p class="sr-only" role="status" aria-live="polite">
            {NEAR_LIMIT_SPOKEN_TEXT}
          </p>
        {/if}
        {#if snapshot.problem !== null}
          <FailureMessage
            id={ERROR_ID}
            lead={RULE_LEAD}
            message={snapshot.problem}
            isReportable={false}
          />
        {/if}
      {/if}
      {#if snapshot.failure !== null}
        <FailureMessage lead={failureLead} message={snapshot.failure} />
      {/if}
      <div class="flex flex-wrap items-center justify-end gap-2">
        {#if isEditing}
          <Button
            variant="secondary"
            size="compact"
            disabled={snapshot.phase === "saving"}
            onclick={() => controller.cancelEdit()}
          >
            Cancel
          </Button>
          <Button
            size="compact"
            disabled={snapshot.problem !== null ||
              snapshot.phase === "saving" ||
              !hasSomethingToSave(view, snapshot.draft)}
            onclick={() => void controller.save()}
          >
            Save
          </Button>
        {:else}
          {#if resetReason !== null}
            <span id={RESET_REASON_ID} class="text-xs text-mut">
              {resetReason}
            </span>
          {/if}
          <Button
            variant="secondary"
            size="compact"
            disabled={resetReason !== null}
            describedby={resetReason === null ? undefined : RESET_REASON_ID}
            onclick={() => controller.requestReset()}
          >
            Reset to default
          </Button>
          <Button
            size="compact"
            bind:element={editButton}
            onclick={() => controller.requestEdit()}
          >
            Edit
          </Button>
        {/if}
      </div>
    </div>
  {/if}
</SettingsCard>

{#if isApproving}
  <GuideApprovalDialog
    onconfirm={() => controller.approveEdit()}
    oncancel={() => controller.cancelApproval()}
  />
{/if}
{#if isResetOpen}
  <GuideResetDialog
    isResetting={snapshot.phase === "resetting"}
    onconfirm={() => void controller.confirmReset()}
    oncancel={() => controller.cancelReset()}
  />
{/if}
{#if isNewerDefaultOpen && view !== null}
  <NewerDefaultDialog
    defaultText={view.default_text}
    onclose={() => (isNewerDefaultOpen = false)}
  />
{/if}
