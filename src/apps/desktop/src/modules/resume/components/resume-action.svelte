<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { ComponentProps } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import type { AgentIdentity } from "../models/resume";
  import type { ResumeController } from "../state/resume-controller";
  import ResumeDialog from "./resume-dialog.svelte";

  interface Props {
    controller: ResumeController;
    /** How many agents of the office are interrupted. */
    count: number;
    identify: (agentId: string) => AgentIdentity;
    /** The size of the buttons beside it, so the row stays even. */
    size?: ComponentProps<typeof Button>["size"];
  }

  let { controller, count, identify, size }: Props = $props();

  let isOpen = $state(false);
</script>

<!-- The dialog stays mounted when the count falls to zero, since resuming
  itself empties the count while the results are on screen. -->
{#if count > 0}
  <Button variant="secondary" {size} onclick={() => (isOpen = true)}>
    Resume interrupted ({count})
  </Button>
{/if}
{#if isOpen}
  <ResumeDialog {controller} {identify} onclose={() => (isOpen = false)} />
{/if}
