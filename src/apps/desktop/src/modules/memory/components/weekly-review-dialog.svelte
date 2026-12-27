<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Sets who reviews the memory each week, and when (0101/FR-010). -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { WEEKDAYS } from "../../schedule";
  import { weeklyRepeat, type WeeklyReview } from "../models/memory-checks";
  import type {
    ActionResult,
    MemoryTabController,
  } from "../state/memory-tab-controller";
  import ReviewAgentField from "./review-agent-field.svelte";

  interface Props {
    tab: MemoryTabController;
    /** The weekly review that is set now, or null. */
    current: WeeklyReview | null;
    onsaved: () => void;
    oncancel: () => void;
  }

  let { tab, current, onsaved, oncancel }: Props = $props();

  const DEFAULT_TIME = "09:00";
  const uid = $props.id();
  const errorId = `${uid}-error`;

  const first = untrack(() => current);
  let agentId = $state(first?.agent_id ?? "");
  let day = $state<string>(first?.repeat.days?.[0] ?? WEEKDAYS[0].code);
  let time = $state(first?.repeat.time ?? DEFAULT_TIME);
  let isSaving = $state(false);
  let refusal = $state.raw<Extract<ActionResult, { kind: "refused" }> | null>(
    null,
  );
  const errorIdOf = (field: string) =>
    refusal?.field === field ? errorId : undefined;

  async function save(): Promise<void> {
    isSaving = true;
    const result = await tab.setWeeklyReview({
      agent_id: agentId,
      repeat: weeklyRepeat(day, time),
    });
    isSaving = false;
    if (result.kind === "done") onsaved();
    else refusal = result;
  }
</script>

<Dialog title="Weekly review" onclose={oncancel}>
  <p class="text-ui text-fg">
    Once a week the agent looks through the entries and proposes changes, which
    wait for you. Each review uses the plan of the agent. It is a schedule of
    the office and shows in Schedules too.
  </p>
  <ReviewAgentField
    {tab}
    earlierName={first?.agent_name}
    errorId={errorIdOf("agent_id")}
    bind:agentId
  />
  <div class="grid grid-cols-[repeat(auto-fit,minmax(12rem,1fr))] gap-3">
    <SelectField
      label="Day"
      options={WEEKDAYS.map(({ code, label }) => ({ value: code, label }))}
      bind:value={day}
    />
    <TextField
      label="Time"
      hint="Hours and minutes in the office zone, like 09:30."
      errorId={errorIdOf("repeat")}
      bind:value={time}
    />
  </div>
  {#if refusal !== null}
    <FailureMessage
      id={errorId}
      lead="The weekly review was not saved."
      message={refusal.message}
    />
  {/if}
  <DialogFooter>
    <Button disabled={agentId === "" || isSaving} onclick={() => void save()}>
      Save
    </Button>
    <Button variant="secondary" onclick={oncancel}>Cancel</Button>
  </DialogFooter>
</Dialog>
