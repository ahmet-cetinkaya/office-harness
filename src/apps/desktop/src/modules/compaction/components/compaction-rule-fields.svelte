<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    DAILY_TIME_LABEL,
    ruleChangeOf,
    ruleLineText,
    RULE_GROUP_TITLE,
    SHARE_LEVEL_LABEL,
    shareNotOfferedText,
    type CompactionRule,
    type CompactionView,
  } from "../models/compaction";
  import { compactionServiceOf } from "../services/compaction-service";

  interface Props {
    client: CoreClient;
    agentId: string;
    /** True while the fields differ from the saved rule. */
    isDirty?: boolean;
  }

  let { client, agentId, isDirty = $bindable(false) }: Props = $props();

  const SAVED_TEXT = "Compaction rule saved.";
  const SHARE_ERROR_ID = "compaction-error-share-level";
  const TIME_ERROR_ID = "compaction-error-daily-time";

  const service = $derived(compactionServiceOf(client));
  let view = $state<CompactionView | null>(null);
  let shareText = $state("");
  let timeText = $state("");
  let shareProblem = $state<string | null>(null);
  let timeProblem = $state<string | null>(null);
  let failure = $state<string | null>(null);
  let isSaved = $state(false);
  let isSaving = $state(false);

  const change = $derived(
    view === null ? null : ruleChangeOf(view, shareText, timeText),
  );
  const notOfferedText = $derived(
    view === null ? null : shareNotOfferedText(view),
  );

  $effect(() => {
    isDirty = change !== null && change.kind !== "unchanged";
  });

  function showRule(rule: CompactionRule): void {
    shareText = rule.share_level === null ? "" : String(rule.share_level);
    timeText = rule.daily_time ?? "";
  }

  // The fields open on the saved rule; a later change of the saved rule
  // replaces them, which a change from another window or a save here causes.
  $effect(() => {
    view = null;
    return service.watch(agentId, (next) => {
      const saved = untrack(() => view?.rule);
      const isRuleMoved =
        saved === undefined ||
        saved.share_level !== next.rule.share_level ||
        saved.daily_time !== next.rule.daily_time;
      view = next;
      if (isRuleMoved) showRule(next.rule);
    });
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (change === null) return;
    isSaved = false;
    failure = null;
    shareProblem = change.kind === "invalid" ? change.shareProblem : null;
    timeProblem = change.kind === "invalid" ? change.timeProblem : null;
    if (change.kind !== "changed") return;
    isSaving = true;
    try {
      view = await service.setRule(agentId, change.rule);
      showRule(view.rule);
      isSaved = true;
    } catch (rejection) {
      failure = toCoreRequestError(rejection).message;
    } finally {
      isSaving = false;
    }
  }
</script>

{#if view !== null}
  <h3 id="compaction-rule-heading" class="text-[13px] font-semibold text-fg">
    {RULE_GROUP_TITLE}
  </h3>
  <p class="text-ui text-fg">{ruleLineText(view.rule)}</p>
  <form
    aria-labelledby="compaction-rule-heading"
    class="flex flex-col gap-3"
    oninput={() => (isSaved = false)}
    onsubmit={save}
  >
    {#if failure !== null}
      <FailureMessage lead="The rule was not saved." message={failure} />
    {/if}
    <div>
      <TextField
        label={SHARE_LEVEL_LABEL}
        hint={notOfferedText ?? ""}
        errorId={shareProblem === null ? undefined : SHARE_ERROR_ID}
        bind:value={shareText}
      />
      {#if shareProblem !== null}
        <FailureMessage
          id={SHARE_ERROR_ID}
          lead="Not saved."
          message={shareProblem}
          isAnnounced={false}
        />
      {/if}
    </div>
    <div>
      <TextField
        label={DAILY_TIME_LABEL}
        hint="HH:MM"
        errorId={timeProblem === null ? undefined : TIME_ERROR_ID}
        bind:value={timeText}
      />
      {#if timeProblem !== null}
        <FailureMessage
          id={TIME_ERROR_ID}
          lead="Not saved."
          message={timeProblem}
          isAnnounced={false}
        />
      {/if}
    </div>
    <div class="flex flex-wrap items-center gap-3">
      <Button size="compact" type="submit" disabled={!isDirty || isSaving}>
        {isSaving ? "Saving compaction rule" : "Save compaction rule"}
      </Button>
      {#if isSaved}
        <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
      {/if}
    </div>
  </form>
{/if}
