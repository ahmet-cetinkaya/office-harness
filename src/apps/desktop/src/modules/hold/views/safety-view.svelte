<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Announcer from "$shared/ui/announcer.svelte";
  import LimitsSection from "../components/limits-section.svelte";
  import OfficeHoldBar from "../components/office-hold-bar.svelte";
  import {
    INITIAL_HOLD,
    type FailureText,
    type HoldController,
    type HoldSnapshot,
  } from "../state/hold-controller";

  interface Props {
    controller: HoldController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "safety-heading";

  let snapshot = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => controller.subscribe((next) => (snapshot = next)));
  let failure = $state<FailureText>(null);

  // The snapshot keeps its last announcement, so the region speaks only a
  // change that happens while the view shows, not one that stood before.
  let spoken = $state<string | null>(null);
  let lastAnnouncement: string | null = null;
  let isFirstRun = true;
  $effect(() => {
    const next = snapshot.announcement;
    const wasStanding = isFirstRun;
    isFirstRun = false;
    if (next === lastAnnouncement) return;
    lastAnnouncement = next;
    if (next !== null && !wasStanding) spoken = next;
  });

  async function toggleOfficeHold(): Promise<void> {
    const refusal = await controller.toggleOffice();
    // Undefined: the controller ignored the press, the request in flight
    // still owns the failure text.
    if (refusal !== undefined) failure = refusal;
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-6">
  <h2
    id={HEADING_ID}
    tabindex="-1"
    class="text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
  >
    Safety
  </h2>
  <OfficeHoldBar
    {controller}
    isOfficeHeld={snapshot.state.office !== null}
    {failure}
    isPending={snapshot.isOfficeRequestPending}
    ontoggle={() => void toggleOfficeHold()}
  />
  <LimitsSection {controller} />
  <Announcer announcement={spoken} />
</section>
