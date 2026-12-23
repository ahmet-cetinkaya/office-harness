<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import { stepCountText } from "../models/setup-steps";
  import { SAVE_FAILED_TEXT, STEP_TITLES } from "../models/setup-texts";
  import type { SetupController } from "../state/setup-controller";
  import CeoStep from "./ceo-step.svelte";
  import CliStep from "./cli-step.svelte";
  import DoneStep from "./done-step.svelte";
  import LookStep from "./look-step.svelte";
  import ProjectStep from "./project-step.svelte";
  import WelcomeStep from "./welcome-step.svelte";
  import WizardFooter from "./wizard-footer.svelte";

  interface Props {
    controller: SetupController;
  }

  let { controller }: Props = $props();

  let snapshot = $state.raw(untrack(() => controller.snapshot));
  $effect(() => controller.subscribe((next) => (snapshot = next)));

  const step = $derived(snapshot.state?.step ?? "welcome");
  const stepCount = $derived(stepCountText(step));
  let dialog = $state<ReturnType<typeof Dialog> | null>(null);

  // Each step opens with the focus on its heading (0078, Accessibility).
  $effect(() => {
    void step;
    dialog?.focusTitle();
  });

  function goOn(event: SubmitEvent): void {
    event.preventDefault();
    void controller.next();
  }
</script>

<Dialog
  bind:this={dialog}
  title={STEP_TITLES[step]}
  isTitleFocused
  size="large"
>
  <!-- The page behind the dialog is inert, so the dialog speaks for itself. -->
  <Announcer
    announcement={snapshot.announcement}
    count={snapshot.announcementCount}
  />
  {#if stepCount !== null}
    <p class="text-xs text-mut">{stepCount}</p>
  {/if}
  {#if snapshot.isSaveFailed}
    <p class="text-ui text-bad">{SAVE_FAILED_TEXT}</p>
  {/if}
  <form class="flex flex-1 flex-col gap-4" onsubmit={goOn}>
    {#if step === "welcome"}
      <WelcomeStep />
    {:else if step === "cli"}
      <CliStep {controller} {snapshot} />
    {:else if step === "ceo"}
      <CeoStep {controller} {snapshot} />
    {:else if step === "project"}
      <ProjectStep {controller} {snapshot} />
    {:else if step === "look"}
      <LookStep onannounce={controller.announce} />
    {:else}
      <DoneStep {snapshot} />
    {/if}
    <WizardFooter {controller} {snapshot} {step} />
  </form>
</Dialog>
