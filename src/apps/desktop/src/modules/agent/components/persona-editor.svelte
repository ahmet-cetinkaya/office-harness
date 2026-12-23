<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { personaProblem } from "../models/persona";
  import type { FailureText } from "../state/office-controller";
  import PersonaField from "./persona-field.svelte";

  interface Props {
    /** The saved persona; null for none. */
    persona: string | null;
    isBusy: boolean;
    /** Saves the text; a blank text clears the persona. Answers a refusal, or null. */
    onsave: (persona: string) => Promise<FailureText>;
    /** True while the field differs from the saved persona. */
    isDirty?: boolean;
  }

  let { persona, isBusy, onsave, isDirty = $bindable(false) }: Props = $props();

  const ERROR_ID = "persona-error";

  // The field opens on the saved persona; later changes of it come through
  // the effect below.
  // svelte-ignore state_referenced_locally
  let baseline = $state(persona ?? "");
  // svelte-ignore state_referenced_locally
  let draft = $state(persona ?? "");
  let failure = $state<FailureText>(null);
  /** True when the refusal is a rule of the persona, which is no error display. */
  let isRuleFailure = $state(false);

  const hasChanges = $derived(draft !== baseline);

  $effect(() => {
    isDirty = hasChanges;
  });

  // A persona saved in another window replaces the field unless the person
  // is editing it; a save never sends back an old text.
  $effect(() => {
    const saved = persona ?? "";
    untrack(() => {
      if (saved === baseline) return;
      if (draft === baseline) draft = saved;
      baseline = saved;
    });
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const problem = personaProblem(draft);
    isRuleFailure = problem !== null;
    const sent = draft;
    failure = problem ?? (await onsave(sent));
    if (failure !== null) return;
    // The office can store another text than the typed one: a secret value
    // becomes its placeholder, and a blank text none (0096/FR-003).
    baseline = persona ?? "";
    // What the person typed while the save ran stays in the field.
    if (draft === sent) draft = baseline;
  }
</script>

<section class="flex flex-col gap-2">
  <h3 class="text-[13px] font-semibold text-fg">Persona</h3>
  <form class="flex flex-col gap-3" onsubmit={save}>
    <PersonaField
      bind:value={draft}
      errorId={failure === null ? undefined : ERROR_ID}
    />
    {#if failure !== null}
      <FailureMessage
        id={ERROR_ID}
        lead="The persona was not saved."
        isReportable={!isRuleFailure}
        message={failure}
      />
    {/if}
    <div>
      <Button size="compact" type="submit" disabled={isBusy || !hasChanges}>
        Save persona
      </Button>
    </div>
  </form>
</section>
