<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The Move to choice of an agent or a team (FR-006). The targets follow the
  tree, so a refusal shows the reason with the current targets. A picked
  target that left the tree stays picked: the office refuses it, and the
  person picks again, instead of a move to a place nobody picked.
-->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { PlaceChoice } from "../models/place-choices";
  import RadioChoices from "./radio-choices.svelte";
  import { HIERARCHY_REFUSAL_LEAD } from "../../hierarchy";

  interface Props {
    /** The moved row, such as "Cy" or "team Web". */
    subject: string;
    choices: readonly PlaceChoice[];
    onconfirm: (value: string) => Promise<string | null>;
    onclose: () => void;
  }

  let { subject, choices, onconfirm, onclose }: Props = $props();

  // svelte-ignore state_referenced_locally
  let value = $state(choices[0]?.value ?? "");
  let failure = $state<string | null>(null);
  let isBusy = $state(false);

  async function confirm(): Promise<void> {
    if (isBusy || choices.length === 0) return;
    isBusy = true;
    try {
      failure = await onconfirm(value);
    } finally {
      isBusy = false;
    }
  }
</script>

<Dialog title={`Move ${subject}`} {onclose}>
  {#if choices.length === 0}
    <p class="text-mut">No other place exists for {subject}.</p>
  {:else}
    <RadioChoices legend="Move to" {choices} bind:value />
  {/if}
  {#if failure !== null}
    <FailureMessage lead={HIERARCHY_REFUSAL_LEAD} message={failure} />
  {/if}
  <DialogFooter>
    {#if choices.length > 0}
      <Button disabled={isBusy} onclick={() => void confirm()}>Move</Button>
    {/if}
    <Button variant="secondary" onclick={onclose}>Cancel</Button>
  </DialogFooter>
</Dialog>
