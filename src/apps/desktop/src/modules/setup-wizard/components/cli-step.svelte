<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { CommandField } from "../../agent";
  import { cliResultText } from "../models/cli-result";
  import type {
    SetupController,
    SetupSnapshot,
  } from "../state/setup-controller";

  interface Props {
    controller: SetupController;
    snapshot: SetupSnapshot;
  }

  let { controller, snapshot }: Props = $props();

  const command = $derived(snapshot.state?.values.command ?? "");
  // A result counts only for the command that it checked (FR-003).
  const result = $derived(
    snapshot.check?.command === command.trim() ? snapshot.check.result : null,
  );
  const resultText = $derived(result === null ? null : cliResultText(result));
  // A fixed text of the controller, never one of the office (0072/FR-005).
  const failureLead = $derived(snapshot.failure?.lead ?? "");
</script>

<p class="text-ui text-mut">
  Pick the command line program that your agents run, then check that the office
  finds it. Sign in to it in your own terminal.
</p>
<CommandField
  hasModelFields={false}
  bind:value={
    () => command, (next) => controller.changeValues({ command: next })
  }
/>
<div class="flex flex-col items-start gap-2">
  <Button
    variant="secondary"
    disabled={snapshot.isChecking}
    onclick={() => void controller.check()}
  >
    {result === null ? "Check" : "Check again"}
  </Button>
  {#if snapshot.isChecking}
    <p class="text-ui text-mut">Checking</p>
  {:else if resultText !== null}
    <p class="text-ui text-fg [overflow-wrap:anywhere]">
      <strong>{resultText.title}</strong>
      {#if resultText.detail !== null}<br />{resultText.detail}{/if}
    </p>
  {:else}
    <p class="text-ui text-mut">Not checked. Next is off until a check.</p>
  {/if}
</div>
{#if snapshot.failure !== null}
  <FailureMessage
    lead={failureLead}
    message={snapshot.failure.message}
    isReportable={false}
  />
{/if}
